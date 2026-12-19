#[cfg_attr(windows,path="windows/audio.rs")]
#[cfg_attr(not(windows),path="desktop/audio.rs")]
mod audio;
#[cfg_attr(windows,path="windows/gui.rs")]
#[cfg_attr(not(windows),path="desktop/gui.rs")]
mod gui;
mod live;
mod files;
#[cfg(windows)]
#[path="windows/dot.rs"]
mod dot;
#[cfg(windows)]
#[path="windows/win.rs"]
mod win;
#[cfg(windows)]
#[path="windows/media.rs"]
mod media;

use audio::{Recording, pcm};
use std::{
    env, fs, io::{self, Write}, process::ExitCode,
    sync::{Arc, atomic::{AtomicBool, Ordering}},
};
use tinyasr::{DEFAULT_BEAM, Models, Transcription};

fn models() -> Result<Models, String> {
    let path = env::current_exe().map_err(|e| e.to_string())?
        .with_file_name("models");
    #[cfg(target_os="macos")]
    let path = if path.is_dir() {path} else {path.parent().unwrap().join("../Resources/models")};
    nevisa::load_models(&path).map_err(|e| format!("Check files in models folder. {e}"))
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
    let mut language = None;
    let mut file = None;
    let mut output = None;
    while let Some(arg) = args.next() {
        match arg.to_str() {
            Some("--cli") => (),
            Some("--help" | "-h") => {
                let app = if cfg!(windows) { "Nevisa.exe" } else { "Nevisa" };
                let formats = if cfg!(windows) { "Windows audio codecs" } else { "mono 16 kHz 16-bit PCM WAV" };
                println!("{app}                     Open the desktop panel\n\
                          {app} --cli [--lang en|fa] [--wav FILE] [--output FILE.txt]\n\
                          {app} --cli --file AUDIO [--lang auto|en|fa] [--output FILE.txt]\n\
                          --file uses {formats} and defaults to automatic language.\n\
                          --output creates a new UTF-8 text file without overwriting.\n\
                          Without a WAV, record the default microphone until Enter.\n\
                          WAV format: mono, 16000 Hz, 16-bit PCM.");
                return Ok(());
            }
            Some("--lang") => language = Some(match args.next().as_deref().and_then(|v| v.to_str()) {
                Some("en") => "en",
                Some("fa") => "fa",
                Some("auto") => "auto",
                _ => return Err("Expected --lang auto, en or fa".into()),
            }),
            Some("--wav" | "--file") => {
                if file.is_some() { return Err("Select one input file at a time.".into()); }
                file = Some((arg == "--file", args.next().ok_or("Missing audio path")?));
            }
            Some("--output") => output = Some(args.next().ok_or("Missing output path")?),
            _ => return Err(format!("Unknown option {}. See --help.", arg.to_string_lossy())),
        }
    }
    let print = |text: &str| match &output {
        Some(path) => files::save(std::path::Path::new(path), text, false),
        None => writeln!(io::stdout().lock(), "{text}").map_err(|e| e.to_string()),
    };
    if let Some((true, path)) = &file {
        let lang = match language { Some("en") => 1, Some("fa") => 2, _ => 0 };
        let text = files::transcribe(std::path::Path::new(path), lang, |_| Ok(()))?;
        return print(&text);
    }
    let language = language.unwrap_or("en");
    if language == "auto" { return Err("Use --file for automatic language detection.".into()); }
    let audio = if let Some((_, path)) = file {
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
    print(&text)
}

fn main() -> ExitCode {
    #[cfg(target_os="linux")]
    if env::args_os().len()==2 && env::args_os().nth(1).unwrap()=="--toggle" { return gui::run(); }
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
