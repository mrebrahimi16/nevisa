use super::is_text;
use crate::win::wide;
use std::{ffi::OsString, os::windows::ffi::{OsStrExt, OsStringExt}, path::{Path,PathBuf}};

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
