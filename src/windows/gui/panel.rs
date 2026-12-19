//! Drawing for the native dialog. Windows still handles input, dropdowns and accessibility.
use super::*;
use std::cell::Cell;
type Rect = [i32; 4];

#[derive(Default, Clone, Copy, PartialEq)]
pub enum State { #[default] Ready, Listening, Busy, Quiet, MicError }

impl State {
    pub fn color(self) -> [u8; 3] {
        match self {
            Self::Ready => [131,141,154],
            Self::Listening | Self::MicError => [215,55,69],
            Self::Busy => [52,137,231],
            Self::Quiet => [213,144,31],
        }
    }
    fn needs_sound(self) -> bool { matches!(self, Self::Quiet | Self::MicError) }
}

thread_local! {
    static DARK: Cell<bool> = const { Cell::new(false) };
    static SCALE: Cell<i32> = const { Cell::new(96) };
    static STATE: Cell<State> = const { Cell::new(State::Ready) };
    static HOT: Cell<i32> = const { Cell::new(0) };
    static TIP: Cell<isize> = const { Cell::new(0) };
}

fn px(n:i32)->i32 { (n*SCALE.get()+48)/96 }
fn rgb(hex:u32)->u32 { hex.swap_bytes() >> 8 }
fn tone(light:u32, dark:u32)->u32 { if DARK.get(){dark}else{light} }

#[repr(C)]
struct Tracking { size:u32, flags:u32, window:isize, time:u32 }
#[repr(C)]
struct Paint { dc:isize, erase:i32, rect:Rect, restore:i32, update:i32, reserved:[u8;32] }

#[link(name="advapi32")]
unsafe extern "system" {
    fn RegGetValueW(key:isize, sub:*const u16, value:*const u16, flags:u32, ty:usize, data:*mut u32, len:*mut u32)->i32;
}
#[link(name="comctl32")]
unsafe extern "system" {
    fn SetWindowSubclass(h:isize, callback:unsafe extern "system" fn(isize,u32,usize,isize,usize,usize)->isize, id:usize,data:usize)->i32;
    fn DefSubclassProc(h:isize,m:u32,w:usize,l:isize)->isize;
}
#[link(name="user32")]
unsafe extern "system" {
    fn GetDpiForWindow(h:isize)->u32;
    fn GetClientRect(h:isize,r:*mut Rect)->i32;
    fn GetWindowTextW(h:isize,s:*mut u16,n:i32)->i32;
    fn SetWindowTextW(h:isize,s:*const u16)->i32;
    fn GetFocus()->isize;
    fn IsWindowEnabled(h:isize)->i32;
    fn BeginPaint(h:isize,p:*mut Paint)->isize;
    fn EndPaint(h:isize,p:*const Paint)->i32;
    fn InvalidateRect(h:isize,r:usize,erase:i32)->i32;
    fn DrawTextW(dc:isize,s:*const u16,n:i32,r:*mut Rect,flags:u32)->i32;
    fn FillRect(dc:isize,r:*const Rect,b:isize)->i32;
    fn SetWindowRgn(h:isize,r:isize,redraw:i32)->i32;
    fn TrackMouseEvent(t:*mut Tracking)->i32;
    fn SetTimer(h:isize,id:usize,ms:u32,proc:usize)->usize;
    fn KillTimer(h:isize,id:usize)->i32;
    pub fn IsDialogMessageW(h:isize,m:*mut Message)->i32;
}
#[link(name="gdi32")]
unsafe extern "system" {
    fn CreateRoundRectRgn(x:i32,y:i32,r:i32,b:i32,w:i32,h:i32)->isize;
    fn CreateSolidBrush(color:u32)->isize;
    fn CreatePen(style:i32,width:i32,color:u32)->isize;
    fn SelectObject(dc:isize,obj:isize)->isize;
    fn DeleteObject(obj:isize)->i32;
    fn RoundRect(dc:isize,x:i32,y:i32,r:i32,b:i32,w:i32,h:i32)->i32;
    fn SetTextColor(dc:isize,color:u32)->u32;
    fn SetBkMode(dc:isize,mode:i32)->i32;
    fn CreateFontW(height:i32,width:i32,angle:i32,orientation:i32,weight:i32,
        italic:u32,underline:u32,strike:u32,charset:u32,out:u32,clip:u32,quality:u32,
        pitch:u32,name:*const u16)->isize;
}

fn theme() {
    let mut light=1;
    unsafe {
        RegGetValueW(-2147483647,wide(r"Software\Microsoft\Windows\CurrentVersion\Themes\Personalize").as_ptr(),
            wide("AppsUseLightTheme").as_ptr(),16,0,&mut light,&mut 4);
    }
    DARK.set(match std::env::var("NEVISA_THEME").as_deref() {
        Ok("dark") => true,
        Ok("light") => false,
        _ => light==0,
    });
}

pub fn state()->State { STATE.get() }

pub fn status(panel:isize, state:State, text:&str) {
    STATE.set(state);
    unsafe {
        SetDlgItemTextW(panel,STATUS,wide(text).as_ptr());
        ShowWindow(GetDlgItem(panel,115), if state.needs_sound(){4}else{0});
        InvalidateRect(GetDlgItem(panel,STATUS),0,0);
        InvalidateRect(GetDlgItem(panel,RECORD),0,0);
    }
}

struct Canvas(isize);
impl Canvas {
    fn fill(&self,r:Rect,color:u32) {
        unsafe {
            let b=CreateSolidBrush(rgb(color));
            FillRect(self.0,&r,b);
            DeleteObject(b);
        }
    }
    fn rounded(&self,[x,y,r,b]:Rect,radius:i32,fill:u32,line:u32) {
        unsafe {
            let brush=CreateSolidBrush(rgb(fill));
            let pen=CreatePen(0,1,rgb(line));
            let prev=SelectObject(self.0,brush);
            let old=SelectObject(self.0,pen);
            RoundRect(self.0,x,y,r,b,px(radius*2),px(radius*2));
            SelectObject(self.0,prev);
            SelectObject(self.0,old);
            DeleteObject(pen);
            DeleteObject(brush);
        }
    }
    fn text(&self,mut r:Rect,s:&str,size:i32,color:u32,flags:u32)->i32 {
        let face=if size<0 {"Segoe MDL2 Assets"} else {"Segoe UI"};
        unsafe {
            let font=CreateFontW(-px(size.abs()),0,0,0,if size>=16{600}else{400},
                0,0,0,1,0,0,5,0,wide(face).as_ptr());
            let old=SelectObject(self.0,font);
            SetBkMode(self.0,1);
            SetTextColor(self.0,rgb(color));
            DrawTextW(self.0,wide(s).as_ptr(),-1,&mut r,flags|0x800);
            SelectObject(self.0,old);
            DeleteObject(font);
        }
        r[2]-r[0]
    }
}

fn draw(h:isize,id:i32,c:Canvas) {
    let mut r=[0;4];
    let mut buf=[0;512];
    let n=unsafe {
        GetClientRect(h,&mut r);
        GetWindowTextW(h,buf.as_mut_ptr(),512)
    };
    let label=String::from_utf16_lossy(&buf[..n as usize]);
    let [_,_,w,b]=r;
    let bg=tone(0xf3f3f3,0x202020);
    let card=tone(0xfbfbfb,0x2b2b2b);
    let edge=tone(0xe5e5e5,0x1d1d1d);
    let fg=tone(0x1b1b1b,0xffffff);
    let muted=tone(0x606060,0xcecece);
    let accent=tone(0x005fb8,0x60cdff);
    let hover=HOT.get()==id;
    let focus=unsafe { GetFocus()==h };
    let enabled=unsafe { IsWindowEnabled(h)!=0 };
    let state=STATE.get();
    let bar=match state {
        State::Ready=>tone(0xeaeaea,0x272727),
        State::Listening|State::MicError=>tone(0xfde7e9,0x442726),
        State::Busy=>tone(0xe5f1fb,0x203749),
        State::Quiet=>tone(0xfff4ce,0x433519),
    };
    let base=match id {113|114|LANGUAGE|PAUSE=>card,STATUS|115=>bar,_=>bg};
    c.fill(r,base);
    const CENTER:u32=0x25;
    const LEFT:u32=0x24;
    match id {
        0=>{
            c.rounded(r,12,bg,edge);
            c.fill([0,px(60),w,px(61)],edge);
            c.rounded([px(16),px(180),px(344),px(288)],9,card,edge);
        }
        120=>{
            c.rounded([0,px(6),px(30),px(36)],6,card,edge);
            c.text([0,0,px(30),b],"\u{e720}",-17,accent,CENTER);
            c.text([px(39),0,w,px(23)],"Nevisa",18,fg,LEFT);
            c.text([px(39),px(22),w,b],"Offline dictation",12,muted,LEFT);
        }
        107 if label=="Ctrl Alt D"=>{
            for (x,len,key) in [(36,36,"Ctrl"),(76,29,"Alt"),(109,21,"D")] {
                let chip=[px(x),px(3),px(x+len),b-px(3)];
                c.rounded(chip,4,card,tone(0xd1d1d1,0x454545));
                c.text(chip,key,12,fg,CENTER);
            }
            c.text([px(141),0,w,b],"start / stop from anywhere",12,muted,LEFT);
        }
        107=>{c.text(r,&label,12,muted,CENTER);}
        113|114=>{
            let x=c.text(r,&label,14,fg,0x420)+px(7);
            c.text(r,&label,14,fg,LEFT);
            let ink=if hover {accent} else {muted};
            let circle=[x,b/2-px(7),x+px(14),b/2+px(7)];
            c.rounded(circle,7,card,ink);
            c.text(circle,"?",10,ink,CENTER);
        }
        STATUS=>{
            c.fill([0,0,w,1],edge);
            let (icon,color)=match state {
                State::Ready=>("\u{e930}",muted),
                State::Busy=>("\u{e9f5}",accent),
                State::Listening=>("\u{e720}",tone(0xc42b1c,0xff99a4)),
                State::Quiet=>("\u{e7ba}",tone(0x9d5d00,0xfce100)),
                State::MicError=>("\u{ea39}",tone(0xc42b1c,0xff99a4)),
            };
            c.text([px(13),0,px(35),b],icon,-15,color,CENTER);
            let right=w-px(if state.needs_sound(){132}else{14});
            let mut area=[px(40),0,right,b];
            let mut measured=area;
            unsafe {
                let font=CreateFontW(-px(13),0,0,0,400,0,0,0,1,0,0,5,0,wide("Segoe UI").as_ptr());
                let old=SelectObject(c.0,font);
                let height=DrawTextW(c.0,wide(&label).as_ptr(),-1,&mut measured,0xc10);
                SelectObject(c.0,old);
                DeleteObject(font);
                area[1]=((b-height)/2).max(0);
            }
            c.text(area,&label,13,if state==State::Ready{muted}else{fg},0x8010);
        }
        121=>{c.text(r,"\u{e711}",-11,if hover{accent}else{muted},CENTER);}
        _=>{
            let active=id==RECORD && state==State::Listening;
            let combo=matches!(id,LANGUAGE|PAUSE);
            let pressed=!combo && unsafe { SendMessageW(h,0xf2,0,0)&4!=0 };
            let primary=id==RECORD && enabled;
            let fill=if active {if hover{0xab2317}else{0xc42b1c}}
                else if primary {if pressed{tone(0x337fc6,0x4ca4cc)}else if hover{tone(0x196fbf,0x56b8e5)}else{accent}}
                else if (hover||pressed)&&enabled {tone(0xf6f6f6,0x404040)}
                else {tone(0xffffff,0x373737)};
            let border=if focus{fg}else if primary{fill}else{tone(0xd6d6d6,0x484848)};
            let color=if active{0xffffff}else if primary{tone(0xffffff,0x000000)}else if !enabled{tone(0x909090,0x909090)}else{fg};
            c.rounded(r,4,fill,border);
            if combo {
                c.text([px(14),0,w-px(25),b],&label,14,color,LEFT);
                c.text([w-px(27),0,w,b],"\u{e70d}",-11,color,CENTER);
                return;
            }
            let icon=match id {
                DOT=>"\u{ea3a}", RECORD if active=>"\u{e71a}", RECORD=>"\u{e720}",
                FILE=>"\u{e8e5}", COPY=>"\u{e8c8}", _=>"\u{e9e9}",
            };
            let size=if id==RECORD {16}else if id==115{13}else{14};
            let gap=if id==115 {0}else{px(23)};
            let x=(w-c.text(r,&label,size,color,0x420)-gap)/2;
            if id==DOT {
                let cx=x+px(8);
                let cy=b/2;
                for radius in [6,2] {
                    let a=px(radius);
                    c.rounded([cx-a,cy-a,cx+a,cy+a],radius,if radius==2{color}else{fill},color);
                }
            } else if gap>0 { c.text([x,0,x+px(16),b],icon,-14,color,CENTER); }
            c.text([gap,0,w,b],&label,size,color,CENTER);
        }
    }
}

unsafe extern "system" fn control(h:isize,msg:u32,w:usize,l:isize,key:usize,parent:usize)->isize {
    let id=key as i32;
    unsafe {
        match msg {
            0x14=>return 1,
            0xf|0x318=>{
                let mut paint:Paint=std::mem::zeroed();
                let dc=if msg==0xf { BeginPaint(h,&mut paint) } else { w as isize };
                draw(h,id,Canvas(dc));
                if msg==0xf { EndPaint(h,&paint); }
                return 0;
            }
            0x1a|0x31a if id==0=>{
                theme();
                InvalidateRect(h,0,1);
                for child in 101..=121 {
                    let child=GetDlgItem(h,child);
                    if child!=0 { InvalidateRect(child,0,0); }
                }
            }
            0x200 if id!=0 && HOT.get()!=id=>{
                HOT.set(id);
                TrackMouseEvent(&mut Tracking{size:size_of::<Tracking>() as u32,flags:2,window:h,time:0});
                InvalidateRect(h,0,0);
            }
            0x2a3=>{
                if HOT.get()==id { HOT.set(0); }
                InvalidateRect(h,0,0);
            }
            7 if id!=0=>{
                SetTimer(h,901,400,0);
                InvalidateRect(h,0,0);
            }
            0x113 if w==901=>{
                KillTimer(h,901);
                if GetFocus()==h { focus_hint(TIP.get(),parent as isize,h,id,true); }
                return 0;
            }
            8|0x100|0x201 if id!=0=>{
                KillTimer(h,901);
                focus_hint(TIP.get(),parent as isize,h,id,false);
                InvalidateRect(h,0,0);
                if id==120 && msg==0x201 {
                    ReleaseCapture();
                    SendMessageW(parent as isize,0xa1,2,0);
                    return 0;
                }
            }
            _=>()
        }
        let result=DefSubclassProc(h,msg,w,l);
        if id!=0 && matches!(msg,0xc|0xa|0x14e|0x202|0x8|0x201|0x100|0x101|0xf3) {
            InvalidateRect(h,0,0);
        }
        result
    }
}

pub fn init(panel:isize,tips:isize) {
    theme();
    TIP.set(tips);
    unsafe {
        SCALE.set(GetDpiForWindow(panel).max(96) as i32);
        SetWindowTextW(panel,wide("Nevisa").as_ptr());
        SetWindowPos(panel,-1,0,0,px(360),px(462),0x12);
        SetWindowRgn(panel,CreateRoundRectRgn(0,0,px(360)+1,px(462)+1,px(24),px(24)),1);
        SetWindowSubclass(panel,control,0,0);
        for (id,x,y,w,h) in [
            (120,16,9,175,42),(DOT,205,15,106,30),(121,317,15,31,30),
            (RECORD,16,77,328,56),(107,16,144,328,26),
            (113,28,193,96,36),(LANGUAGE,134,193,197,143),
            (114,28,239,96,36),(PAUSE,134,239,197,160),
            (FILE,16,302,160,37),(COPY,184,302,160,37),
            (SOUND,16,352,328,37),(STATUS,1,405,358,56),(115,232,417,115,31),
        ] {
            let item=GetDlgItem(panel,id);
            SetWindowPos(item,0,px(x),px(y),px(w),px(h),0x10);
            if matches!(id,LANGUAGE|PAUSE) {
                SendMessageW(item,0x153,usize::MAX,px(30) as isize);
                SendMessageW(item,0x153,0,px(26) as isize);
            }
            SetWindowSubclass(item,control,id as usize,panel as usize);
        }
    }
}
