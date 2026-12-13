use crate::{live, media, models, win::wide};
use std::{
    ffi::OsString,
    fs::{self, File},
    io::Write,
    os::windows::ffi::{OsStrExt, OsStringExt},
    path::{Path, PathBuf},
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

#[repr(C)]
#[derive(Default)]
struct OpenFileName {
    size: u32, owner: isize, instance: isize,
    filter: *const u16, custom: *mut u16, max_custom: u32, index: u32,
    file: *mut u16, max_file: u32, file_title: *mut u16, max_title: u32,
    directory: *const u16, title: *const u16, flags: u32, offset: u16, extension: u16,
    default_ext: *const u16, data: isize, hook: usize, template: usize,
    reserved: usize, reserved2: u32, flags_ex: u32,
}

#[link(name = "comdlg32")]
unsafe extern "system" {
    fn GetOpenFileNameW(info: *mut OpenFileName) -> i32;
    fn GetSaveFileNameW(info: *mut OpenFileName) -> i32;
    fn CommDlgExtendedError() -> u32;
}

pub fn choose(panel: isize, input: Option<&Path>) -> Result<Option<PathBuf>, String> {
    let save = input.is_some();
    let mut path = vec![0u16; 32768];
    if let Some(input) = input {
        let suggested = input.with_extension("txt");
        let name: Vec<_> = suggested.as_os_str().encode_wide().collect();
        if name.len() < path.len() { path[..name.len()].copy_from_slice(&name); }
    }
    let filter = wide(if save { "Text files (*.txt)\0*.txt\0" }
                      else { "Audio files\0*.wav;*.mp3;*.m4a;*.aac;*.flac;*.wma\0" });
    let title = wide(if save { "Save transcript" } else { "Choose one audio file" });
    let ext = wide("txt");
    let mut info = OpenFileName {
        size: size_of::<OpenFileName>() as u32, owner: panel, filter: filter.as_ptr(),
        file: path.as_mut_ptr(), max_file: path.len() as u32, index: 1, title: title.as_ptr(),
        // Explorer, no recent history, keep current directory, require existing parent.
        flags: 0x80000 | 0x02000000 | 8 | 0x800 | 4 | if save { 2 } else { 0x1000 },
        ..Default::default()
    };
    if save { info.default_ext = ext.as_ptr(); }
    let ok = unsafe { if save { GetSaveFileNameW(&mut info) } else { GetOpenFileNameW(&mut info) } };
    if ok == 0 {
        let code = unsafe { CommDlgExtendedError() };
        return if code == 0 { Ok(None) } else { Err(format!("File dialog failed ({code})")) };
    }
    let len = path.iter().position(|&n| n == 0).unwrap_or(path.len());
    let selected = PathBuf::from(OsString::from_wide(&path[..len]));
    if !save && is_text(&selected) { return Err("Choose an audio file.".into()); }
    Ok(Some(selected))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn text_output_is_utf8_and_preserves_existing_files_until_confirmed() {
        let dir = std::env::temp_dir().join(format!("deskdict-test-{}", std::process::id()));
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
