use crate::live::{Live,Update,LANGUAGES,PAUSES};
use std::{cell::RefCell, ffi::{c_char,CString}, process::ExitCode, sync::atomic::Ordering};

unsafe extern "C" {
    fn desktop(toggle: bool) -> i32;
    fn display(status: *const c_char, active: bool, stopping: bool, copy: bool);
    fn insert_phrase(text: *const c_char) -> bool;
    fn copy_text(text: *const c_char);
}

#[derive(Default)]
struct App {
    live: Option<Live>,
    last: String,
    fallback: bool,
    stopping: bool,
    listening: bool,
}

thread_local! { static APP: RefCell<App> = RefCell::default(); }

impl App {
    fn status(&self, message: &str) {
        let text = CString::new(message).unwrap_or_default();
        unsafe { display(text.as_ptr(),self.live.is_some(),self.stopping,!self.last.is_empty()); }
    }
    fn stop(&mut self) {
        if let Some(live) = &self.live {
            live.stop.store(true, Ordering::Release);
            self.stopping = true;
            self.status("Transcribing your speech");
        }
    }
}

// Native controls call these only on the main thread. A timer runs only during recording.
#[unsafe(no_mangle)]
extern "C" fn toggle_record(lang:usize, pause:usize) -> bool {
    APP.with_borrow_mut(|app| {
        if app.live.is_some() { app.stop(); return false; }
        if lang >= LANGUAGES.len() || pause >= PAUSES.len() { return false; }
        match Live::start(0,lang,PAUSES[pause],None) {
            Ok(live) => {
                app.live=Some(live);
                app.fallback=false;
                app.listening=false;
                app.stopping=false;
                app.status("Opening microphone");
                true
            }
            Err(e) => { app.status(&e.to_string()); false }
        }
    })
}

#[unsafe(no_mangle)]
extern "C" fn poll_events() -> bool {
    APP.with(|cell| {
        let Ok(mut app)=cell.try_borrow_mut() else { return true };
        while let Some(event)=app.live.as_ref().and_then(|l|l.updates.try_recv().ok()) {
            match event {
                Update::Listening => {
                    app.listening=true;
                    app.last.clear();
                    if !app.stopping {app.status("Listening. Speak now");}
                }
                Update::Text(words) => {
                    app.last.push_str(&words);
                    if !app.fallback {
                        app.fallback = !CString::new(words).is_ok_and(|s|unsafe {insert_phrase(s.as_ptr())});
                    }
                    app.status(if app.fallback {"Use Copy"} else if app.stopping {"Transcribing your speech"} else {"Listening. Speak now"});
                }
                Update::Done(result) => {
                    app.live=None;
                    app.stopping=false;
                    match result {
                        Err(e)=>app.status(&e),
                        Ok(()) if !app.listening || app.last.is_empty()=>app.status("No speech heard"),
                        Ok(()) if app.fallback=>app.status("Use Copy"),
                        Ok(())=>app.status("Ready"),
                    }
                    return false;
                }
                _=>()
            }
        }
        app.live.is_some()
    })
}

#[unsafe(no_mangle)]
extern "C" fn copy_last() {
    APP.with_borrow(|app| {
        if let Ok(text)=CString::new(app.last.as_str()) {
            unsafe { copy_text(text.as_ptr()); }
        }
    });
}

pub fn run() -> ExitCode {
    let toggle=std::env::args_os().nth(1).is_some();
    if unsafe { desktop(toggle) }==0 {ExitCode::SUCCESS} else {ExitCode::FAILURE}
}
