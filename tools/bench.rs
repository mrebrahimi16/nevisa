//! Standalone Windows benchmark. Nevisa runs in a single process.
use std::{
    env, io,
    os::windows::io::{AsRawHandle, FromRawHandle, OwnedHandle, RawHandle},
    process::{Command, Stdio},
    thread,
    time::{Duration, Instant},
};

#[repr(C)]
#[derive(Default)]
struct Memory {
    size: u32,
    faults: u32,
    peak: usize,
    current: usize,
    other: [usize; 6],
}

#[link(name = "kernel32")]
unsafe extern "system" {
    fn OpenProcess(access: u32, inherit: i32, pid: u32) -> RawHandle;
    fn GetProcessTimes(h: RawHandle, created: &mut u64, exit: &mut u64,
                       kernel: &mut u64, user: &mut u64) -> i32;
    fn K32GetProcessMemoryInfo(h: RawHandle, info: &mut Memory, size: u32) -> i32;
}

fn cpu_ms(handle: RawHandle) -> io::Result<f64> {
    let (mut kernel, mut user) = (0, 0);
    if unsafe { GetProcessTimes(handle, &mut 0, &mut 0, &mut kernel, &mut user) } == 0 {
        return Err(io::Error::last_os_error());
    }
    Ok((kernel + user) as f64 / 10_000.)
}

fn memory(handle: RawHandle) -> io::Result<Memory> {
    let size = size_of::<Memory>() as u32;
    let mut m = Memory { size, ..Default::default() };
    if unsafe { K32GetProcessMemoryInfo(handle, &mut m, size) } == 0 {
        return Err(io::Error::last_os_error());
    }
    Ok(m)
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<_> = env::args_os().skip(1).collect();
    let [mode, first, second] = args.as_slice() else {
        return Err("Usage: bench pid PID SECONDS | bench wav EXE WAV".into());
    };
    let start = Instant::now();
    let (cpu, peak) = if mode == "pid" {
        let pid = first.to_string_lossy().parse()?;
        let seconds = second.to_string_lossy().parse()?;
        if seconds == 0 { return Err("Duration must be positive".into()); }
        let raw = unsafe { OpenProcess(0x410, 0, pid) };
        if raw.is_null() { return Err(io::Error::last_os_error().into()); }
        let _owned = unsafe { OwnedHandle::from_raw_handle(raw) };
        let before = cpu_ms(raw)?;
        let mut peak = memory(raw)?.current;
        let duration = Duration::from_secs(seconds);
        while start.elapsed() < duration {
            thread::sleep(duration.saturating_sub(start.elapsed()).min(Duration::from_millis(250)));
            peak = peak.max(memory(raw)?.current);
        }
        (cpu_ms(raw)? - before, peak)
    } else if mode == "wav" {
        let mut child = Command::new(first).args(["--cli", "--wav"]).arg(second)
            .stdout(Stdio::null()).spawn()?;
        let raw = child.as_raw_handle();
        let mut peak = 0;
        loop {
            if let Some(status) = child.try_wait()? {
                if !status.success() { return Err("Transcription failed".into()); }
                break;
            }
            if let Ok(m) = memory(raw) { peak = peak.max(m.current); }
            thread::sleep(Duration::from_millis(20));
        }
        if peak == 0 { return Err("No memory samples collected".into()); }
        (cpu_ms(raw)?, peak)
    } else {
        return Err("Expected pid or wav".into());
    };
    println!("Elapsed {:.3} s | CPU {:.2} ms | Peak sampled working set {:.2} MiB",
             start.elapsed().as_secs_f64(), cpu, peak as f64 / 1048576.);
    Ok(())
}
