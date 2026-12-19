#[path="gui/panel.rs"]
mod panel;
use panel::State;
use crate::{
    dot::{self, Point},
    live::{LANGUAGES, Live, PAUSES, UPDATE, Update},
    win::*,
};
use std::{path::PathBuf, process::ExitCode, sync::atomic::Ordering};

const COMMAND: u32 = 0x8001;
const HOTKEY: u32 = 0x0312;
const WM_CLOSE: u32 = 0x0010;
const WM_COMMAND: u32 = 0x0111;
const WM_MOUSEACTIVATE: u32 = 0x0021;
const WM_MOUSEMOVE: u32 = 0x0200;
const WM_LBUTTONDOWN: u32 = 0x0201;
const WM_LBUTTONUP: u32 = 0x0202;
const WM_RBUTTONUP: u32 = 0x0205;
const WM_CAPTURECHANGED: u32 = 0x0215;
const DOT: i32 = 101;
const RECORD: i32 = 102;
const LANGUAGE: i32 = 103;
const THEME: i32 = 116;
const PAUSE: i32 = 104;
const SOUND: i32 = 105;
const COPY: i32 = 106;
const STATUS: i32 = 108;
const FILE: i32 = 109;
const CB_ADDSTRING: u32 = 0x0143;
const CB_GETCURSEL: u32 = 0x0147;
const CB_SETCURSEL: u32 = 0x014e;

fn fill_choices(panel: isize, id: i32, choices: &[impl AsRef<str>], default: usize) -> bool {
    unsafe {
        let control = GetDlgItem(panel, id);
        if control == 0 { return false; }
        for (index, label) in choices.iter().enumerate() {
            if SendMessageW(control, CB_ADDSTRING, 0, wide(label.as_ref()).as_ptr() as isize) != index as isize {
                return false;
            }
        }
        SendMessageW(control, CB_SETCURSEL, default, 0) == default as isize
    }
}

// Keep state in the message loop so synchronous Win32 callbacks cannot borrow it twice.
unsafe extern "system" fn dialog(hwnd: isize, msg: u32, w: usize, _: isize) -> isize {
    let action = match msg {
        WM_MOUSEACTIVATE => {
            unsafe { SetWindowLongPtrW(hwnd, 0, 3); } // DWLP_MSGRESULT = MA_NOACTIVATE
            return 1;
        }
        WM_COMMAND if w >> 16 == 0 => w & 0xffff,
        WM_CLOSE => 2,
        _ => return 0,
    };
    unsafe { PostMessageW(hwnd, COMMAND, action, 0); }
    1
}

#[link(name = "user32")]
unsafe extern "system" {
    fn SetWindowLongPtrW(hwnd: isize, index: i32, value: isize) -> isize;
}

fn place(hwnd: isize, side: Option<i32>) {
    unsafe {
        let mut area = [0; 4];
        let mut rect = [0; 4];
        SystemParametersInfoW(0x0030, 0, &mut area, 0);
        GetWindowRect(hwnd, &mut rect);
        let width = side.unwrap_or(rect[2] - rect[0]);
        let height = side.unwrap_or(rect[3] - rect[1]);
        let x = (area[2] - width - 12).max(area[0]);
        let y = ((area[1] + area[3] - height) / 2).max(area[1]);
        SetWindowPos(hwnd, -1, x, y, width, height, 0x10);
    }
}

struct Drag {
    from: Point,
    origin: Point,
    moved: bool,
}

#[derive(Default)]
struct Transcript {
    destination: Option<Target>,
    last: String,
    fresh: bool,
    failed: bool,
}

impl Transcript {
    fn begin(&mut self, destination: Option<Target>) {
        self.destination = destination;
        self.fresh = true;
        self.failed = false;
    }

    fn append(&mut self, text: &str, focus: Option<Target>, send: impl FnOnce(&str) -> bool) {
        if self.fresh {
            self.last.clear();
            self.fresh = false;
        }
        self.last.push_str(text);
        self.failed |= self.destination.is_none() || self.destination != focus;
        if !self.failed { self.failed = !send(text); }
    }

    fn status(&self) -> &'static str {
        if self.fresh { "No speech" } else if self.failed { "Use Copy" } else { "Sent" }
    }
}

#[derive(Default)]
struct App {
    panel: isize,
    dot: isize,
    mini: bool,
    island: dot::Island,
    drag: Option<Drag>,
    task: Option<Live>,
    file: Option<PathBuf>,
    finishing: bool,
    transcript: Transcript,
}

impl App {
    fn label(&self, id: i32, text: &str) {
        unsafe { SetDlgItemTextW(self.panel, id, wide(text).as_ptr()); }
    }

    fn enable(&self, id: i32, enable: bool) {
        unsafe { EnableWindow(GetDlgItem(self.panel, id), enable as i32); }
    }

    fn status(&self, state:State, text:&str) {
        panel::status(self.panel,state,text);
    }

    fn draw_dot(&mut self) -> std::io::Result<()> {
        let state=panel::state();
        self.island.frame(self.dot,state.color(),state==State::Listening,state==State::Busy,self.drag.is_some())
    }

    fn refresh(&mut self) {
        let active = self.task.is_some();
        let file = self.file.is_some();
        let listening = panel::state()==State::Listening;
        self.label(RECORD, if listening { "Stop recording" } else { "Start recording" });
        self.label(FILE, if file { "Cancel" } else { "Transcribe file" });
        self.enable(FILE, (!active || file) && !self.finishing);
        self.enable(DOT, !file);
        self.enable(RECORD, !active || listening);
        self.enable(PAUSE, !active);
        self.enable(LANGUAGE, !active);
        if self.mini {
            if let Err(e) = self.draw_dot() {
                self.mini = false;
                self.label(STATUS, &e.to_string());
            }
        }
        unsafe {
            if !self.mini { self.island.hide(self.dot); }
            ShowWindow(if self.mini { self.panel } else { self.dot }, 0);
            ShowWindow(if self.mini { self.dot } else { self.panel }, 4);
        }
    }

    fn start(&mut self, file: Option<PathBuf>) {
        let selected = |id| unsafe {
            SendMessageW(GetDlgItem(self.panel, id), CB_GETCURSEL, 0, 0) as usize
        };
        let language = selected(LANGUAGE);
        let (Some(_), Some(&pause)) = (LANGUAGES.get(language), PAUSES.get(selected(PAUSE))) else {
            self.label(STATUS, "Choose a language and a pause.");
            return;
        };
        let destination = if file.is_none() { target() } else { None };
        match Live::start(self.panel, language, pause, file.clone()) {
            Err(e) => { self.label(STATUS, &e.to_string()); return; }
            Ok(task) => self.task = Some(task),
        }
        self.file = file;
        if self.file.is_some() {
            self.status(State::Busy, "Transcribing file...");
        } else {
            self.transcript.begin(destination);
            self.status(State::Ready, "Opening microphone…");
        }
        self.refresh();
    }

    fn toggle(&mut self) {
        if self.finishing || self.file.is_some() { return; }
        if let Some(task) = &self.task {
            self.finishing = true;
            task.stop.store(true, Ordering::Release);
            self.status(State::Busy, "Transcribing your speech");
            self.refresh();
        } else {
            self.start(None);
        }
    }

    fn file_command(&mut self) {
        if self.finishing { return; }
        if let Some(task) = &self.task {
            if self.file.is_none() { return; }
            self.finishing = true;
            task.stop.store(true, Ordering::Release);
            self.label(STATUS, "Cancelling...");
            self.refresh();
        } else {
            match crate::files::choose(self.panel, None) {
                Ok(Some(path)) => self.start(Some(path)),
                Ok(None) => (),
                Err(e) => self.label(STATUS, &e),
            }
        }
    }

    fn save_transcript(&self, input: &std::path::Path) -> Result<(), String> {
        let Some(path) = crate::files::choose(self.panel, Some(input))? else {
            return Err("Not saved. Use Copy for the transcript.".into());
        };
        // The native dialog prompts before overwriting an existing file.
        crate::files::save(&path, &self.transcript.last, true)
    }

    fn update(&mut self) {
        while let Some(event) = self.task.as_ref().and_then(|m| m.updates.try_recv().ok()) {
            match event {
                Update::Listening if !self.finishing => {
                    self.status(State::Listening, "Listening. Speak now");
                    self.refresh();
                }
                // Keep the status stable across language switches and progress events.
                Update::Language(_language) => (),
                Update::Remaining(_seconds) => (),
                Update::FileProgress(s) if !self.finishing =>
                    self.label(STATUS, &format!("Transcribed {}:{:02} of audio", s / 60, s % 60)),
                Update::FileText(text) if !self.finishing => {
                    self.transcript.last = text;
                    self.enable(COPY, true);
                }
                Update::Text(text) => {
                    self.transcript.append(&text, target(), insert);
                    self.enable(COPY, true);
                }
                Update::Done(result) => {
                    self.island.hover=false;
                    self.task = None;
                    let file = self.file.take();
                    let cancelled = file.is_some() && self.finishing;
                    let opening = panel::state() == State::Ready && !self.finishing;
                    self.finishing = false;
                    self.status(State::Ready, "Ready");
                    if cancelled {
                        self.label(STATUS, "Cancelled");
                    } else if let Err(e) = result {
                        if file.is_none() && (opening || e.starts_with("Mic (") || e.starts_with("No microphone") ||
                            e.starts_with("Check Windows sound") || e.starts_with("No samples")) {
                            self.status(State::MicError, "No microphone found. Connect one and try again");
                        } else {
                            self.mini = false;
                            self.label(STATUS, &e);
                        }
                    } else if let Some(input) = file {
                        self.label(STATUS, "Choose where to save the transcript");
                        match self.save_transcript(&input) {
                            Ok(()) => self.label(STATUS, "Transcript saved"),
                            Err(e) => self.label(STATUS, &e),
                        }
                    } else {
                        match self.transcript.status() {
                            "No speech" => self.status(State::Quiet, "No speech heard. Check your microphone level"),
                            "Use Copy" => self.label(STATUS,"Use Copy"),
                            _ => (),
                        }
                    }
                    self.refresh();
                }
                _ => (),
            }
        }
    }

    fn command(&mut self, id: i32) {
        match id {
            DOT if self.file.is_none() => {
                self.mini = !self.mini;
                self.refresh();
            }
            RECORD => self.toggle(),
            FILE => self.file_command(),
            113 | 114 => unsafe {
                let item=GetDlgItem(self.panel,if id==113 {LANGUAGE}else{PAUSE});
                SendMessageW(item,0x14f,1,0);
            },
            SOUND => unsafe {
                if ShellExecuteW(self.panel, 0, wide("ms-settings:sound").as_ptr(), 0, 0, 1) <= 32 {
                    self.label(STATUS, "Cannot open Windows sound settings");
                }
            },
            COPY if !self.transcript.last.is_empty() => {
                let copied = copy(self.panel, &self.transcript.last);
                if self.task.is_none() && panel::state()==State::Ready {
                    self.label(STATUS, if copied { "Copied" } else { "Clipboard busy. Try again." });
                }
            }
            _ => (),
        }
    }

    fn mouse(&mut self, msg: &Message) {
        unsafe {
            match msg.id {
                0x113 if msg.w==73 && self.mini => {
                    if self.draw_dot().is_err() { self.command(DOT); }
                }
                WM_MOUSEMOVE if self.drag.is_none() && !self.island.hover && self.mini => {
                    panel::track_leave(self.dot);
                    self.island.hover=true;
                    if self.draw_dot().is_err() { self.command(DOT); }
                }
                0x2a3 if self.mini => {
                    self.island.hover=false;
                    if self.draw_dot().is_err() { self.command(DOT); }
                }
                WM_RBUTTONUP => self.command(DOT),
                WM_LBUTTONDOWN => {
                    let mut rect = [0; 4];
                    GetWindowRect(self.dot, &mut rect);
                    self.drag = Some(Drag {
                        from: msg.point,
                        origin: Point { x: rect[0], y: rect[1] },
                        moved: false,
                    });
                    SetCapture(self.dot);
                }
                WM_MOUSEMOVE => if let Some(drag) = &mut self.drag {
                    let dx = msg.point.x - drag.from.x;
                    let dy = msg.point.y - drag.from.y;
                    drag.moved |= dx.abs() >= 5 || dy.abs() >= 5;
                    if drag.moved {
                        SetWindowPos(self.dot, 0, drag.origin.x + dx, drag.origin.y + dy, 0, 0, 0x15);
                    }
                },
                WM_LBUTTONUP => {
                    ReleaseCapture();
                    if self.island.hover { panel::track_leave(self.dot); }
                    if let Some(drag)=self.drag.take().filter(|d| !d.moved) {
                        if self.island.restore_hit(drag.from.x-drag.origin.x) { self.command(DOT); }
                        else { self.toggle(); }
                    }
                }
                WM_CAPTURECHANGED => self.drag = None,
                _ => (),
            }
        }
    }
}

pub fn run() -> ExitCode {
    unsafe {
        // Keep normal terminal semantics for CLI launches. GUI mode needs no console.
        FreeConsole();
        let module = GetModuleHandleW(0);
        let panel = CreateDialogParamW(module, 100, 0, dialog, 0);
        let dot = CreateDialogParamW(module, 110, 0, dialog, 0);
        if panel == 0 || dot == 0 {
            let error = std::io::Error::last_os_error();
            MessageBoxW(0, wide(&format!("Cannot open Nevisa. {error}")).as_ptr(),
                        wide("Nevisa").as_ptr(), 16);
            return ExitCode::FAILURE;
        }
        let pauses = PAUSES.map(|ms| format!("{} s", ms as f32 / 1000.));
        if !fill_choices(panel, LANGUAGE, &LANGUAGES, 0)
            || !panel::init_theme(panel)
            || !fill_choices(panel, PAUSE, &pauses, 1) {
            MessageBoxW(0, wide("Cannot load dictation settings.").as_ptr(), wide("Nevisa").as_ptr(), 16);
            return ExitCode::FAILURE;
        }
        let mut app = App { panel, dot, ..Default::default() };
        let tips=add_hints(panel,module,&[(DOT,DOT),(RECORD,RECORD),(LANGUAGE,LANGUAGE),
            (113,LANGUAGE),(PAUSE,PAUSE),(114,PAUSE),(FILE,FILE),(COPY,COPY),(SOUND,SOUND)]);
        panel::init(panel,tips);
        panel::status(panel,State::Ready,"Ready");
        let icon = LoadIconW(module, 1);
        SendMessageW(panel, 0x80, 1, icon);
        SendMessageW(panel, 0x80, 0, icon);
        place(panel, None);
        place(dot, Some(dot::SIDE));
        if RegisterHotKey(panel, 1, 0x4003, b'D' as u32) == 0 {
            app.label(107, "Ctrl+Alt+D busy. Use Record.");
        }
        app.refresh();
        let mut msg = Message::default();
        loop {
            match GetMessageW(&mut msg, 0, 0, 0) {
                -1 => return ExitCode::FAILURE,
                0 => break,
                _ => (),
            }
            match msg.id {
                COMMAND if matches!(msg.w,2|121) => break,
                COMMAND => app.command(msg.w as i32),
                HOTKEY => app.toggle(),
                UPDATE => app.update(),
                _ => {
                    if msg.window == dot { app.mouse(&msg); }
                    if !app.mini && panel::IsDialogMessageW(panel,&mut msg)!=0 { continue; }
                    TranslateMessage(&msg);
                    DispatchMessageW(&msg);
                }
            }
        }
        if let Some(task) = app.task {
            task.stop.store(true, Ordering::Release);
        }
    }
    ExitCode::SUCCESS
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lost_focus_stops_insertion_for_the_session_but_copy_keeps_all_words() {
        let mut text = Transcript::default();
        let target = Some((1, 2));
        text.begin(target);
        text.append("Hello", target, |_| true);
        text.append(" سلام", Some((1, 3)), |_| panic!("focus changed"));
        text.append("!", target, |_| panic!("must not resume"));
        assert_eq!(text.status(), "Use Copy");
        text.begin(None);
        assert_eq!(text.status(), "No speech");
        assert_eq!(text.last, "Hello سلام!");
        text.append("New", None, |_| panic!("no target"));
        assert_eq!(text.last, "New");
    }
}
