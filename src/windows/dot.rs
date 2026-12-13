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

pub fn paint(window: isize, rgb: [u8; 3]) -> io::Result<()> {
    let size = Point { x: SIDE, y: SIDE };
    // Top-down 32-bit BI_RGB bitmap, one plane.
    let info = [40, SIDE as u32, (-SIDE) as u32, 1 | (32 << 16), 0, 0, 0, 0, 0, 0, 0];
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
            for x in 0..SIDE {
                bits.add((y * SIDE + x) as usize).write(pixel(x, y, rgb));
            }
        }
        let old = SelectObject(dc, image);
        let ok = UpdateLayeredWindow(window, 0, ptr::null(), &size, dc, &Point::default(),
                                     0, [0, 0, 255, 1].as_ptr(), 2);
        let result = if ok == 0 { Err(io::Error::last_os_error()) } else { Ok(()) };
        SelectObject(dc, old);
        DeleteObject(image);
        DeleteDC(dc);
        result
    }
}
