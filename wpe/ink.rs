// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Sugata Roy. ARMv7 Linux port, adapted with C2Rust.
#![allow(
    dead_code,
    non_camel_case_types,
    non_snake_case,
    non_upper_case_globals,
    unused_assignments,
    unused_mut
)]
#![allow(
    static_mut_refs,
    unused_variables,
    unused_parens,
    non_upper_case_globals,
    unused_unsafe,
    unnecessary_transmutes
)]
pub enum _IO_wide_data {}
pub enum _IO_codecvt {}
pub enum _IO_marker {}

extern "C" {
    fn memset(__s: *mut ::core::ffi::c_void, __c: i32, __n: size_t) -> *mut ::core::ffi::c_void;
    fn strcasecmp(__s1: *const std::ffi::c_char, __s2: *const std::ffi::c_char) -> i32;
    fn __errno_location() -> *mut i32;
    static mut stderr: *mut FILE;
    fn fprintf(__stream: *mut FILE, __format: *const std::ffi::c_char, ...) -> i32;
    fn strtol(
        __nptr: *const std::ffi::c_char,
        __endptr: *mut *mut std::ffi::c_char,
        __base: i32,
    ) -> ::core::ffi::c_long;
    fn getenv(__name: *const std::ffi::c_char) -> *mut std::ffi::c_char;
    fn ioctl(__fd: i32, __request: ::core::ffi::c_ulong, ...) -> i32;
    fn fbink_version() -> *const std::ffi::c_char;
    fn fbink_close(fbfd: i32) -> i32;
    fn fbink_init(fbfd: i32, fbink_cfg: *const FBInkConfig) -> i32;
    fn fbink_get_state(fbink_cfg: *const FBInkConfig, fbink_state: *mut FBInkState);
    fn fbink_refresh(
        fbfd: i32,
        region_top: uint32_t,
        region_left: uint32_t,
        region_width: uint32_t,
        region_height: uint32_t,
        fbink_cfg: *const FBInkConfig,
    ) -> i32;
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ke_rect {
    pub x: i32,
    pub y: i32,
    pub w: i32,
    pub h: i32,
}
pub type ke_kind = u32;
pub const KE_FULL: ke_kind = 3;
pub const KE_CLEAN: ke_kind = 2;
pub const KE_QUALITY: ke_kind = 1;
pub const KE_FAST: ke_kind = 0;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ke_refresh {
    pub rect: ke_rect,
    pub kind: ke_kind,
}
pub type ke_emit_fn =
    Option<unsafe extern "C" fn(*mut ::core::ffi::c_void, *const ke_refresh) -> ()>;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ke_config {
    pub burst_gap_ms: i32,
    pub frame_ms: i32,
    pub settle_ms: i32,
    pub full_every: i32,
    pub page_percent: i32,
    pub flash_percent: i32,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ke_policy {
    pub config: ke_config,
    pub panel_w: i32,
    pub panel_h: i32,
    pub emit: ke_emit_fn,
    pub ctx: *mut ::core::ffi::c_void,
    pub pending: ke_rect,
    pub ghosted: ke_rect,
    pub last: ke_rect,
    pub interacting: i32,
    pub in_burst: i32,
    pub last_damage_ms: i64,
    pub last_emit_ms: i64,
    pub flash_pending: i32,
    pub last_large_ms: i64,
    pub last_flash_ms: i64,
    pub since_full: i32,
}
pub type size_t = usize;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ke_state {
    pub open: i32,
    pub fd: i32,
    pub debug: i32,
    pub color_panel: i32,
    pub cfg: [FBInkConfig; 4],
    pub policy: ke_policy,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct FBInkConfig {
    pub row: ::core::ffi::c_short,
    pub col: ::core::ffi::c_short,
    pub fontmult: uint8_t,
    pub fontname: FONT_INDEX_T,
    pub is_inverted: bool,
    pub is_flashing: bool,
    pub is_cleared: bool,
    pub is_centered: bool,
    pub hoffset: ::core::ffi::c_short,
    pub voffset: ::core::ffi::c_short,
    pub is_halfway: bool,
    pub is_padded: bool,
    pub is_rpadded: bool,
    pub fg_color: FG_COLOR_INDEX_T,
    pub bg_color: BG_COLOR_INDEX_T,
    pub is_overlay: bool,
    pub is_bgless: bool,
    pub is_fgless: bool,
    pub no_viewport: bool,
    pub is_verbose: bool,
    pub is_quiet: bool,
    pub ignore_alpha: bool,
    pub halign: ALIGN_INDEX_T,
    pub valign: ALIGN_INDEX_T,
    pub scaled_width: ::core::ffi::c_short,
    pub scaled_height: ::core::ffi::c_short,
    pub wfm_mode: WFM_MODE_INDEX_T,
    pub dithering_mode: HW_DITHER_INDEX_T,
    pub sw_dithering: bool,
    pub cfa_mode: CFA_MODE_INDEX_T,
    pub is_nightmode: bool,
    pub no_refresh: bool,
    pub no_merge: bool,
    pub is_animated: bool,
    pub saturation_boost: uint8_t,
    pub to_syslog: bool,
}
pub type uint8_t = __uint8_t;
pub type __uint8_t = u8;
pub type CFA_MODE_INDEX_T = uint8_t;
pub type HW_DITHER_INDEX_T = uint8_t;
pub type WFM_MODE_INDEX_T = uint8_t;
pub type ALIGN_INDEX_T = uint8_t;
pub type BG_COLOR_INDEX_T = uint8_t;
pub type FG_COLOR_INDEX_T = uint8_t;
pub type FONT_INDEX_T = uint8_t;
pub type __u32 = u32;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct fb_var_screeninfo {
    pub xres: __u32,
    pub yres: __u32,
    pub xres_virtual: __u32,
    pub yres_virtual: __u32,
    pub xoffset: __u32,
    pub yoffset: __u32,
    pub bits_per_pixel: __u32,
    pub grayscale: __u32,
    pub red: fb_bitfield,
    pub green: fb_bitfield,
    pub blue: fb_bitfield,
    pub transp: fb_bitfield,
    pub nonstd: __u32,
    pub activate: __u32,
    pub height: __u32,
    pub width: __u32,
    pub accel_flags: __u32,
    pub pixclock: __u32,
    pub left_margin: __u32,
    pub right_margin: __u32,
    pub upper_margin: __u32,
    pub lower_margin: __u32,
    pub hsync_len: __u32,
    pub vsync_len: __u32,
    pub sync: __u32,
    pub vmode: __u32,
    pub rotate: __u32,
    pub colorspace: __u32,
    pub reserved: [__u32; 4],
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct fb_bitfield {
    pub offset: __u32,
    pub length: __u32,
    pub msb_right: __u32,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct FBInkState {
    pub user_hz: ::core::ffi::c_long,
    pub font_name: *const std::ffi::c_char,
    pub view_width: uint32_t,
    pub view_height: uint32_t,
    pub screen_width: uint32_t,
    pub screen_height: uint32_t,
    pub scanline_stride: uint32_t,
    pub bpp: uint32_t,
    pub inverted_grayscale: bool,
    pub device_name: [std::ffi::c_char; 32],
    pub device_codename: [std::ffi::c_char; 32],
    pub device_platform: [std::ffi::c_char; 32],
    pub device_id: DEVICE_ID_T,
    pub pen_fg_color: uint8_t,
    pub pen_bg_color: uint8_t,
    pub screen_dpi: ::core::ffi::c_ushort,
    pub font_w: ::core::ffi::c_ushort,
    pub font_h: ::core::ffi::c_ushort,
    pub max_cols: ::core::ffi::c_ushort,
    pub max_rows: ::core::ffi::c_ushort,
    pub view_hori_origin: uint8_t,
    pub view_vert_origin: uint8_t,
    pub view_vert_offset: uint8_t,
    pub fontsize_mult: uint8_t,
    pub glyph_width: uint8_t,
    pub glyph_height: uint8_t,
    pub is_perfect_fit: bool,
    pub is_mtk: bool,
    pub is_sunxi: bool,
    pub is_tolino: bool,
    pub sunxi_has_fbdamage: bool,
    pub sunxi_force_rota: SUNXI_FORCE_ROTA_INDEX_T,
    pub is_kindle_legacy: bool,
    pub is_kobo_non_mt: bool,
    pub unreliable_wait_for: bool,
    pub can_wake_epdc: bool,
    pub ntx_boot_rota: uint8_t,
    pub ntx_rota_quirk: NTX_ROTA_INDEX_T,
    pub rotation_map: [uint8_t; 4],
    pub touch_swap_axes: bool,
    pub touch_mirror_x: bool,
    pub touch_mirror_y: bool,
    pub is_ntx_quirky_landscape: bool,
    pub current_rota: uint8_t,
    pub can_rotate: bool,
    pub can_hw_invert: bool,
    pub has_eclipse_wfm: bool,
    pub has_color_panel: bool,
    pub pixel_format: FBINK_PXFMT_INDEX_T,
    pub can_wait_for_submission: bool,
}
pub type FBINK_PXFMT_INDEX_T = uint8_t;
pub type NTX_ROTA_INDEX_T = uint8_t;
pub type SUNXI_FORCE_ROTA_INDEX_T = int8_t;
pub type int8_t = __int8_t;
pub type __int8_t = i8;
pub type DEVICE_ID_T = uint16_t;
pub type uint16_t = __uint16_t;
pub type __uint16_t = u16;
pub type uint32_t = __uint32_t;
pub type __uint32_t = u32;
pub type FILE = _IO_FILE;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _IO_FILE {
    pub _flags: i32,
    pub _IO_read_ptr: *mut std::ffi::c_char,
    pub _IO_read_end: *mut std::ffi::c_char,
    pub _IO_read_base: *mut std::ffi::c_char,
    pub _IO_write_base: *mut std::ffi::c_char,
    pub _IO_write_ptr: *mut std::ffi::c_char,
    pub _IO_write_end: *mut std::ffi::c_char,
    pub _IO_buf_base: *mut std::ffi::c_char,
    pub _IO_buf_end: *mut std::ffi::c_char,
    pub _IO_save_base: *mut std::ffi::c_char,
    pub _IO_backup_base: *mut std::ffi::c_char,
    pub _IO_save_end: *mut std::ffi::c_char,
    pub _markers: *mut _IO_marker,
    pub _chain: *mut _IO_FILE,
    pub _fileno: i32,
    pub _flags2: [u8; 3],
    pub _short_backupbuf: [std::ffi::c_char; 1],
    pub _old_offset: __off_t,
    pub _cur_column: ::core::ffi::c_ushort,
    pub _vtable_offset: ::core::ffi::c_schar,
    pub _shortbuf: [std::ffi::c_char; 1],
    pub _lock: *mut ::core::ffi::c_void,
    pub _offset: __off64_t,
    pub _codecvt: *mut _IO_codecvt,
    pub _wide_data: *mut _IO_wide_data,
    pub _freeres_list: *mut _IO_FILE,
    pub _freeres_buf: *mut ::core::ffi::c_void,
    pub _prevchain: *mut *mut _IO_FILE,
    pub _mode: i32,
    pub _unused2: [std::ffi::c_char; 40],
}
pub type __off64_t = __int64_t;
pub type __int64_t = i64;
pub type _IO_lock_t = ();
pub type __off_t = ::core::ffi::c_long;
pub const HWD_ORDERED: C2RustUnnamed_1 = 3;
pub const WFM_GC16: C2RustUnnamed_0 = 2;
pub const WFM_GCC16: C2RustUnnamed_0 = 26;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed {
    pub name: *const std::ffi::c_char,
    pub mode: WFM_MODE_INDEX_T,
}
pub const WFM_GLRC16: C2RustUnnamed_0 = 27;
pub const WFM_REAGL: C2RustUnnamed_0 = 6;
pub const WFM_GC16_FAST: C2RustUnnamed_0 = 8;
pub const WFM_GL16_FAST: C2RustUnnamed_0 = 9;
pub const WFM_GL16: C2RustUnnamed_0 = 5;
pub const WFM_A2: C2RustUnnamed_0 = 4;
pub const WFM_DU4: C2RustUnnamed_0 = 10;
pub const WFM_DU: C2RustUnnamed_0 = 1;
pub const WFM_AUTO: C2RustUnnamed_0 = 0;
pub type C2RustUnnamed_0 = ::core::ffi::c_uchar;
pub const WFM_MAX: C2RustUnnamed_0 = 255;
pub const WFM_GLRCK16: C2RustUnnamed_0 = 33;
pub const WFM_GCCK16: C2RustUnnamed_0 = 32;
pub const WFM_P2SW: C2RustUnnamed_0 = 31;
pub const WFM_DUNM: C2RustUnnamed_0 = 30;
pub const WFM_GCK16_PARTIAL: C2RustUnnamed_0 = 29;
pub const WFM_GC16_PARTIAL: C2RustUnnamed_0 = 28;
pub const WFM_GC4L: C2RustUnnamed_0 = 25;
pub const WFM_CLEAR: C2RustUnnamed_0 = 24;
pub const WFM_GLK16: C2RustUnnamed_0 = 23;
pub const WFM_GU16: C2RustUnnamed_0 = 22;
pub const WFM_GS16: C2RustUnnamed_0 = 21;
pub const WFM_GC16HQ: C2RustUnnamed_0 = 20;
pub const WFM_A2OUT: C2RustUnnamed_0 = 19;
pub const WFM_A2IN: C2RustUnnamed_0 = 18;
pub const WFM_INIT2: C2RustUnnamed_0 = 17;
pub const WFM_UNKNOWN: C2RustUnnamed_0 = 16;
pub const WFM_INIT: C2RustUnnamed_0 = 15;
pub const WFM_GLKW16: C2RustUnnamed_0 = 14;
pub const WFM_GCK16: C2RustUnnamed_0 = 13;
pub const WFM_GL16_INV: C2RustUnnamed_0 = 12;
pub const WFM_GL4: C2RustUnnamed_0 = 11;
pub const WFM_REAGLD: C2RustUnnamed_0 = 7;
pub const WFM_GC4: C2RustUnnamed_0 = 3;
pub type C2RustUnnamed_1 = ::core::ffi::c_uchar;
pub const HWD_LEGACY: C2RustUnnamed_1 = 255;
pub const HWD_QUANT_ONLY: C2RustUnnamed_1 = 4;
pub const HWD_ATKINSON: C2RustUnnamed_1 = 2;
pub const HWD_FLOYD_STEINBERG: C2RustUnnamed_1 = 1;
pub const HWD_PASSTHROUGH: C2RustUnnamed_1 = 0;
static mut kEmpty: ke_rect = ke_rect {
    x: 0i32,
    y: 0i32,
    w: 0i32,
    h: 0i32,
};
#[no_mangle]
pub unsafe extern "C" fn ke_rect_empty(mut r: ke_rect) -> i32 {
    return (r.w <= 0i32 || r.h <= 0i32) as i32;
}
#[no_mangle]
pub unsafe extern "C" fn ke_rect_union(mut a: ke_rect, mut b: ke_rect) -> ke_rect {
    if ke_rect_empty(a) != 0 {
        return b;
    }
    if ke_rect_empty(b) != 0 {
        return a;
    }
    let mut x0: i32 = if a.x < b.x { a.x } else { b.x };
    let mut y0: i32 = if a.y < b.y { a.y } else { b.y };
    let mut x1: i32 = if a.x + a.w > b.x + b.w {
        a.x + a.w
    } else {
        b.x + b.w
    };
    let mut y1: i32 = if a.y + a.h > b.y + b.h {
        a.y + a.h
    } else {
        b.y + b.h
    };
    let mut r: ke_rect = ke_rect {
        x: x0,
        y: y0,
        w: x1 - x0,
        h: y1 - y0,
    };
    return r;
}
#[no_mangle]
pub unsafe extern "C" fn ke_rect_clip(mut r: ke_rect, mut w: i32, mut h: i32) -> ke_rect {
    let mut x0: i32 = if r.x < 0i32 { 0i32 } else { r.x };
    let mut y0: i32 = if r.y < 0i32 { 0i32 } else { r.y };
    let mut x1: i32 = if r.x + r.w > w { w } else { r.x + r.w };
    let mut y1: i32 = if r.y + r.h > h { h } else { r.y + r.h };
    if x1 <= x0 || y1 <= y0 {
        return kEmpty;
    }
    let mut c: ke_rect = ke_rect {
        x: x0,
        y: y0,
        w: x1 - x0,
        h: y1 - y0,
    };
    return c;
}
#[no_mangle]
pub unsafe extern "C" fn ke_config_default(mut config: *mut ke_config) {
    (*config).burst_gap_ms = 250i32;
    (*config).frame_ms = 200i32;
    (*config).settle_ms = 700i32;
    (*config).full_every = 24i32;
    (*config).page_percent = 60i32;
    (*config).flash_percent = 0i32;
}
#[no_mangle]
pub unsafe extern "C" fn ke_policy_init(
    mut p: *mut ke_policy,
    mut panel_w: i32,
    mut panel_h: i32,
    mut config: *const ke_config,
    mut emit: ke_emit_fn,
    mut ctx: *mut ::core::ffi::c_void,
) {
    memset(
        p as *mut ::core::ffi::c_void,
        0i32,
        ::core::mem::size_of::<ke_policy>() as size_t,
    );
    if !config.is_null() {
        (*p).config = *config;
    } else {
        ke_config_default(&raw mut (*p).config);
    }
    (*p).panel_w = panel_w;
    (*p).panel_h = panel_h;
    (*p).emit = emit;
    (*p).ctx = ctx;
    (*p).last_damage_ms = -(1000000i32) as i64;
    (*p).last_flash_ms = -(1000000i32) as i64;
    (*p).last_emit_ms = -(1000000i32) as i64;
}
unsafe extern "C" fn whole(mut p: *const ke_policy) -> ke_rect {
    let mut r: ke_rect = ke_rect {
        x: 0i32,
        y: 0i32,
        w: (*p).panel_w,
        h: (*p).panel_h,
    };
    return r;
}
unsafe extern "C" fn area(mut r: ke_rect) -> i64 {
    return if ke_rect_empty(r) != 0 {
        0 as i64
    } else {
        r.w as i64 * r.h as i64
    };
}
unsafe extern "C" fn policy_emit(
    mut p: *mut ke_policy,
    mut rect: ke_rect,
    mut kind: ke_kind,
    mut now: i64,
) {
    rect = ke_rect_clip(rect, (*p).panel_w, (*p).panel_h);
    if ke_rect_empty(rect) != 0 {
        return;
    }
    if rect.w == 1i32 && (*p).panel_w > 1i32 {
        if rect.x == (*p).panel_w - 1i32 {
            rect.x -= 1;
        }
        rect.w = 2i32;
    }
    if rect.h == 1i32 && (*p).panel_h > 1i32 {
        if rect.y == (*p).panel_h - 1i32 {
            rect.y -= 1;
        }
        rect.h = 2i32;
    }
    if kind as u32 == KE_QUALITY as i32 as u32 || kind as u32 == KE_CLEAN as i32 as u32 {
        (*p).since_full += 1;
        if (*p).config.flash_percent == 0
            && (*p).config.full_every > 0i32
            && (*p).since_full >= (*p).config.full_every
        {
            kind = KE_FULL;
            rect = whole(p);
        }
    }
    if kind as u32 == KE_FULL as i32 as u32 {
        (*p).since_full = 0i32;
        (*p).flash_pending = 0i32;
        (*p).last_flash_ms = now;
        (*p).ghosted = kEmpty;
    } else if kind as u32 == KE_FAST as i32 as u32 {
        (*p).ghosted = ke_rect_union((*p).ghosted, rect);
    } else if kind as u32 == KE_CLEAN as i32 as u32 {
        let mut u: ke_rect = ke_rect_union(rect, (*p).ghosted);
        if u.x == rect.x && u.y == rect.y && u.w == rect.w && u.h == rect.h {
            (*p).ghosted = kEmpty;
        }
    }
    let mut r: ke_refresh = ke_refresh {
        rect: rect,
        kind: kind,
    };
    (*p).last = rect;
    (*p).last_emit_ms = now;
    (*p).emit.expect("non-null function pointer")((*p).ctx, &raw mut r);
}
unsafe extern "C" fn flush_quality(mut p: *mut ke_policy, mut now: i64) {
    let mut r: ke_rect = (*p).pending;
    (*p).pending = kEmpty;
    if ke_rect_empty(r) != 0 {
        return;
    }
    let mut percent: i64 = area(r) * 100 as i64
        / (if area(whole(p)) != 0 {
            area(whole(p))
        } else {
            1 as i64
        });
    let mut kind: ke_kind = (if percent >= (*p).config.page_percent as i64 {
        KE_CLEAN as i32
    } else {
        KE_QUALITY as i32
    }) as ke_kind;
    if kind as u32 == KE_CLEAN as i32 as u32 {
        r = ke_rect_union(r, (*p).ghosted);
    }
    policy_emit(p, r, kind, now);
}
unsafe extern "C" fn flush_fast(mut p: *mut ke_policy, mut now: i64) {
    let mut r: ke_rect = (*p).pending;
    (*p).pending = kEmpty;
    policy_emit(p, r, KE_FAST, now);
}
#[no_mangle]
pub unsafe extern "C" fn ke_policy_damage(
    mut p: *mut ke_policy,
    mut rect: ke_rect,
    mut now_ms: i64,
) {
    rect = ke_rect_clip(rect, (*p).panel_w, (*p).panel_h);
    if ke_rect_empty(rect) != 0 {
        return;
    }
    if (*p).config.flash_percent > 0i32
        && area(rect) * 100 as i64 >= area(whole(p)) * (*p).config.flash_percent as i64
    {
        (*p).flash_pending = 1i32;
        (*p).last_large_ms = now_ms;
    }
    let gap: i64 = now_ms - (*p).last_damage_ms;
    (*p).last_damage_ms = now_ms;
    (*p).pending = ke_rect_union((*p).pending, rect);
    if (*p).interacting != 0 || (*p).in_burst != 0 || gap < (*p).config.burst_gap_ms as i64 {
        (*p).in_burst = 1i32;
        if now_ms - (*p).last_emit_ms >= (*p).config.frame_ms as i64 {
            flush_fast(p, now_ms);
        }
        return;
    }
    flush_quality(p, now_ms);
}
#[no_mangle]
pub unsafe extern "C" fn ke_policy_interaction(
    mut p: *mut ke_policy,
    mut active: i32,
    mut now_ms: i64,
) {
    (*p).interacting = if active != 0 { 1i32 } else { 0i32 };
    if active != 0 {
        (*p).in_burst = 1i32;
    } else {
        if (*p).flash_pending != 0 {
            (*p).last_large_ms = now_ms;
        }
        (*p).last_damage_ms = now_ms;
    };
}
unsafe extern "C" fn later(mut a: i64, mut b: i64) -> i64 {
    return if a > b { a } else { b };
}
unsafe extern "C" fn earlier_delay(mut current: i32, mut remaining: i64) -> i32 {
    let mut delay: i32 = if remaining <= 0 as i64 {
        0i32
    } else if remaining > INT_MAX as i64 {
        INT_MAX
    } else {
        remaining as i32
    };
    return if current < 0i32 || delay < current {
        delay
    } else {
        current
    };
}
unsafe extern "C" fn flash_delay(mut p: *const ke_policy, mut now_ms: i64) -> i32 {
    if (*p).config.flash_percent <= 0i32 || (*p).interacting != 0 {
        return -(1i32);
    }
    let cooldown: i64 = 1800 as i64 - (now_ms - (*p).last_flash_ms);
    let mut delay: i32 = -(1i32);
    if (*p).flash_pending != 0 {
        delay = earlier_delay(
            delay,
            later(
                cooldown,
                (*p).config.settle_ms as i64 - (now_ms - (*p).last_large_ms),
            ),
        );
    }
    if (*p).config.full_every > 0i32 && (*p).since_full >= (*p).config.full_every {
        delay = earlier_delay(
            delay,
            later(cooldown, 1400 as i64 - (now_ms - (*p).last_damage_ms)),
        );
    }
    return delay;
}
#[no_mangle]
pub unsafe extern "C" fn ke_policy_next_ms(mut p: *const ke_policy, mut now_ms: i64) -> i32 {
    let mut delay: i32 = flash_delay(p, now_ms);
    let quiet: i64 = now_ms - (*p).last_damage_ms;
    if ke_rect_empty((*p).pending) == 0 {
        let frame: i64 = (*p).config.frame_ms as i64 - (now_ms - (*p).last_emit_ms);
        delay = earlier_delay(delay, if (*p).in_burst != 0 { frame } else { 0 as i64 });
    } else if (*p).interacting == 0 && (*p).in_burst != 0 {
        delay = earlier_delay(delay, (*p).config.burst_gap_ms as i64 - quiet);
    }
    if (*p).flash_pending == 0
        && (*p).interacting == 0
        && (*p).in_burst == 0
        && ke_rect_empty((*p).ghosted) == 0
    {
        delay = earlier_delay(delay, (*p).config.settle_ms as i64 - quiet);
    }
    return delay;
}
#[no_mangle]
pub unsafe extern "C" fn ke_policy_tick(mut p: *mut ke_policy, mut now_ms: i64) {
    let quiet: i64 = now_ms - (*p).last_damage_ms;
    if flash_delay(p, now_ms) == 0i32 {
        ke_policy_clean(p, 1i32, now_ms);
        return;
    }
    if ke_rect_empty((*p).pending) == 0 {
        if (*p).in_burst == 0 {
            flush_quality(p, now_ms);
        } else if now_ms - (*p).last_emit_ms >= (*p).config.frame_ms as i64 {
            flush_fast(p, now_ms);
        }
    }
    if (*p).in_burst != 0
        && (*p).interacting == 0
        && quiet >= (*p).config.burst_gap_ms as i64
        && ke_rect_empty((*p).pending) != 0
    {
        (*p).in_burst = 0i32;
    }
    if (*p).flash_pending == 0
        && (*p).interacting == 0
        && (*p).in_burst == 0
        && quiet >= (*p).config.settle_ms as i64
        && ke_rect_empty((*p).ghosted) == 0
    {
        let mut r: ke_rect = (*p).ghosted;
        policy_emit(p, r, KE_CLEAN, now_ms);
        (*p).ghosted = kEmpty;
    }
}
#[no_mangle]
pub unsafe extern "C" fn ke_policy_clean(mut p: *mut ke_policy, mut full: i32, mut now_ms: i64) {
    if full != 0 {
        (*p).pending = kEmpty;
        policy_emit(p, whole(p), KE_FULL, now_ms);
        return;
    }
    let mut r: ke_rect = ke_rect_union((*p).last, (*p).ghosted);
    if ke_rect_empty(r) != 0 {
        r = whole(p);
    }
    policy_emit(p, r, KE_CLEAN, now_ms);
    (*p).ghosted = kEmpty;
}
pub const KOSURF_EINK_ABI_VERSION: i32 = 1i32;
pub const FBIOGET_VSCREENINFO: i32 = 0x4600 as i32;
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
pub const true_0: i32 = 1i32;
static mut g: ke_state = ke_state {
    open: 0,
    fd: 0,
    debug: 0,
    color_panel: 0,
    cfg: [FBInkConfig {
        row: 0,
        col: 0,
        fontmult: 0,
        fontname: 0,
        is_inverted: false,
        is_flashing: false,
        is_cleared: false,
        is_centered: false,
        hoffset: 0,
        voffset: 0,
        is_halfway: false,
        is_padded: false,
        is_rpadded: false,
        fg_color: 0,
        bg_color: 0,
        is_overlay: false,
        is_bgless: false,
        is_fgless: false,
        no_viewport: false,
        is_verbose: false,
        is_quiet: false,
        ignore_alpha: false,
        halign: 0,
        valign: 0,
        scaled_width: 0,
        scaled_height: 0,
        wfm_mode: 0,
        dithering_mode: 0,
        sw_dithering: false,
        cfa_mode: 0,
        is_nightmode: false,
        no_refresh: false,
        no_merge: false,
        is_animated: false,
        saturation_boost: 0,
        to_syslog: false,
    }; 4],
    policy: ke_policy {
        config: ke_config {
            burst_gap_ms: 0,
            frame_ms: 0,
            settle_ms: 0,
            full_every: 0,
            page_percent: 0,
            flash_percent: 0,
        },
        panel_w: 0,
        panel_h: 0,
        emit: None,
        ctx: ::core::ptr::null::<::core::ffi::c_void>() as *mut ::core::ffi::c_void,
        pending: ke_rect {
            x: 0,
            y: 0,
            w: 0,
            h: 0,
        },
        ghosted: ke_rect {
            x: 0,
            y: 0,
            w: 0,
            h: 0,
        },
        last: ke_rect {
            x: 0,
            y: 0,
            w: 0,
            h: 0,
        },
        interacting: 0,
        in_burst: 0,
        last_damage_ms: 0,
        last_emit_ms: 0,
        flash_pending: 0,
        last_large_ms: 0,
        last_flash_ms: 0,
        since_full: 0,
    },
};
static mut kWaveforms: [C2RustUnnamed; 11] = [
    C2RustUnnamed {
        name: b"AUTO\0" as *const u8 as *const std::ffi::c_char,
        mode: WFM_AUTO as i32 as WFM_MODE_INDEX_T,
    },
    C2RustUnnamed {
        name: b"DU\0" as *const u8 as *const std::ffi::c_char,
        mode: WFM_DU as i32 as WFM_MODE_INDEX_T,
    },
    C2RustUnnamed {
        name: b"DU4\0" as *const u8 as *const std::ffi::c_char,
        mode: WFM_DU4 as i32 as WFM_MODE_INDEX_T,
    },
    C2RustUnnamed {
        name: b"A2\0" as *const u8 as *const std::ffi::c_char,
        mode: WFM_A2 as i32 as WFM_MODE_INDEX_T,
    },
    C2RustUnnamed {
        name: b"GL16\0" as *const u8 as *const std::ffi::c_char,
        mode: WFM_GL16 as i32 as WFM_MODE_INDEX_T,
    },
    C2RustUnnamed {
        name: b"GL16_FAST\0" as *const u8 as *const std::ffi::c_char,
        mode: WFM_GL16_FAST as i32 as WFM_MODE_INDEX_T,
    },
    C2RustUnnamed {
        name: b"GC16\0" as *const u8 as *const std::ffi::c_char,
        mode: WFM_GC16 as i32 as WFM_MODE_INDEX_T,
    },
    C2RustUnnamed {
        name: b"GC16_FAST\0" as *const u8 as *const std::ffi::c_char,
        mode: WFM_GC16_FAST as i32 as WFM_MODE_INDEX_T,
    },
    C2RustUnnamed {
        name: b"REAGL\0" as *const u8 as *const std::ffi::c_char,
        mode: WFM_REAGL as i32 as WFM_MODE_INDEX_T,
    },
    C2RustUnnamed {
        name: b"GCC16\0" as *const u8 as *const std::ffi::c_char,
        mode: WFM_GCC16 as i32 as WFM_MODE_INDEX_T,
    },
    C2RustUnnamed {
        name: b"GLRC16\0" as *const u8 as *const std::ffi::c_char,
        mode: WFM_GLRC16 as i32 as WFM_MODE_INDEX_T,
    },
];
static mut kKindNames: [*const std::ffi::c_char; 4] = [
    b"fast\0" as *const u8 as *const std::ffi::c_char,
    b"quality\0" as *const u8 as *const std::ffi::c_char,
    b"clean\0" as *const u8 as *const std::ffi::c_char,
    b"full\0" as *const u8 as *const std::ffi::c_char,
];
unsafe extern "C" fn waveform_from_env(
    mut var: *const std::ffi::c_char,
    mut fallback: WFM_MODE_INDEX_T,
) -> WFM_MODE_INDEX_T {
    let mut value: *const std::ffi::c_char = getenv(var);
    if value.is_null() || *value == 0 {
        return fallback;
    }
    let mut i: size_t = 0 as size_t;
    while i
        < (::core::mem::size_of::<[C2RustUnnamed; 11]>() as usize)
            .wrapping_div(::core::mem::size_of::<C2RustUnnamed>() as usize)
    {
        if strcasecmp(value, kWaveforms[i as usize].name) == 0i32 {
            return kWaveforms[i as usize].mode;
        }
        i = i.wrapping_add(1);
    }
    fprintf(
        stderr,
        b"kosurf-eink: unknown waveform %s=%s, using default\n\0" as *const u8
            as *const std::ffi::c_char,
        var,
        value,
    );
    return fallback;
}
unsafe extern "C" fn int_from_env(
    mut var: *const std::ffi::c_char,
    mut fallback: i32,
    mut min: i32,
    mut max: i32,
) -> i32 {
    let mut value: *const std::ffi::c_char = getenv(var);
    if value.is_null() || *value == 0 {
        return fallback;
    }
    let mut end: *mut std::ffi::c_char = ::core::ptr::null_mut::<std::ffi::c_char>();
    let mut n: ::core::ffi::c_long = strtol(value, &raw mut end, 10i32);
    if *end as i32 != 0 || n < min as ::core::ffi::c_long || n > max as ::core::ffi::c_long {
        fprintf(
            stderr,
            b"kosurf-eink: ignoring %s=%s\n\0" as *const u8 as *const std::ffi::c_char,
            var,
            value,
        );
        return fallback;
    }
    return n as i32;
}
unsafe extern "C" fn fb_emit(mut ctx: *mut ::core::ffi::c_void, mut r: *const ke_refresh) {
    let mut s: *mut ke_state = ctx as *mut ke_state;
    let mut cfg: *const FBInkConfig =
        (&raw mut (*s).cfg as *mut FBInkConfig).offset((*r).kind as isize) as *mut FBInkConfig;
    let mut rv: i32 = fbink_refresh(
        (*s).fd,
        (*r).rect.y as uint32_t,
        (*r).rect.x as uint32_t,
        (*r).rect.w as uint32_t,
        (*r).rect.h as uint32_t,
        cfg,
    );
    if (*s).debug != 0 || rv < 0i32 {
        fprintf(
            stderr,
            b"kosurf-eink: %s %dx%d+%d+%d%s\n\0" as *const u8 as *const std::ffi::c_char,
            kKindNames[(*r).kind as usize],
            (*r).rect.w,
            (*r).rect.h,
            (*r).rect.x,
            (*r).rect.y,
            if rv < 0i32 {
                b" failed\0" as *const u8 as *const std::ffi::c_char
            } else {
                b"\0" as *const u8 as *const std::ffi::c_char
            },
        );
    }
}
#[no_mangle]
pub unsafe extern "C" fn kosurf_eink_abi_version() -> i32 {
    return KOSURF_EINK_ABI_VERSION;
}
#[no_mangle]
pub unsafe extern "C" fn kosurf_eink_open(mut fb_fd: i32) -> i32 {
    if g.open != 0 {
        return 0i32;
    }
    memset(
        &raw mut g as *mut ::core::ffi::c_void,
        0i32,
        ::core::mem::size_of::<ke_state>() as size_t,
    );
    g.fd = fb_fd;
    g.debug = (getenv(b"KOSURF_EINK_DEBUG\0" as *const u8 as *const std::ffi::c_char)
        != NULL as *mut std::ffi::c_char) as i32;
    let mut base: FBInkConfig = FBInkConfig {
        row: 0,
        col: 0,
        fontmult: 0,
        fontname: 0,
        is_inverted: false,
        is_flashing: false,
        is_cleared: false,
        is_centered: false,
        hoffset: 0,
        voffset: 0,
        is_halfway: false,
        is_padded: false,
        is_rpadded: false,
        fg_color: 0,
        bg_color: 0,
        is_overlay: false,
        is_bgless: false,
        is_fgless: false,
        no_viewport: false,
        is_verbose: false,
        is_quiet: false,
        ignore_alpha: false,
        halign: 0,
        valign: 0,
        scaled_width: 0,
        scaled_height: 0,
        wfm_mode: 0,
        dithering_mode: 0,
        sw_dithering: false,
        cfa_mode: 0,
        is_nightmode: false,
        no_refresh: false,
        no_merge: false,
        is_animated: false,
        saturation_boost: 0,
        to_syslog: false,
    };
    memset(
        &raw mut base as *mut ::core::ffi::c_void,
        0i32,
        ::core::mem::size_of::<FBInkConfig>() as size_t,
    );
    base.is_quiet = g.debug == 0;
    base.is_verbose = g.debug != 0;
    base.no_viewport = true_0 != 0;
    let mut rv: i32 = fbink_init(fb_fd, &raw mut base);
    if rv < 0i32 {
        fprintf(
            stderr,
            b"kosurf-eink: fbink_init failed (%d)\n\0" as *const u8 as *const std::ffi::c_char,
            rv,
        );
        return rv;
    }
    let mut state: FBInkState = FBInkState {
        user_hz: 0,
        font_name: ::core::ptr::null::<std::ffi::c_char>(),
        view_width: 0,
        view_height: 0,
        screen_width: 0,
        screen_height: 0,
        scanline_stride: 0,
        bpp: 0,
        inverted_grayscale: false,
        device_name: [0; 32],
        device_codename: [0; 32],
        device_platform: [0; 32],
        device_id: 0,
        pen_fg_color: 0,
        pen_bg_color: 0,
        screen_dpi: 0,
        font_w: 0,
        font_h: 0,
        max_cols: 0,
        max_rows: 0,
        view_hori_origin: 0,
        view_vert_origin: 0,
        view_vert_offset: 0,
        fontsize_mult: 0,
        glyph_width: 0,
        glyph_height: 0,
        is_perfect_fit: false,
        is_mtk: false,
        is_sunxi: false,
        is_tolino: false,
        sunxi_has_fbdamage: false,
        sunxi_force_rota: 0,
        is_kindle_legacy: false,
        is_kobo_non_mt: false,
        unreliable_wait_for: false,
        can_wake_epdc: false,
        ntx_boot_rota: 0,
        ntx_rota_quirk: 0,
        rotation_map: [0; 4],
        touch_swap_axes: false,
        touch_mirror_x: false,
        touch_mirror_y: false,
        is_ntx_quirky_landscape: false,
        current_rota: 0,
        can_rotate: false,
        can_hw_invert: false,
        has_eclipse_wfm: false,
        has_color_panel: false,
        pixel_format: 0,
        can_wait_for_submission: false,
    };
    memset(
        &raw mut state as *mut ::core::ffi::c_void,
        0i32,
        ::core::mem::size_of::<FBInkState>() as size_t,
    );
    fbink_get_state(&raw mut base, &raw mut state);
    g.color_panel = state.has_color_panel as i32;
    let mut var: fb_var_screeninfo = fb_var_screeninfo {
        xres: 0,
        yres: 0,
        xres_virtual: 0,
        yres_virtual: 0,
        xoffset: 0,
        yoffset: 0,
        bits_per_pixel: 0,
        grayscale: 0,
        red: fb_bitfield {
            offset: 0,
            length: 0,
            msb_right: 0,
        },
        green: fb_bitfield {
            offset: 0,
            length: 0,
            msb_right: 0,
        },
        blue: fb_bitfield {
            offset: 0,
            length: 0,
            msb_right: 0,
        },
        transp: fb_bitfield {
            offset: 0,
            length: 0,
            msb_right: 0,
        },
        nonstd: 0,
        activate: 0,
        height: 0,
        width: 0,
        accel_flags: 0,
        pixclock: 0,
        left_margin: 0,
        right_margin: 0,
        upper_margin: 0,
        lower_margin: 0,
        hsync_len: 0,
        vsync_len: 0,
        sync: 0,
        vmode: 0,
        rotate: 0,
        colorspace: 0,
        reserved: [0; 4],
    };
    memset(
        &raw mut var as *mut ::core::ffi::c_void,
        0i32,
        ::core::mem::size_of::<fb_var_screeninfo>() as size_t,
    );
    if ioctl(
        fb_fd,
        FBIOGET_VSCREENINFO as ::core::ffi::c_ulong,
        &raw mut var,
    ) != 0i32
    {
        return -*__errno_location();
    }
    let mut k: i32 = 0i32;
    while k < 4i32 {
        g.cfg[k as usize] = base;
        k += 1;
    }
    g.cfg[KE_FAST as i32 as usize].wfm_mode = waveform_from_env(
        b"KOSURF_EINK_FAST\0" as *const u8 as *const std::ffi::c_char,
        WFM_DU as i32 as WFM_MODE_INDEX_T,
    );
    g.cfg[KE_QUALITY as i32 as usize].wfm_mode = waveform_from_env(
        b"KOSURF_EINK_QUALITY\0" as *const u8 as *const std::ffi::c_char,
        WFM_AUTO as i32 as WFM_MODE_INDEX_T,
    );
    g.cfg[KE_CLEAN as i32 as usize].wfm_mode = waveform_from_env(
        b"KOSURF_EINK_CLEAN\0" as *const u8 as *const std::ffi::c_char,
        WFM_GC16 as i32 as WFM_MODE_INDEX_T,
    );
    g.cfg[KE_FULL as i32 as usize].wfm_mode = waveform_from_env(
        b"KOSURF_EINK_FULL\0" as *const u8 as *const std::ffi::c_char,
        (if g.color_panel != 0 {
            WFM_GCC16 as i32
        } else {
            WFM_GC16 as i32
        }) as WFM_MODE_INDEX_T,
    );
    g.cfg[KE_FULL as i32 as usize].is_flashing = true_0 != 0;
    let mut dither: *const std::ffi::c_char =
        getenv(b"KOSURF_EINK_FAST_DITHER\0" as *const u8 as *const std::ffi::c_char);
    if !dither.is_null()
        && strcasecmp(dither, b"ordered\0" as *const u8 as *const std::ffi::c_char) == 0i32
    {
        g.cfg[KE_FAST as i32 as usize].dithering_mode = HWD_ORDERED as i32 as HW_DITHER_INDEX_T;
    }
    let mut config: ke_config = ke_config {
        burst_gap_ms: 0,
        frame_ms: 0,
        settle_ms: 0,
        full_every: 0,
        page_percent: 0,
        flash_percent: 0,
    };
    ke_config_default(&raw mut config);
    config.flash_percent = int_from_env(
        b"KOSURF_EINK_FLASH_AREA\0" as *const u8 as *const std::ffi::c_char,
        0i32,
        0i32,
        100i32,
    );
    config.full_every = int_from_env(
        b"KOSURF_EINK_FULL_EVERY\0" as *const u8 as *const std::ffi::c_char,
        config.full_every,
        0i32,
        1000i32,
    );
    config.frame_ms = int_from_env(
        b"KOSURF_EINK_FRAME_MS\0" as *const u8 as *const std::ffi::c_char,
        config.frame_ms,
        50i32,
        2000i32,
    );
    config.settle_ms = int_from_env(
        b"KOSURF_EINK_SETTLE_MS\0" as *const u8 as *const std::ffi::c_char,
        config.settle_ms,
        100i32,
        10000i32,
    );
    ke_policy_init(
        &raw mut g.policy,
        var.xres as i32,
        var.yres as i32,
        &raw mut config,
        Some(fb_emit as unsafe extern "C" fn(*mut ::core::ffi::c_void, *const ke_refresh) -> ()),
        &raw mut g as *mut ::core::ffi::c_void,
    );
    g.open = 1i32;
    fprintf(
        stderr,
        b"kosurf-eink: FBInk %s on %s (%ux%u, %s panel)\n\0" as *const u8
            as *const std::ffi::c_char,
        fbink_version(),
        &raw mut state.device_name as *mut std::ffi::c_char,
        var.xres,
        var.yres,
        if g.color_panel != 0 {
            b"colour\0" as *const u8 as *const std::ffi::c_char
        } else {
            b"greyscale\0" as *const u8 as *const std::ffi::c_char
        },
    );
    return 0i32;
}
#[no_mangle]
pub unsafe extern "C" fn kosurf_eink_damage(
    mut x: i32,
    mut y: i32,
    mut width: i32,
    mut height: i32,
    mut now_ms: i64,
) {
    if g.open == 0 {
        return;
    }
    let mut r: ke_rect = ke_rect {
        x: x,
        y: y,
        w: width,
        h: height,
    };
    ke_policy_damage(&raw mut g.policy, r, now_ms);
}
#[no_mangle]
pub unsafe extern "C" fn kosurf_eink_interaction(mut active: i32, mut now_ms: i64) {
    if g.open != 0 {
        ke_policy_interaction(&raw mut g.policy, active, now_ms);
    }
}
#[no_mangle]
pub unsafe extern "C" fn kosurf_eink_tick(mut now_ms: i64) {
    if g.open != 0 {
        ke_policy_tick(&raw mut g.policy, now_ms);
    }
}
#[no_mangle]
pub unsafe extern "C" fn kosurf_eink_next_ms(mut now_ms: i64) -> i32 {
    return if g.open != 0 {
        ke_policy_next_ms(&raw mut g.policy, now_ms)
    } else {
        -(1i32)
    };
}
#[no_mangle]
pub unsafe extern "C" fn kosurf_eink_clean(mut full: i32) {
    if g.open != 0 {
        ke_policy_clean(&raw mut g.policy, full, g.policy.last_emit_ms);
    }
}
#[no_mangle]
pub unsafe extern "C" fn kosurf_eink_close() {
    if g.open == 0 {
        return;
    }
    fbink_close(-(1i32));
    g.open = 0i32;
}
pub const __INT_MAX__: i32 = 2147483647i32;
pub const INT_MAX: i32 = __INT_MAX__;
