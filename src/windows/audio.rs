use std::{
    io, ptr,
    sync::{
        Arc,
        atomic::{AtomicBool, AtomicUsize, Ordering},
        mpsc::{self, Receiver, TrySendError},
    },
    thread,
};

// One microphone session per process. Only the latest level is needed for the floating meter.
pub static LEVEL: std::sync::atomic::AtomicU8 = std::sync::atomic::AtomicU8::new(0);

const SAMPLES: usize = 1600; // 100 ms of mono PCM
type Block = Box<[i16]>;

#[repr(C)]
struct Format {
    pcm: u16, channels: u16, rate: u32, bytes_per_sec: u32,
    align: u16, bits: u16, extra: u16,
}

#[repr(C)]
struct Header {
    data: *mut i16, bytes: u32, recorded: u32, user: usize,
    flags: u32, loops: u32, next: *mut Header, reserved: usize,
}

#[link(name = "winmm")]
unsafe extern "system" {
    fn waveInGetNumDevs() -> u32;
    fn waveInOpen(h: *mut isize, device: u32, fmt: *const Format, callback: isize,
                  instance: usize, flags: u32) -> u32;
    fn waveInPrepareHeader(h: isize, header: *mut Header, len: u32) -> u32;
    fn waveInUnprepareHeader(h: isize, header: *mut Header, len: u32) -> u32;
    fn waveInAddBuffer(h: isize, header: *mut Header, len: u32) -> u32;
    fn waveInStart(h: isize) -> u32;
    fn waveInReset(h: isize) -> u32;
    fn waveInClose(h: isize) -> u32;
    fn waveInGetErrorTextW(code: u32, buf: *mut u16, size: u32) -> u32;
}

#[link(name = "kernel32")]
unsafe extern "system" {
    fn CreateEventW(attr: usize, manual: i32, initial: i32, name: usize) -> isize;
    fn WaitForSingleObject(event: isize, timeout: u32) -> u32;
    fn CloseHandle(h: isize) -> i32;
}

fn check(code: u32) -> Result<(), String> {
    if code == 0 { return Ok(()); }
    let mut buf = [0; 256];
    unsafe { waveInGetErrorTextW(code, buf.as_mut_ptr(), 256); }
    let end = buf.iter().position(|v| *v == 0).unwrap_or(buf.len());
    Err(format!("Mic ({code}): {}", String::from_utf16_lossy(&buf[..end])))
}

const HEADER_LEN: u32 = size_of::<Header>() as u32;

struct Device {
    handle: isize,
    event: isize,
    // Both allocations stay pinned until reset returns the buffers to us.
    headers: Box<[Header; 8]>,
    data: Box<[[i16; SAMPLES]; 8]>,
    prepared: usize,
}

impl Drop for Device {
    fn drop(&mut self) {
        unsafe {
            if self.handle != 0 {
                waveInReset(self.handle);
                for header in &mut self.headers[..self.prepared] {
                    waveInUnprepareHeader(self.handle, header, HEADER_LEN);
                }
                waveInClose(self.handle);
            }
            CloseHandle(self.event);
        }
    }
}

impl Device {
    fn open() -> Result<Self, String> {
        let fmt = Format { pcm: 1, channels: 1, rate: 16000, bytes_per_sec: 32000,
                           align: 2, bits: 16, extra: 0 };
        unsafe {
            if waveInGetNumDevs() == 0 {
                return Err("No microphone. Check Sound settings and try again.".into());
            }
            let event = CreateEventW(0, 0, 0, 0);
            if event == 0 { return Err(io::Error::last_os_error().to_string()); }
            let mut dev = Self {
                handle: 0, event, headers: Box::new(std::mem::zeroed()),
                data: Box::new([[0; SAMPLES]; 8]), prepared: 0,
            };
            // WAVE_MAPPER rechecks the default device on each new recording.
            check(waveInOpen(&mut dev.handle, u32::MAX, &fmt, event, 0, 0x50000))
                .map_err(|e| format!("Check Windows sound settings. {e}"))?;
            for (hdr, data) in dev.headers.iter_mut().zip(dev.data.iter_mut()) {
                hdr.data = data.as_mut_ptr();
                hdr.bytes = size_of_val(data) as u32;
                check(waveInPrepareHeader(dev.handle, hdr, HEADER_LEN))?;
                dev.prepared += 1;
                check(waveInAddBuffer(dev.handle, hdr, HEADER_LEN))?;
            }
            check(waveInStart(dev.handle))?;
            Ok(dev)
        }
    }

    fn capture(&mut self, stop: &AtomicBool, tx: mpsc::SyncSender<Block>,
               count: &AtomicUsize) -> Result<(), String> {
        let mut next = 0;
        let mut received = false;
        let mut last = std::time::Instant::now();
        loop {
            let draining = stop.load(Ordering::Acquire);
            if draining {
                check(unsafe { waveInReset(self.handle) })?;
            } else if unsafe { WaitForSingleObject(self.event, 100) } == u32::MAX {
                return Err(io::Error::last_os_error().to_string());
            }
            for _ in 0..self.headers.len() {
                let hdr = &raw mut self.headers[next];
                // WHDR_DONE transfers the completed buffer back from the driver.
                if unsafe { ptr::read_volatile(&raw const (*hdr).flags) } & 1 == 0 { break; }
                let n = unsafe { (*hdr).recorded } as usize / 2;
                if n > 0 {
                    last = std::time::Instant::now();
                    received = true;
                    let peak=self.data[next][..n].iter().map(|s|s.unsigned_abs()).max().unwrap_or(0);
                    LEVEL.store(((peak as f32 / 96.).sqrt() as u8).min(10), Ordering::Relaxed);
                    count.fetch_add(n, Ordering::Relaxed);
                    match tx.try_send(self.data[next][..n].into()) {
                        Ok(()) => (),
                        Err(TrySendError::Disconnected(_)) => return Ok(()),
                        Err(TrySendError::Full(_)) => return Err("Recognition fell behind. Try a fixed language.".into()),
                    }
                }
                if !draining {
                    check(unsafe { waveInAddBuffer(self.handle, hdr, HEADER_LEN) })?;
                }
                next = (next + 1) % self.headers.len();
            }
            if draining || last.elapsed().as_secs() >= 4 {
                return if draining && received { Ok(()) }
                       else { Err("No samples. Check your default microphone.".into()) };
            }
        }
    }
}

pub struct Recording {
    pub blocks: Receiver<Block>,
    pub captured: Arc<AtomicUsize>,
    thread: thread::JoinHandle<Result<(), String>>,
}

impl Recording {
    pub fn start(stop: Arc<AtomicBool>) -> Result<Self, String> {
        LEVEL.store(0, Ordering::Relaxed);
        let (tx, blocks) = mpsc::sync_channel(600); // at most one minute of backlog
        let (ready, opened) = mpsc::channel();
        let captured = Arc::new(AtomicUsize::new(0));
        let count = captured.clone();
        let thread = thread::Builder::new().spawn(move || {
            let mut mic = match Device::open() {
                Ok(mic) => mic,
                Err(err) => { let _ = ready.send(Err(err)); return Ok(()); }
            };
            if ready.send(Ok(())).is_err() { return Ok(()); }
            mic.capture(&stop, tx, &count)
        }).map_err(|e| e.to_string())?;
        opened.recv().map_err(|_| "Microphone failed to start")??;
        Ok(Self { blocks, captured, thread })
    }

    pub fn finish(self) -> Result<(), String> {
        self.thread.join().map_err(|_| "Microphone thread failed")?
    }
}

pub fn pcm(sample: i16) -> f32 { sample as f32 / 32768.0 }
