use std::{
    env, fs,
    io::{self, Read, Write},
    process::ExitCode,
};
use tinyasr::{DEFAULT_BEAM, Event, Files, Models, Session, Transcription};

fn recognize() -> Result<(), Box<dyn std::error::Error>> {
    let lang = env::args().nth(1).ok_or("expected en, fa or auto")?;
    if !matches!(lang.as_str(), "en" | "fa" | "auto") {
        return Err("expected en, fa or auto".into());
    }
    let base = env::current_exe()?.parent().unwrap().join("models");
    let asr = fs::read(base.join("en-fa.tzf"))?;
    let vad = fs::read(base.join("silero_vad.onnx"))?;
    let mut models = Models::load(Files {
        asr: &asr,
        vad: &vad,
    })?;
    models.set_threads(std::thread::available_parallelism().map_or(1, |n| n.get().min(4)));
    if env::args().nth(2).as_deref() == Some("--stream") {
        let silence_ms: u32 = env::args().nth(3).as_deref().unwrap_or("1000").parse()?;
        if !(200..=3000).contains(&silence_ms) { return Err("pause must be 200 to 3000 ms".into()); }
        let languages: Vec<&str> = if lang == "auto" { vec!["en", "fa"] } else { vec![&lang] };
        let mut session = Session::new(&models, &languages, Default::default());
        session.set_silence_frames(silence_ms.div_ceil(40));
        let mut input = io::stdin().lock();
        let mut output = io::stdout().lock();
        let mut first = true;
        let mut processed = 0usize;
        let mut reported = 0usize;
        let mut bytes = [0u8; 10240];
        let framed = env::args().nth(4).as_deref() == Some("--framed");
        loop {
            let mut switch = None;
            let used = if framed {
                let mut header = [0u8; 4];
                if input.read(&mut header[..1])? == 0 { 0 } else {
                    input.read_exact(&mut header[1..])?;
                    match u32::from_le_bytes(header) {
                        u32::MAX => { switch = Some("en"); 0 },
                        n if n == u32::MAX - 1 => { switch = Some("fa"); 0 },
                        n if n > 0 && n <= bytes.len() as u32 => {
                            input.read_exact(&mut bytes[..n as usize])?;
                            n as usize
                        },
                        _ => return Err("invalid audio frame".into()),
                    }
                }
            } else {
                let mut used = 0;
                while used < bytes.len() {
                    let n = input.read(&mut bytes[used..])?;
                    if n == 0 { break; }
                    used += n;
                }
                used
            };
            if used % 2 != 0 { return Err("incomplete PCM sample".into()); }
            let audio: Vec<_> = bytes[..used].chunks_exact(2)
                .map(|v| i16::from_le_bytes([v[0], v[1]]) as f32 / 32768.0).collect();
            let events = if used == 0 { session.finish() } else { session.push(&audio) };
            for event in events {
                match event {
                    Event::Commit(words) => {
                        let mut text = String::new();
                        for word in words {
                            if !first && !word.join { text.push(' '); }
                            first = false;
                            text.push_str(&word.text);
                        }
                        if !text.is_empty() { writeln!(output, "T{text}")?; output.flush()?; }
                    },
                    Event::Language(code) if lang == "auto" => {
                        writeln!(output, "L{code}")?;
                        output.flush()?;
                    },
                    _ => {},
                }
            }
            processed += used / 2;
            if processed - reported >= 16000 {
                writeln!(output, "P{processed}")?;
                output.flush()?;
                reported = processed;
            }
            if let Some(next) = switch {
                session = Session::new(&models, &[next], Default::default());
                session.set_silence_frames(silence_ms.div_ceil(40));
            } else if used == 0 { break; }
        }
        return Ok(());
    }
    if lang == "auto" { return Err("auto requires --stream".into()); }
    let mut bytes = Vec::new();
    io::stdin().read_to_end(&mut bytes)?;
    if bytes.len() % 2 != 0 {
        return Err("incomplete PCM sample".into());
    }
    let audio: Vec<_> = bytes
        .chunks_exact(2)
        .map(|v| i16::from_le_bytes([v[0], v[1]]) as f32 / 32768.0)
        .collect();
    let mut text = String::new();
    for word in Transcription::new(&models, &audio, &[&lang], DEFAULT_BEAM).flatten() {
        if !text.is_empty() && !word.join {
            text.push(' ');
        }
        text.push_str(&word.text);
    }
    println!("{text}");
    Ok(())
}

fn main() -> ExitCode {
    match recognize() {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("{error}");
            ExitCode::FAILURE
        }
    }
}
