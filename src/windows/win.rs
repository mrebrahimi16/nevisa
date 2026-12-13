use crate::dot::Point;
use std::ptr;

#[repr(C)]
#[derive(Default)]
pub struct Message {
    pub window: isize, pub id: u32, pub w: usize, pub l: isize,
    time: u32, pub point: Point, private: u32,
}

#[repr(C)]
#[derive(Default)]
struct ThreadInfo {
    size: u32, flags: u32, active: isize, focus: isize, other: [isize; 4], caret: [i32; 4],
}

// x64 INPUT union is 32 bytes (the size of MOUSEINPUT).
#[repr(C)]
struct Input {
    kind: u32, padding: u32, vk: u16, scan: u16, flags: u32, rest: [usize; 3],
}

pub type DialogProc = unsafe extern "system" fn(isize, u32, usize, isize) -> isize;

#[repr(C)]
#[derive(Default)]
struct ToolInfo {
    size: u32, flags: u32, parent: isize, child: isize, rect: [i32; 4],
    instance: isize, resource: usize, data: isize, reserved: usize,
}

#[link(name = "user32")]
unsafe extern "system" {
    fn CreateWindowExW(ex: u32, class: *const u16, title: usize, style: u32,
        x: i32, y: i32, width: i32, height: i32, parent: isize, menu: isize,
        module: isize, param: usize) -> isize;
    pub fn CreateDialogParamW(module: isize, id: usize, owner: isize, proc: DialogProc, data: isize) -> isize;
    pub fn GetMessageW(msg: *mut Message, hwnd: isize, lo: u32, hi: u32) -> i32;
    pub fn TranslateMessage(msg: *const Message) -> i32;
    pub fn DispatchMessageW(msg: *const Message) -> isize;
    pub fn PostMessageW(hwnd: isize, id: u32, w: usize, l: isize) -> i32;
    pub fn SendMessageW(hwnd: isize, id: u32, w: usize, l: isize) -> isize;
    pub fn ShowWindow(hwnd: isize, mode: i32) -> i32;
    pub fn SetWindowPos(hwnd: isize, after: isize, x: i32, y: i32, w: i32, h: i32, flags: u32) -> i32;
    pub fn GetWindowRect(hwnd: isize, rect: *mut [i32; 4]) -> i32;
    pub fn SystemParametersInfoW(action: u32, param: u32, rect: *mut [i32; 4], flags: u32) -> i32;
    pub fn GetDlgItem(hwnd: isize, id: i32) -> isize;
    pub fn SetDlgItemTextW(hwnd: isize, id: i32, text: *const u16) -> i32;
    pub fn EnableWindow(hwnd: isize, enable: i32) -> i32;
    pub fn RegisterHotKey(hwnd: isize, id: i32, modifiers: u32, key: u32) -> i32;
    pub fn LoadIconW(module: isize, id: usize) -> isize;
    pub fn MessageBoxW(hwnd: isize, msg: *const u16, title: *const u16, flags: u32) -> i32;
    pub fn SetCapture(hwnd: isize) -> isize;
    pub fn ReleaseCapture() -> i32;
    fn GetForegroundWindow() -> isize;
    fn GetWindowThreadProcessId(hwnd: isize, pid: *mut u32) -> u32;
    fn GetGUIThreadInfo(id: u32, info: *mut ThreadInfo) -> i32;
    fn SendInput(n: u32, inputs: *const Input, size: i32) -> u32;
    fn OpenClipboard(hwnd: isize) -> i32;
    fn EmptyClipboard() -> i32;
    fn SetClipboardData(format: u32, data: isize) -> isize;
    fn CloseClipboard() -> i32;
}

#[link(name = "kernel32")]
unsafe extern "system" {
    pub fn GetModuleHandleW(name: usize) -> isize;
    pub fn FreeConsole() -> i32;
    fn GlobalAlloc(flags: u32, bytes: usize) -> isize;
    fn GlobalFree(mem: isize) -> isize;
    fn GlobalLock(mem: isize) -> *mut u16;
    fn GlobalUnlock(mem: isize) -> i32;
}

#[link(name = "shell32")]
unsafe extern "system" {
    pub fn ShellExecuteW(hwnd: isize, action: usize, file: *const u16, args: usize,
                         dir: usize, mode: i32) -> isize;
}

pub fn wide(text: &str) -> Vec<u16> {
    text.encode_utf16().chain([0]).collect()
}

pub fn add_hints(panel: isize, module: isize, tools: &[(i32, i32)]) -> isize {
    unsafe {
        // TTS_ALWAYSTIP also works while a text editor has focus.
        let tips = CreateWindowExW(8, wide("tooltips_class32").as_ptr(), 0, 0x80000003,
                                    0, 0, 0, 0, panel, 0, module, 0);
        if tips == 0 { return 0; }
        SendMessageW(tips, 0x403, 3, 400);
        SendMessageW(tips, 0x403, 1, 400);
        SendMessageW(tips, 0x418, 0, 240); // TTM_SETMAXTIPWIDTH
        for &(id, resource) in tools {
            let mut tool = ToolInfo {
                size: size_of::<ToolInfo>() as u32,
                flags: 0x11, // TTF_IDISHWND | TTF_SUBCLASS
                parent: panel, child: GetDlgItem(panel, id),
                instance: module, resource: resource as usize,
                ..Default::default()
            };
            if SendMessageW(tips, 0x432, 0, &tool as *const _ as isize) == 0 {
                return 0;
            }
            tool.flags = 0xa0; // TTF_TRACK | TTF_ABSOLUTE
            tool.child = id as isize;
            SendMessageW(tips, 0x432, 0, &tool as *const _ as isize);
        }
        tips
    }
}

pub fn focus_hint(tips:isize, panel:isize, child:isize, id:i32, show:bool) {
    let info=ToolInfo { size:size_of::<ToolInfo>() as u32, parent:panel, child:id as isize, ..Default::default() };
    unsafe {
        if show {
            let mut r=[0;4];
            GetWindowRect(child,&mut r);
            let pos=(r[0] & 65535) | ((r[3]+3)<<16);
            SendMessageW(tips,0x412,0,pos as isize);
        }
        SendMessageW(tips,0x411,show as usize,&info as *const _ as isize);
    }
}

pub type Target = (isize, isize);

pub fn target() -> Option<Target> {
    unsafe {
        let hwnd = GetForegroundWindow();
        let mut info = ThreadInfo { size: size_of::<ThreadInfo>() as u32, ..Default::default() };
        let mut pid = 0;
        let thread = GetWindowThreadProcessId(hwnd, &mut pid);
        if thread == 0 || pid == std::process::id() ||
            GetGUIThreadInfo(thread, &mut info) == 0 || info.focus == 0 {
            return None;
        }
        Some((hwnd, info.focus))
    }
}

pub fn insert(text: &str) -> bool {
    let events: Vec<_> = text.encode_utf16().flat_map(|scan| {
        [4, 6].map(|flags| Input { kind: 1, padding: 0, vk: 0, scan, flags, rest: [0; 3] })
    }).collect();
    let n = events.len() as u32;
    unsafe { SendInput(n, events.as_ptr(), size_of::<Input>() as i32) == n }
}

pub fn copy(hwnd: isize, text: &str) -> bool {
    let units = wide(text);
    unsafe {
        let mem = GlobalAlloc(2, units.len() * 2);
        if mem == 0 { return false; }
        let dest = GlobalLock(mem);
        if !dest.is_null() {
            ptr::copy_nonoverlapping(units.as_ptr(), dest, units.len());
            GlobalUnlock(mem);
            if OpenClipboard(hwnd) != 0 {
                let ok = EmptyClipboard() != 0 && SetClipboardData(13, mem) != 0;
                CloseClipboard();
                if ok { return true; } // The clipboard owns mem after success.
            }
        }
        GlobalFree(mem);
        false
    }
}
