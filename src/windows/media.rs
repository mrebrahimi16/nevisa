//! Windows Media Foundation decodes local audio into mono 16 kHz PCM.
//! Load it on demand so the microphone and CLI still run on Windows N.
use std::{ffi::CStr, os::windows::ffi::OsStrExt, path::Path, ptr, slice};

#[link(name = "ole32")]
unsafe extern "system" {
    fn CoInitializeEx(reserved: usize, mode: u32) -> i32;
    fn CoUninitialize();
}

#[link(name = "kernel32")]
unsafe extern "system" {
    fn LoadLibraryExW(name: *const u16, file: isize, flags: u32) -> isize;
    fn FreeLibrary(module: isize) -> i32;
    fn GetProcAddress(module: isize, name: *const i8) -> *const ();
}

const MISSING: &str = "Windows Media Foundation is unavailable.";
const AUDIO: u32 = 0xfffffffd; // MF_SOURCE_READER_FIRST_AUDIO_STREAM

struct Library(isize);

impl Library {
    fn open(name: &str) -> Result<Self, String> {
        let handle = unsafe { LoadLibraryExW(crate::win::wide(name).as_ptr(), 0, 0x800) };
        if handle == 0 { Err(MISSING.into()) } else { Ok(Self(handle)) }
    }

    fn symbol(&self, name: &CStr) -> Result<*const (), String> {
        let addr = unsafe { GetProcAddress(self.0, name.as_ptr()) };
        if addr.is_null() { Err(MISSING.into()) } else { Ok(addr) }
    }
}

impl Drop for Library {
    fn drop(&mut self) { unsafe { FreeLibrary(self.0); } }
}

struct Runtime(unsafe extern "system" fn() -> i32);
impl Drop for Runtime {
    fn drop(&mut self) { unsafe { (self.0)(); CoUninitialize(); } }
}

// Only the methods used below are named. Layout follows mfobjects.h and mfreadwrite.h.
type Raw = *mut *const Unknown;
#[repr(C)]
struct Unknown {
    query_and_addref: [usize; 2],
    release: unsafe extern "system" fn(Raw) -> u32,
}
#[repr(C)]
struct Reader {
    base: Unknown,
    get_selection: usize,
    select: unsafe extern "system" fn(Raw, u32, i32) -> i32,
    get_types: [usize; 2],
    set_type: unsafe extern "system" fn(Raw, u32, usize, Raw) -> i32,
    position: usize,
    read: unsafe extern "system" fn(Raw, u32, u32, usize, *mut u32, usize, *mut Raw) -> i32,
}
#[repr(C)]
struct Sample {
    base: Unknown,
    attributes: [usize; 30],
    sample_methods: [usize; 8],
    contiguous: unsafe extern "system" fn(Raw, *mut Raw) -> i32,
}
#[repr(C)]
struct Buffer {
    base: Unknown,
    lock: unsafe extern "system" fn(Raw, *mut *mut u8, usize, *mut u32) -> i32,
    unlock: unsafe extern "system" fn(Raw) -> i32,
}

#[derive(Default)]
struct Object(Raw);

impl Drop for Object {
    fn drop(&mut self) {
        if !self.0.is_null() { unsafe { ((**self.0).release)(self.0); } }
    }
}

fn check(hr: i32) -> Result<(), String> {
    if hr < 0 { Err(format!("Cannot decode audio. Check the file or codec (0x{hr:08X}).")) }
    else { Ok(()) }
}

pub fn read(path: &Path, mut consume: impl FnMut(&[f32]) -> Result<(), String>) -> Result<(), String> {
    if !path.is_file() { return Err("Select an existing audio file.".into()); }
    let path = std::path::absolute(path).map_err(|e| e.to_string())?;
    let name: Vec<_> = path.as_os_str().encode_wide().chain([0]).collect();
    let platform = Library::open("mfplat.dll")?;
    let source = Library::open("mfreadwrite.dll")?;
    unsafe {
        use std::mem::transmute;
        let startup: unsafe extern "system" fn(u32, u32) -> i32 =
            transmute(platform.symbol(c"MFStartup")?);
        let shutdown = transmute::<_, unsafe extern "system" fn() -> i32>(
            platform.symbol(c"MFShutdown")?);
        let create_type: unsafe extern "system" fn(*mut Raw) -> i32 =
            transmute(platform.symbol(c"MFCreateMediaType")?);
        let init_wave: unsafe extern "system" fn(Raw, *const u16, u32) -> i32 =
            transmute(platform.symbol(c"MFInitMediaTypeFromWaveFormatEx")?);
        let open: unsafe extern "system" fn(*const u16, usize, *mut Raw) -> i32 =
            transmute(source.symbol(c"MFCreateSourceReaderFromURL")?);

        check(CoInitializeEx(0, 0))?;
        if let Err(e) = check(startup(0x20070, 1)) {
            CoUninitialize();
            return Err(e);
        }
        let _runtime = Runtime(shutdown);
        let mut reader = Object::default();
        check(open(name.as_ptr(), 0, &mut reader.0))?;
        let methods = &*(*reader.0).cast::<Reader>();
        check((methods.select)(reader.0, 0xfffffffe, 0))?;
        check((methods.select)(reader.0, AUDIO, 1))?;
        let mut media = Object::default();
        check(create_type(&mut media.0))?;
        // Packed WAVEFORMATEX, including the zero high words of both DWORD rates.
        let format = [1u16, 1, 16000, 0, 32000, 0, 2, 16, 0];
        check(init_wave(media.0, format.as_ptr(), 18))?;
        check((methods.set_type)(reader.0, AUDIO, 0, media.0))?;

        let mut pcm = Vec::new();
        loop {
            let mut sample = Object::default();
            let mut flags = 0;
            check((methods.read)(reader.0, AUDIO, 0, 0, &mut flags, 0, &mut sample.0))?;
            if flags & 0x21 != 0 { return Err("Audio decoding failed or format changed.".into()); }
            if !sample.0.is_null() {
                let mut buf = Object::default();
                let sample_api = &*(*sample.0).cast::<Sample>();
                check((sample_api.contiguous)(sample.0, &mut buf.0))?;
                let buffer = &*(*buf.0).cast::<Buffer>();
                let mut data = ptr::null_mut();
                let mut len = 0;
                check((buffer.lock)(buf.0, &mut data, 0, &mut len))?;
                if len % 2 != 0 || (len != 0 && data.is_null()) {
                    (buffer.unlock)(buf.0);
                    return Err("Incomplete audio sample.".into());
                }
                pcm.clear();
                if len != 0 {
                    let bytes = slice::from_raw_parts(data, len as usize);
                    pcm.extend(bytes.chunks_exact(2)
                        .map(|pair| crate::audio::pcm(i16::from_le_bytes([pair[0], pair[1]]))));
                }
                check((buffer.unlock)(buf.0))?;
                if !pcm.is_empty() { consume(&pcm)?; }
            }
            if flags & 2 != 0 { break; }
        }
        Ok(())
    }
}
