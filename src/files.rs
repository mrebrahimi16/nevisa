use crate::{live, models};
#[cfg(windows)]
use crate::media;
use std::{
    fs::{self, File},
    io::Write,
    path::Path,
};
use tinyasr::{Event, Session};

pub fn transcribe(path: &Path, lang: usize, mut progress: impl FnMut(usize) -> Result<(), String>)
    -> Result<String, String>
{
    let models = models()?;
    let mut session = Session::new(&models, live::languages(lang), Default::default());
    let mut text = String::new();
    let mut collect = |events: Vec<Event>| {
        for event in events {
            if let Event::Commit(words) = event {
                for word in words {
                    if !text.is_empty() && !word.join { text.push(' '); }
                    text.push_str(&word.text);
                }
            }
        }
    };
    let mut samples = 0usize;
    media::read(path, |audio| {
        samples += audio.len();
        progress(samples / 16000)?;
        collect(session.push(audio));
        Ok(())
    })?;
    collect(session.finish());
    if text.trim().is_empty() { return Err("No speech detected. No file saved.".into()); }
    Ok(text)
}

fn is_text(path: &Path) -> bool {
    path.extension().is_some_and(|s| s.eq_ignore_ascii_case("txt"))
}

pub fn save(path: &Path, text: &str, overwrite: bool) -> Result<(), String> {
    if !is_text(path) { return Err("Choose a filename ending in .txt".into()); }
    if text.trim().is_empty() { return Err("No speech detected. No file saved.".into()); }

    // Replace a confirmed destination only after the complete transcript is on disk.
    let temporary = path.with_extension(format!("txt.{}.tmp", std::process::id()));
    let output = if overwrite { &temporary } else { path };
    let mut file = File::create_new(output).map_err(|e| format!("Cannot save text: {e}"))?;
    let result = writeln!(file, "{text}").and_then(|_| file.sync_all());
    drop(file);
    let result = result.and_then(|_| if overwrite { fs::rename(output, path) } else { Ok(()) });
    if let Err(e) = result {
        let _ = fs::remove_file(output);
        return Err(format!("Cannot save text: {e}"));
    }
    Ok(())
}

#[cfg(windows)]
#[path="windows/dialog.rs"]
mod dialog;
#[cfg(windows)]
pub use dialog::choose;

#[cfg(not(windows))]
mod media {
    pub fn read(path: &std::path::Path, mut feed: impl FnMut(&[f32])->Result<(),String>) -> Result<(),String> {
        let bytes = std::fs::read(path).map_err(|e|e.to_string())?;
        let mut audio = Vec::with_capacity(1600);
        for block in crate::wav(&bytes)?.chunks(3200) {
            audio.clear();
            audio.extend(block.chunks_exact(2).map(|p| crate::audio::pcm(i16::from_le_bytes([p[0],p[1]]))));
            feed(&audio)?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn text_output_is_utf8_and_preserves_existing_files_until_confirmed() {
        let dir = std::env::temp_dir().join(format!("nevisa-test-{}", std::process::id()));
        fs::create_dir(&dir).unwrap();
        let path = dir.join("گفتار.txt");
        save(&path, "سلام", false).unwrap();
        assert!(save(&path, "replace", false).is_err());
        assert!(save(&path, " ", true).is_err());
        assert!(save(&path.with_extension("wav"), "audio", true).is_err());
        assert_eq!(fs::read_to_string(&path).unwrap(), "سلام\n");
        save(&path, "Hello", true).unwrap();
        assert_eq!(fs::read_to_string(&path).unwrap(), "Hello\n");
        fs::remove_file(path).unwrap();
        fs::remove_dir(dir).unwrap();
    }
}
