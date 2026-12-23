// SPDX-License-Identifier: GPL-3.0-or-later
// GLib invokes these callbacks serially on the main loop. Borrows of mapped
// buffers end before calling the display driver or returning to WebKit.
use std::{
    cell::RefCell,
    collections::HashMap,
    ffi::{c_char, c_void, CStr},
    slice,
};
extern "C" {
    fn g_error_free(e: *mut GError);
    fn g_strfreev(p: GStrv);
    fn g_ptr_array_unref(a: *mut GPtrArray);
    fn g_bytes_unref(b: *mut GBytes);
    fn FT_Set_Pixel_Sizes(face: FT_Face, w: u32, h: u32) -> i32;
    fn FT_Load_Char(face: FT_Face, ch: u32, mode: i32) -> i32;
    fn wpe_fdo_shm_exported_buffer_get_shm_buffer(
        b: *mut wpe_fdo_shm_exported_buffer,
    ) -> *mut c_void;
    fn wl_shm_buffer_get_width(b: *mut c_void) -> i32;
    fn wl_shm_buffer_get_height(b: *mut c_void) -> i32;
    fn wl_shm_buffer_get_stride(b: *mut c_void) -> i32;
    fn wl_shm_buffer_get_data(b: *mut c_void) -> *const u32;
    fn wl_shm_buffer_begin_access(b: *mut c_void);
    fn wl_shm_buffer_end_access(b: *mut c_void);
}

struct Release(gpointer, unsafe extern "C" fn(gpointer));
impl Drop for Release {
    fn drop(&mut self) {
        if !self.0.is_null() {
            unsafe { (self.1)(self.0) }
        }
    }
}
unsafe extern "C" fn unref_uri(p: gpointer) {
    g_uri_unref(p.cast())
}
unsafe extern "C" fn unref_bytes(p: gpointer) {
    g_bytes_unref(p.cast())
}
unsafe extern "C" fn unref_array(p: gpointer) {
    g_ptr_array_unref(p.cast())
}
unsafe extern "C" fn free_vec(p: gpointer) {
    g_strfreev(p.cast())
}

struct Letter {
    advance: i32,
    left: i32,
    top: i32,
    width: usize,
    mask: Vec<u8>,
}
#[derive(Default)]
struct Fonts {
    glyphs: HashMap<(usize, i32, u32), Letter>,
    bytes: usize,
}
impl Fonts {
    unsafe fn get(&mut self, f: FT_Face, size: i32, ch: u32) -> Option<&Letter> {
        let key = (f as usize, size, ch);
        if !self.glyphs.contains_key(&key) {
            if FT_Set_Pixel_Sizes(f, 0, size as u32) != 0 || FT_Load_Char(f, ch, 4) != 0 {
                return None;
            }
            let g = &*(*f).glyph;
            let bitmap = &g.bitmap;
            let width = bitmap.width as usize;
            let h = bitmap.rows as usize;
            if width > 256 || h > 256 || bitmap.pitch.unsigned_abs() < bitmap.width {
                return None;
            }
            let mut mask = Vec::with_capacity(width * h);
            if width > 0 && h > 0 {
                if bitmap.buffer.is_null() || bitmap.pixel_mode != 2 {
                    return None;
                }
                for r in 0..h {
                    mask.extend_from_slice(slice::from_raw_parts(
                        bitmap.buffer.offset(r as isize * bitmap.pitch as isize),
                        width,
                    ));
                }
            }
            let metrics = (*(*f).size).metrics;
            let center = ((metrics.ascender + metrics.descender) / 128) as i32;
            if self.bytes + mask.len() > 1024 * 1024 || self.glyphs.len() >= 1024 {
                self.glyphs.clear();
                self.bytes = 0;
            }
            self.bytes += mask.len();
            self.glyphs.insert(
                key,
                Letter {
                    advance: (g.advance.x >> 6) as i32,
                    left: g.bitmap_left,
                    top: center - g.bitmap_top,
                    width,
                    mask,
                },
            );
        }
        self.glyphs.get(&key)
    }
}
thread_local! {
 static FONTS:RefCell<Fonts>=RefCell::default();
 static PACE:RefCell<render::Pace>=RefCell::default();
}
unsafe fn glyph_advance(f: FT_Face, px: i32, ch: u32) -> i32 {
    FONTS.with_borrow_mut(|fonts| fonts.get(f, px, ch).map_or(0, |g| g.advance))
}
unsafe fn text_width(f: FT_Face, px: i32, s: *const c_char) -> i32 {
    FONTS.with_borrow_mut(|fonts| {
        CStr::from_ptr(s)
            .to_string_lossy()
            .chars()
            .map(|c| fonts.get(f, px, c as u32).map_or(0, |g| g.advance))
            .sum()
    })
}
unsafe fn text(
    f: FT_Face,
    px: i32,
    mut x: i32,
    cy: i32,
    s: *const c_char,
    fg: i32,
    bg: i32,
    maxx: i32,
) {
    FONTS.with_borrow_mut(|fonts| {
        for c in CStr::from_ptr(s).to_string_lossy().chars() {
            let Some(g) = fonts.get(f, px, c as u32) else {
                continue;
            };
            if x + g.advance > maxx {
                break;
            }
            for (dy, row) in g.mask.chunks(g.width.max(1)).enumerate() {
                for (dx, &a) in row.iter().enumerate() {
                    if a != 0 {
                        let a = a as i32;
                        put(
                            x + g.left + dx as i32,
                            cy + g.top + dy as i32,
                            (fg * a + bg * (255 - a)) / 255,
                        )
                    }
                }
            }
            x += g.advance;
        }
    });
}

unsafe fn paint_rows(start: i32, end: i32, frame: Option<render::Frame>) -> usize {
    if canvas.is_null() || pagebuf.is_null() || uibuf.is_null() {
        return 0;
    }
    let (w, h) = (LW as usize, LH as usize);
    let layout = render::Layout {
        w,
        h,
        top: page_top as usize,
        page_h: view_h as usize,
        ui_h: ui_h as usize,
        picker: (picker_open != 0).then_some(render::Rect {
            x: pick_x0 as usize,
            y: pick_y0 as usize,
            right: pick_x1 as usize,
            bottom: pick_y1 as usize,
        }),
        keyboard_top: if kb_visible != 0 && menu_open == 0 {
            h - KB_H as usize
        } else {
            h
        },
    };
    let d = render::compose(
        &layout,
        slice::from_raw_parts_mut(canvas, w * h),
        slice::from_raw_parts_mut(pagebuf, w * h),
        slice::from_raw_parts(uibuf, w * h),
        start.max(0) as usize..end.max(0) as usize,
        frame,
        asleep != 0,
    );
    for r in d.rects() {
        present(
            r.x as i32,
            r.y as i32,
            (r.right - r.x) as i32,
            (r.bottom - r.y) as i32,
        );
    }
    d.pixels
}
unsafe fn compose(start: i32, end: i32) {
    if asleep == 0 {
        paint_rows(start, end, None);
    }
}
unsafe fn next_frame_delay(buffer: *mut wpe_fdo_shm_exported_buffer) -> i32 {
    if native_home != 0 {
        return 300;
    }
    let b = wpe_fdo_shm_exported_buffer_get_shm_buffer(buffer);
    if b.is_null() {
        return 300;
    }
    let cols = wl_shm_buffer_get_width(b).min(LW);
    let rows = wl_shm_buffer_get_height(b).min(view_h);
    let stride = wl_shm_buffer_get_stride(b);
    if cols <= 0 || rows <= 0 || stride < 4 * cols || stride % 4 != 0 || stride > 1 << 20 {
        return 300;
    }
    let (stride, cols, rows) = (stride as usize / 4, cols as usize, rows as usize);
    wl_shm_buffer_begin_access(b);
    let data = wl_shm_buffer_get_data(b);
    let pixels = if !data.is_null() && data.is_aligned() {
        let data = slice::from_raw_parts(data, (rows - 1) * stride + cols);
        paint_rows(
            page_top,
            page_top + rows as i32,
            Some(render::Frame {
                data,
                stride,
                cols,
                rows,
            }),
        )
    } else {
        0
    };
    wl_shm_buffer_end_access(b);
    let touch = target != T_NONE as i32 || now_ms() < interactive_until;
    PACE.with_borrow_mut(|p| p.delay(pixels, cols * rows, touch, asleep != 0 || menu_open != 0))
        as i32
}
