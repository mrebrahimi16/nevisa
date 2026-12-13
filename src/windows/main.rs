mod audio;
mod gui;
mod live;
mod dot;
mod win;

use audio::{Recording, pcm};
use std::{
    env, fs, io::{self, Write}, process::ExitCode,
    sync::{Arc, atomic::{AtomicBool, Ordering}},
};
use tinyasr::{DEFAULT_BEAM, Models, Transcription};

fn models() -> Result<Models, String> {
    let path = env::current_exe().map_err(|e| e.to_string())?
        .with_file_name("models");
    deskdict_engine::load_models(&path).map_err(|e| format!("Check files in models folder. {e}"))
}

fn wav(bytes: &[u8]) -> Result<&[u8], &'static str> {
    const BAD: &str = "Invalid or truncated WAV file";
    const FORMAT: &str = "Expected mono 16000 Hz 16-bit PCM WAV";
    let size = |b: &[u8]| u32::from_le_bytes(b.try_into().unwrap()) as usize;
    if bytes.len() < 12 || &bytes[..4] != b"RIFF" || &bytes[8..12] != b"WAVE" {
        return Err(BAD);
    }
    let mut chunks = bytes.get(12..8 + size(&bytes[4..8])).ok_or(BAD)?;
    let mut valid = false;
    while chunks.len() >= 8 {
        let n = size(&chunks[4..8]);
        let chunk = chunks.get(8..8 + n).ok_or(BAD)?;
        match &chunks[..4] {
            b"fmt " => {
                if chunk.len() < 16 || chunk[..4] != [1, 0, 1, 0] ||
                    size(&chunk[4..8]) != 16000 || chunk[12..16] != [2, 0, 16, 0] {
                    return Err(FORMAT);
                }
                valid = true;
            }
            b"data" if valid && n % 2 == 0 => return Ok(chunk),
            _ => (),
        }
        chunks = chunks.get(8 + n + n % 2..).ok_or(BAD)?;
    }
    Err(BAD)
}

fn microphone() -> Result<Vec<f32>, String> {
    let stop = Arc::new(AtomicBool::new(false));
    let mic = Recording::start(stop.clone())?;
    let read = std::thread::spawn(move || {
        let mut audio = Vec::new();
        for block in &mic.blocks {
            audio.extend(block.iter().copied().map(pcm));
        }
        mic.finish().map(|_| audio)
    });
    eprintln!("Recording. Press Enter to finish.");
    let input = io::stdin().read_line(&mut String::new());
    stop.store(true, Ordering::Release);
    input.map_err(|e| e.to_string())?;
    read.join().map_err(|_| "Recording failed")?
}

fn cli() -> Result<(), String> {
    let mut args = env::args_os().skip(1);
    let mut language = "en";
    let mut file = None;
    while let Some(arg) = args.next() {
        match arg.to_str() {
            Some("--cli") => (),
            Some("--help" | "-h") => {
                println!("DeskDict.exe                     Open the Windows panel\n\
                          DeskDict.exe --cli [--lang en|fa] [--wav FILE]\n\
                          Without a WAV, record the default microphone until Enter.\n\
                          WAV format: mono, 16000 Hz, 16-bit PCM.");
                return Ok(());
            }
            Some("--lang") => language = match args.next().as_deref().and_then(|v| v.to_str()) {
                Some("en") => "en",
                Some("fa") => "fa",
                _ => return Err("Expected --lang en or --lang fa".into()),
            },
            Some("--wav") => file = Some(args.next().ok_or("Missing WAV path")?),
            _ => return Err(format!("Unknown option {}. See --help.", arg.to_string_lossy())),
        }
    }
    let audio = if let Some(path) = file {
        let bytes = fs::read(path).map_err(|e| e.to_string())?;
        wav(&bytes)?.chunks_exact(2)
            .map(|pair| pcm(i16::from_le_bytes([pair[0], pair[1]]))).collect()
    } else {
        microphone()?
    };
    let models = models()?;
    let mut text = String::new();
    for word in Transcription::new(&models, &audio, &[language], DEFAULT_BEAM).flatten() {
        if !text.is_empty() && !word.join { text.push(' '); }
        text.push_str(&word.text);
    }
    writeln!(io::stdout().lock(), "{text}").map_err(|e| e.to_string())
}

fn main() -> ExitCode {
    if env::args_os().len() == 1 {
        return gui::run();
    }
    match cli() {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("{error}");
            ExitCode::FAILURE
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wav_skips_padded_metadata_and_checks_format_and_length() {
        let mut bytes = b"RIFF0\0\0\0WAVEJUNK\x01\0\0\0x\0fmt \x10\0\0\0\x01\0\x01\0\x80\x3e\0\0\0\x7d\0\0\x02\0\x10\0data\x02\0\0\0\xff\x7f".to_vec();
        assert_eq!(wav(&bytes).unwrap(), [255, 127]);
        assert!(wav(&bytes[..54]).is_err());
        bytes[32] = 2;
        assert!(wav(&bytes).is_err());
    }
}
