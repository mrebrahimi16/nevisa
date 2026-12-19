use std::{io, ptr};

pub const SIDE: i32 = 44;

#[repr(C)]
#[derive(Default, Clone, Copy)]
pub struct Point { pub x: i32, pub y: i32 }

#[link(name = "gdi32")]
unsafe extern "system" {
    fn CreateCompatibleDC(dc: isize) -> isize;
    fn DeleteDC(dc: isize) -> i32;
    fn CreateDIBSection(dc: isize, info: *const u32, mode: u32,
                        bits: *mut *mut u32, section: isize, offset: u32) -> isize;
    fn SelectObject(dc: isize, obj: isize) -> isize;
    fn DeleteObject(obj: isize) -> i32;
}

#[link(name = "user32")]
unsafe extern "system" {
    fn UpdateLayeredWindow(hwnd: isize, screen: isize, at: *const Point, size: *const Point,
        source: isize, origin: *const Point, key: u32, blend: *const u8, flags: u32) -> i32;
}

// Premultiplied BGRA gives a smooth edge on dark and light desktops.
fn pixel(x: i32, y: i32, rgb: [u8; 3]) -> u32 {
    let dx = x as f32 - 21.5;
    let dy = y as f32 - 21.5;
    let r = dx.hypot(dy);
    let alpha = (19.5 - r).clamp(0., 1.);
    let rim = (r - 17.).clamp(0., 1.);
    let center = (3.7 - r).clamp(0., 1.);
    let [red, green, blue] = rgb.map(|channel| {
        let base = channel as f32 * (1.0 - dy / 175.);
        let edge = base + (204. - base) * rim;
        ((edge + (255. - edge) * center) * alpha).round() as u8
    });
    u32::from_le_bytes([blue, green, red, (alpha * 255.).round() as u8])
}

use crate::win::GetWindowRect;
use std::sync::atomic::Ordering;

const EXTRA:i32=96;
#[repr(C)]
struct Monitor { size:u32, bounds:[i32;4], work:[i32;4], flags:u32 }
#[link(name="user32")]
unsafe extern "system" {
    fn MonitorFromWindow(h:isize,flags:u32)->isize;
    fn GetMonitorInfoW(m:isize,info:*mut Monitor)->i32;
    fn SetTimer(h:isize,id:usize,ms:u32,proc:usize)->usize;
    fn KillTimer(h:isize,id:usize)->i32;
}

#[derive(Default)]
pub struct Island {
    pub hover:bool,
    extra:i32,
    left:bool,
    levels:[u8;9],
    tick:usize,
}

impl Island {
    pub fn hide(&mut self,h:isize) {
        unsafe { KillTimer(h,73); }
        self.hover=false;
    }

    pub fn restore_hit(&self,x:i32)->bool {
        self.extra==EXTRA && if self.left {x<39} else {x>SIDE+EXTRA-39}
    }

    pub fn frame(&mut self,h:isize,rgb:[u8;3],listening:bool,busy:bool,drag:bool)->io::Result<()> {
        let mut r=[0;4];
        unsafe { GetWindowRect(h,&mut r); }
        let expand=self.hover||listening||busy;
        if self.extra==0 && expand {
            let mut m=Monitor{size:size_of::<Monitor>() as u32,bounds:[0;4],work:[0;4],flags:0};
            unsafe {GetMonitorInfoW(MonitorFromWindow(h,2),&mut m);}
            self.left=r[0]-m.work[0] >= m.work[2]-r[2];
        }
        let old=self.extra;
        if !drag {
            self.extra=(old+if expand {12}else{-12}).clamp(0,EXTRA);
        }
        let target=if expand {EXTRA}else{0};
        let delay=if self.extra!=target {16}
            else if listening||busy {100} else {0};
        unsafe {
            if delay==0 {KillTimer(h,73);} else {SetTimer(h,73,delay,0);}
        }
        if listening {
            self.levels.rotate_left(1);
            self.levels[8]=crate::audio::LEVEL.load(Ordering::Relaxed);
        } else {self.levels=[0;9];}
        self.tick=self.tick.wrapping_add(1);
        let at=Point{x:r[0]+if self.left{old-self.extra}else{0},y:r[1]};
        self.paint(h,at,rgb,listening,busy)
    }

    fn sample(&self,x:i32,y:i32,rgb:[u8;3],listening:bool,busy:bool)->u32 {
        if self.extra==0 {return pixel(x,y,rgb);}
        let x=(if self.left {SIDE+self.extra-1-x}else{x}) as f32-21.5;
        let y=y as f32-21.5;
        let end=self.extra as f32;
        let distance=(x-x.clamp(0.,end)).hypot(y);
        let alpha=(19.5-distance).clamp(0.,1.);
        if alpha==0. {return 0;}
        let mut color=[26,35,41];
        let mut ink=0.0f32;
        if x<16. {
            let d=x.hypot(y);
            if d<14. {color=rgb;}
            if busy {
                let phase=(y.atan2(x)+self.tick as f32*0.55).rem_euclid(std::f32::consts::TAU);
                ink=(1.6-(d-8.).abs()).clamp(0.,1.)*phase/6.29;
            } else if listening {
                ink=(5.-x.abs().max(y.abs())).clamp(0.,1.);
            } else {
                // Capsule, cradle and stem of the microphone.
                let mic=x.hypot((y+2.).abs().max(3.)-3.);
                let cradle=x.hypot(y.max(0.));
                ink=(3.5-mic).max(if y>=-1. {1.3-(cradle-5.8).abs()}else{0.})
                    .max(if y>5. && y<9. {1.3-x.abs()}else{0.});
            }
        } else if end>=60. && x>end-15. {
            let dx=(x-end).abs();
            let dy=y.abs();
            ink=1.35-(dx.max(dy)-6.).abs();
            if dx<6. && (y+2.5).abs()<1. {ink=1.;}
        } else if end>=EXTRA as f32 && (24. ..72.).contains(&x) {
            let i=((x-24.)/5.4) as usize;
            let peak=if busy {if i==self.tick%9 {6.}else{1.}}
                else if listening {self.levels[i] as f32}
                else {[1.,3.,6.,4.,8.,5.,3.,5.,1.][i]};
            ink=2.-(x-26.7-i as f32*5.4).hypot((y.abs()-peak).max(0.));
        }
        let [r,g,b]=color.map(|c| ((c as f32+(255.-c as f32)*ink.clamp(0.,1.))*alpha) as u8);
        u32::from_le_bytes([b,g,r,(alpha*255.) as u8])
    }

    fn paint(&self,window:isize,at:Point,rgb:[u8;3],listening:bool,busy:bool) -> io::Result<()> {
        let size = Point { x: SIDE+self.extra, y: SIDE };
        // Top-down 32-bit BI_RGB bitmap, one plane.
        let info = [40, size.x as u32, (-SIDE) as u32, 1 | (32 << 16), 0, 0, 0, 0, 0, 0, 0];
        unsafe {
            let dc = CreateCompatibleDC(0);
            if dc == 0 { return Err(io::Error::last_os_error()); }
            let mut bits = ptr::null_mut();
            let image = CreateDIBSection(dc, info.as_ptr(), 0, &mut bits, 0, 0);
            if image == 0 {
                let error = io::Error::last_os_error();
                DeleteDC(dc);
                return Err(error);
            }
            for y in 0..SIDE {
                for x in 0..size.x {
                    bits.add((y * size.x + x) as usize).write(self.sample(x,y,rgb,listening,busy));
                }
            }
            let old = SelectObject(dc, image);
            let ok = UpdateLayeredWindow(window, 0, &at, &size, dc, &Point::default(),
                                         0, [0, 0, 255, 1].as_ptr(), 2);
            let result = if ok == 0 { Err(io::Error::last_os_error()) } else { Ok(()) };
            SelectObject(dc, old);
            DeleteObject(image);
            DeleteDC(dc);
            result
        }
    }
}

#[test]
fn island_keeps_the_toggle_under_the_pointer() {
    let mut island=Island{extra:EXTRA,..Default::default()};
    for left in [false,true] {
        island.left=left;
        let x=if left {EXTRA+22}else{22};
        assert!(!island.restore_hit(x));
        assert!(island.restore_hit(SIDE+EXTRA-x));
        for y in 0..SIDE {
            for x in 0..SIDE+EXTRA {
                let [b,g,r,a]=island.sample(x,y,[212,60,65],true,false).to_le_bytes();
                assert!(b.max(g).max(r)<=a);
            }
        }
    }
}
