// SPDX-License-Identifier: GPL-3.0-or-later
//! One native UI for the WPE toolbar, menu, address editor and both keyboards.
use super::{string, Screen};
use std::{
    cell::RefCell,
    ffi::{c_char, CString},
    rc::Rc,
};
type Paint = extern "C" fn(i32, i32, i32, i32, i32, i32, i32, *const c_char);
const BAR: i32 = 112;
const KEYS: i32 = 590;
const DARK: i32 = 22;
const BACK: i32 = 1;
const FORWARD: i32 = 2;
const LOADING: i32 = 4;
const ARTICLE: i32 = 8;
const READER: i32 = 16;
const SAVE: i32 = 32;
const SAVED: i32 = 64;
const CAN_BLOCK: i32 = 128;
const BLOCKING: i32 = 256;
const ROWS: i32 = 391;
const NORMAL: i32 = 0;
const MENU: i32 = 1;
const PICKER: i32 = 2;
const EDIT: i32 = 3;

#[derive(Default)]
struct Keyboard {
    shift: bool,
    symbols: bool,
    layouts: RefCell<KeyboardLayouts>,
}

#[derive(Default)]
struct KeyboardLayouts {
    geometry: (i32, i32, bool),
    variants: [Option<Rc<[Key]>>; 4],
}
struct Key {
    x: i32,
    y: i32,
    w: i32,
    s: String,
}
impl Keyboard {
    fn layout(&self, w: i32, h: i32, address: bool) -> Rc<[Key]> {
        let mut cache = self.layouts.borrow_mut();
        let geometry = (w, h, address);
        if cache.geometry != geometry {
            cache.geometry = geometry;
            cache.variants.fill(None);
        }
        let variant = usize::from(self.shift) + 2 * usize::from(self.symbols);
        Rc::clone(
            cache.variants[variant].get_or_insert_with(|| self.make_layout(w, h, address).into()),
        )
    }

    fn make_layout(&self, w: i32, h: i32, address: bool) -> Vec<Key> {
        let mut out = Vec::with_capacity(52);
        let letters = "qwertyuiopasdfghjklzxcvbnm90";
        let marks = b":/?#&=%_+@!$*()[];-',.<>|^\"~";
        for (row, chars) in ["1234567890", "qwertyuiop", "asdfghjkl", "zxcvbnm", ""]
            .iter()
            .enumerate()
        {
            let mut unit = if row == 2 { 5 } else { 0 };
            let mut add = |n: i32, s: &str| {
                let x = unit * w / 100;
                unit += n;
                out.push(Key {
                    x: x + 6,
                    y: h - KEYS + 19 + row as i32 * 112,
                    w: unit * w / 100 - x - 12,
                    s: s.into(),
                })
            };
            if row == 3 {
                add(15, "Shift")
            }
            for mut c in chars.chars() {
                if self.symbols {
                    if let Some(i) = letters.find(c) {
                        c = marks[i] as char
                    }
                } else if self.shift {
                    c = c.to_ascii_uppercase()
                }
                add(10, &c.to_string())
            }
            if row == 3 {
                add(15, "Delete")
            }
            if row == 4 {
                add(15, if self.symbols { "ABC" } else { "#+=" });
                add(10, "Hide");
                add(10, if address { "/" } else { "," });
                add(30, "Space");
                add(10, ".");
                add(10, if address { ".com" } else { "@" });
                add(15, if address { "Open" } else { "Enter" })
            }
        }
        out
    }
    fn at(&self, w: i32, h: i32, x: i32, y: i32, address: bool) -> Option<String> {
        self.layout(w, h, address)
            .iter()
            .find(|k| x >= k.x - 5 && x < k.x + k.w + 5 && y >= k.y - 4 && y < k.y + 108)
            .map(|k| k.s.clone())
    }
    fn press(&mut self, key: &str) -> i32 {
        match key {
            "Shift" => {
                if !self.symbols {
                    self.shift = !self.shift
                }
                0
            }
            "ABC" | "#+=" => {
                self.symbols = !self.symbols;
                self.shift = false;
                0
            }
            "Delete" => 0xff08,
            "Enter" => 0xff0d,
            "Hide" => -1,
            other => {
                self.shift = false;
                if other == "Space" {
                    32
                } else {
                    other.as_bytes()[0] as i32
                }
            }
        }
    }
}
struct Canvas {
    screen: Screen,
    paint: Paint,
}
extern "C" fn unused(_: i32, _: i32, _: i32, _: i32, _: i32, _: i32, _: *const c_char) {}
impl Canvas {
    fn label(&self, x: i32, y: i32, w: i32, px: i32, style: i32, fg: i32, bg: i32, t: &str) {
        if let Ok(text) = CString::new(t) {
            (self.paint)(x, y, w, px, style, fg, bg, text.as_ptr())
        }
    }
    fn center(&self, x: i32, y: i32, w: i32, px: i32, fg: i32, bg: i32, t: &str) {
        self.label(x, y, w, px, 2, fg, bg, t)
    }
    fn rounded(&mut self, x: i32, y: i32, w: i32, h: i32, r: i32, g: u32) {
        for i in 0..h {
            let dy = (r - i.min(h - 1 - i)).max(0);
            let dx = r - ((r * r - dy * dy) as f64).sqrt() as i32;
            self.screen.rect(x + dx, y + i, w - 2 * dx, 1, g)
        }
    }
    fn keyboard(&mut self, kb: &Keyboard, address: bool) {
        let (w, h) = (self.screen.w, self.screen.h);
        self.screen.rect(0, h - KEYS, w, KEYS, 255);
        self.screen.rect(0, h - KEYS, w, 2, 48);
        for k in kb.layout(w, h, address).iter() {
            let lit = matches!(k.s.as_str(), "Open" | "Enter") || (kb.shift && k.s == "Shift");
            if lit {
                self.rounded(k.x, k.y, k.w, 104, 17, 10)
            } else {
                self.screen.outline(k.x, k.y, k.w, 104, 17)
            }
            self.center(
                k.x,
                k.y + 50,
                k.w,
                if k.s.len() == 1 { 43 } else { 29 },
                if lit { 255 } else { 10 },
                if lit { 10 } else { 255 },
                &k.s,
            )
        }
    }
    fn button(&mut self, x: i32, y: i32, w: i32, label: &str) {
        self.rounded(x, y, w, 96, 18, 18);
        self.center(x, y + 47, w, 34, 255, 18, label)
    }
}
#[derive(Default)]
pub struct Controls {
    page: Keyboard,
    address: Keyboard,
    edit: String,
    selected: bool,
    invalid: bool,
    mode: i32,
    rows: Vec<(&'static str, &'static str)>,
    flags: i32,
    arg: Option<CString>,
    error: bool,
    rendered: Option<RenderedToolbar>,
}

struct RenderedToolbar {
    pixels: *mut u32,
    w: i32,
    h: i32,
    mode: i32,
    flags: i32,
    uri: String,
    title: String,
    orientation: String,
    edit: String,
    selected: bool,
    invalid: bool,
    shift: bool,
    symbols: bool,
    error: bool,
}
fn shown(uri: &str, title: &str) -> String {
    if let Some(rest) = uri.strip_prefix("https://") {
        return rest.strip_suffix('/').unwrap_or(rest).into();
    }
    if uri.starts_with("http://") {
        return uri.into();
    }
    if title.is_empty() {
        "KOSurf".into()
    } else {
        title.into()
    }
}
fn normalize(input: &str) -> Option<String> {
    let v = input.trim();
    if v.is_empty()
        || v.len() > 8192
        || v.chars()
            .any(|c| c.is_control() || c.is_whitespace() || c == '\\')
    {
        return None;
    }
    let (scheme, rest) = v.split_once("://").unwrap_or(("https", v));
    let scheme = scheme.to_ascii_lowercase();
    let host = rest.split(['/', '?', '#']).next()?;
    if host.is_empty() || host.contains('@') || !matches!(scheme.as_str(), "http" | "https") {
        return None;
    }
    if !host.starts_with('[')
        && host
            .split_once(':')
            .is_some_and(|(_, p)| p.parse::<u16>().is_err())
    {
        return None;
    }
    Some(format!("{scheme}://{rest}"))
}
impl Controls {
    fn update_toolbar(
        &mut self,
        c: &mut Canvas,
        mode: i32,
        flags: i32,
        uri: &str,
        title: &str,
        orientation: &str,
    ) -> i32 {
        if self.mode != mode {
            self.error = false;
            self.invalid = false;
            if mode == EDIT {
                self.edit = if uri.starts_with("http:") || uri.starts_with("https:") {
                    uri.into()
                } else {
                    String::new()
                };
                self.selected = !self.edit.is_empty();
                self.address.shift = false;
                self.address.symbols = false;
            } else {
                self.edit.clear()
            }
            self.mode = mode
        }
        self.flags = flags;
        if let Some(last) = &mut self.rendered {
            let same_layout = last.pixels == c.screen.pixels
                && last.w == c.screen.w
                && last.h == c.screen.h
                && last.mode == mode
                && last.flags == flags
                && last.uri == uri
                && last.title == title
                && last.orientation == orientation
                && last.error == self.error
                // The validation label can extend below the address band.
                && last.invalid == self.invalid;
            if same_layout {
                if mode != EDIT {
                    return 0;
                }
                let address_changed = last.edit != self.edit || last.selected != self.selected;
                let keyboard_changed =
                    last.shift != self.address.shift || last.symbols != self.address.symbols;
                if !address_changed && !keyboard_changed {
                    return 0;
                }
                last.edit.clone_from(&self.edit);
                last.selected = self.selected;
                last.shift = self.address.shift;
                last.symbols = self.address.symbols;
                if address_changed {
                    c.screen.rect(0, 235, c.screen.w, 180, 255);
                    self.draw_address(c);
                }
                if keyboard_changed {
                    c.keyboard(&self.address, true);
                    return c.screen.h;
                }
                return -1;
            }
        }

        self.render(c, mode, flags, uri, title, orientation);
        self.rendered = Some(RenderedToolbar {
            pixels: c.screen.pixels,
            w: c.screen.w,
            h: c.screen.h,
            mode,
            flags,
            uri: uri.into(),
            title: title.into(),
            orientation: orientation.into(),
            edit: self.edit.clone(),
            selected: self.selected,
            invalid: self.invalid,
            shift: self.address.shift,
            symbols: self.address.symbols,
            error: self.error,
        });
        if mode == NORMAL {
            BAR
        } else {
            c.screen.h
        }
    }

    fn draw_address(&self, c: &mut Canvas) {
        let w = c.screen.w;
        c.screen.outline(45, 241, w - 90, 110, 18);
        let display = if self.edit.is_empty() {
            "example.com"
        } else {
            &self.edit
        };
        if self.selected {
            c.screen.rect(62, 258, w - 186, 75, 32)
        }
        c.label(
            72,
            296,
            w - 212,
            35,
            if self.selected { 0 } else { 4 },
            if self.selected {
                255
            } else if self.edit.is_empty() {
                95
            } else {
                0
            },
            if self.selected { 32 } else { 255 },
            display,
        );
        c.center(w - 133, 292, 74, 52, 0, 255, "×");
        if self.invalid {
            c.label(
                48,
                402,
                w - 96,
                32,
                0,
                0,
                255,
                "Enter a valid HTTP or HTTPS address.",
            )
        }
    }

    fn render(
        &mut self,
        c: &mut Canvas,
        mode: i32,
        flags: i32,
        uri: &str,
        title: &str,
        orientation: &str,
    ) {
        let w = c.screen.w;
        let h = c.screen.h;
        c.screen.rect(0, 0, w, BAR, DARK as u32);
        for (i, s) in ["←", "→", if flags & LOADING != 0 { "×" } else { "↻" }]
            .iter()
            .enumerate()
        {
            c.center(
                i as i32 * 96,
                54,
                96,
                55,
                if i < 2 && flags & (1 << i) == 0 {
                    126
                } else {
                    255
                },
                DARK,
                s,
            )
        }
        let edge = w - 500;
        c.rounded(292, 11, edge - 304, 90, 23, 49);
        c.label(313, 55, edge - 344, 34, 2, 255, 49, &shown(uri, title));
        for (i, s) in ["A", "⛶", "", "↷", "•••"].iter().enumerate() {
            let x = edge + i as i32 * 100;
            let on = (i == 0 && flags & READER != 0)
                || (i == 3 && mode == PICKER)
                || (i == 4 && mode == MENU);
            if on {
                c.rounded(x + 5, 11, 90, 90, 21, 255)
            }
            let fg = if on {
                10
            } else if i == 0 && flags & ARTICLE == 0 {
                135
            } else {
                255
            };
            let bg = if on { 255 } else { DARK };
            match i {
                1 => {
                    for dx in [27, 57] {
                        for dy in [33, 63] {
                            c.screen
                                .rect(x + dx, if dy == 33 { 33 } else { 74 }, 16, 5, 255);
                            c.screen
                                .rect(x + if dx == 27 { 27 } else { 68 }, dy, 5, 16, 255)
                        }
                    }
                }
                2 => {
                    for dx in [26, 39, 55] {
                        c.screen.rect(x + dx, 35, 6, 43, 255)
                    }
                    for j in 0..43 {
                        c.screen.rect(x + 66 + j / 4, 35 + j, 5, 1, 255)
                    }
                }
                _ => c.center(x, 54, 100, [42, 46, 38, 56, 27][i], fg, bg, s),
            }
        }
        if mode == NORMAL {
            return;
        }
        if mode == PICKER {
            let left = w - 622;
            c.screen.rect(left, 112, 596, 404, 10);
            c.screen.rect(left + 4, 116, 588, 396, 255);
            for (i, (id, name)) in [
                ("auto", "Auto-rotate"),
                ("portrait", "Portrait"),
                ("landscape", "Landscape"),
            ]
            .iter()
            .enumerate()
            {
                let y = 116 + i as i32 * 132;
                if i > 0 {
                    c.screen.rect(left + 30, y, 532, 2, 170)
                }
                c.label(
                    left + 102,
                    y + 64,
                    444,
                    39,
                    (orientation == *id) as i32,
                    8,
                    255,
                    name,
                );
                if orientation == *id {
                    c.center(left + 18, y + 65, 76, 44, 0, 255, "✓")
                }
            }
            return;
        }
        c.screen.rect(0, BAR, w, h - BAR, 255);
        if mode == EDIT {
            c.label(47, 177, w - 100, 39, 1, 12, 255, "Web address");
            c.center(w - 244, 177, 218, 34, 10, 255, "Cancel");
            self.draw_address(c);
            c.keyboard(&self.address, true);
            return;
        }
        c.label(
            45,
            178,
            w - 90,
            44,
            1,
            0,
            255,
            if title.is_empty() { "KOSurf" } else { title },
        );
        c.screen.outline(45, 250, w - 305, 96, 19);
        c.label(
            68,
            298,
            w - 360,
            32,
            0,
            45,
            255,
            if uri.is_empty() {
                "Enter a web address"
            } else {
                uri
            },
        );
        c.button(w - 240, 250, 195, "Edit");
        self.rows.clear();
        self.rows.push(if flags & LOADING != 0 {
            ("stop", "Stop loading")
        } else {
            ("reload", "Reload page")
        });
        if flags & SAVE != 0 {
            self.rows.push((
                "bookmark",
                if self.error {
                    "Could not save changes"
                } else if flags & SAVED != 0 {
                    "Remove bookmark"
                } else {
                    "Add bookmark"
                },
            ))
        }
        self.rows.extend([
            ("library", "Library"),
            ("fullscreen", "Full screen"),
            ("picker", "Screen orientation"),
            ("clean", "Clear ghosting"),
            ("exit", "Close KOSurf"),
        ]);
        if flags & CAN_BLOCK != 0 {
            let i = self.rows.len() - 2;
            self.rows.insert(i, ("blocking", "Block ads and trackers"));
        }
        let pitch = self.row_pitch(h);
        for (i, (id, name)) in self.rows.iter().enumerate() {
            let y = ROWS + i as i32 * pitch;
            c.screen.rule(y);
            let icon = match *id {
                "stop" => "×",
                "reload" => "↻",
                "bookmark" => {
                    if flags & SAVED != 0 {
                        "★"
                    } else {
                        "☆"
                    }
                }
                "library" => "≡",
                "fullscreen" => "□",
                "picker" => "↷",
                "blocking" => "⊘",
                "clean" => "✧",
                _ => "⇥",
            };
            c.center(42, y + 56, 76, 46, 5, 255, icon);
            c.label(
                142,
                y + 56,
                w - 510,
                37,
                (*id == "exit") as i32,
                0,
                255,
                name,
            );
            if *id == "blocking" {
                c.label(
                    w - 346,
                    y + 56,
                    312,
                    33,
                    0,
                    50,
                    255,
                    if flags & BLOCKING != 0 { "On" } else { "Off" },
                )
            }
            if *id == "picker" {
                c.label(
                    w - 346,
                    y + 56,
                    312,
                    33,
                    0,
                    50,
                    255,
                    match orientation {
                        "portrait" => "Portrait",
                        "landscape" => "Landscape",
                        _ => "Auto-rotate",
                    },
                )
            }
        }
    }
    /// Eight rows fit a landscape screen only a little closer together.
    fn row_pitch(&self, h: i32) -> i32 {
        ((h - ROWS) / self.rows.len().max(1) as i32).min(114)
    }
    fn tap(&mut self, w: i32, h: i32, x: i32, y: i32) -> i32 {
        let edge = w - 500;
        if y < BAR {
            return match x {
                0..96 if self.flags & BACK != 0 => 1,
                96..192 if self.flags & FORWARD != 0 => 2,
                192..288 => {
                    if self.flags & LOADING != 0 {
                        4
                    } else {
                        3
                    }
                }
                0..288 => 0,
                _ if x < edge => 5,
                _ => match (x - edge) / 100 {
                    0 if self.flags & ARTICLE != 0 => 6,
                    1 => 7,
                    2 => 8,
                    3 => {
                        if self.mode == PICKER {
                            11
                        } else {
                            9
                        }
                    }
                    4 => {
                        if self.mode != NORMAL {
                            11
                        } else {
                            10
                        }
                    }
                    _ => 0,
                },
            };
        }
        match self.mode {
            PICKER => {
                if x < w - 622 || x >= w - 26 || !(116..512).contains(&y) {
                    11
                } else {
                    12 + (y - 116) / 132
                }
            }
            MENU => {
                if y < ROWS {
                    return if y >= 235 { 5 } else { 0 };
                }
                match self
                    .rows
                    .get(((y - ROWS) / self.row_pitch(h)) as usize)
                    .map(|v| v.0)
                {
                    Some("reload") => 3,
                    Some("stop") => 4,
                    Some("bookmark") => {
                        // The host sets it again if this attempt fails too.
                        self.error = false;
                        15
                    }
                    Some("library") => 8,
                    Some("fullscreen") => 7,
                    Some("picker") => 9,
                    Some("clean") => 16,
                    Some("blocking") => 19,
                    Some("exit") => 17,
                    _ => 0,
                }
            }
            EDIT => {
                if y < 235 && x > w - 260 {
                    return 11;
                }
                if (235..360).contains(&y) {
                    if x > w - 149 {
                        self.edit.clear()
                    }
                    self.selected = false;
                    self.invalid = false;
                    return 0;
                }
                if let Some(k) = self.address.at(w, h, x, y, true) {
                    self.invalid = false;
                    match k.as_str() {
                        "Hide" => return 11,
                        "Open" => {
                            if let Some(uri) = normalize(&self.edit) {
                                self.arg = CString::new(uri).ok();
                                return 18;
                            }
                            self.invalid = true
                        }
                        "Shift" | "ABC" | "#+=" => {
                            self.address.press(&k);
                        }
                        _ => {
                            if self.selected {
                                self.edit.clear();
                                self.selected = false
                            }
                            if k == "Delete" {
                                self.edit.pop();
                            } else if self.edit.len() < 8192 {
                                self.edit.push_str(if k == "Space" { " " } else { &k });
                                self.address.shift = false
                            }
                        }
                    }
                }
                0
            }
            _ => 0,
        }
    }
}
#[no_mangle]
pub extern "C" fn ks_controls_new() -> *mut Controls {
    Box::into_raw(Box::<Controls>::default())
}
#[no_mangle]
pub unsafe extern "C" fn ks_controls_drop(c: *mut Controls) {
    drop(Box::from_raw(c))
}
#[no_mangle]
pub unsafe extern "C" fn ks_toolbar(
    c: &mut Controls,
    p: *mut u32,
    w: i32,
    h: i32,
    paint: Paint,
    mode: i32,
    flags: i32,
    uri: *const c_char,
    title: *const c_char,
    orientation: *const c_char,
) -> i32 {
    let mut cv = Canvas {
        screen: Screen {
            pixels: p,
            w,
            h,
            label: unused,
        },
        paint,
    };
    c.update_toolbar(
        &mut cv,
        mode,
        flags,
        string(uri),
        string(title),
        string(orientation),
    )
}
#[no_mangle]
pub extern "C" fn ks_invalidate(c: &mut Controls) {
    c.rendered = None;
}
#[no_mangle]
pub extern "C" fn ks_tap(c: &mut Controls, w: i32, h: i32, x: i32, y: i32) -> i32 {
    c.tap(w, h, x, y)
}
#[no_mangle]
pub extern "C" fn ks_error(c: &mut Controls) {
    c.error = true
}
#[no_mangle]
pub extern "C" fn ks_address(c: &Controls) -> *const c_char {
    c.arg.as_ref().map_or(std::ptr::null(), |s| s.as_ptr())
}
#[no_mangle]
pub extern "C" fn ks_keyboard(c: &Controls, p: *mut u32, w: i32, h: i32, paint: Paint) {
    Canvas {
        screen: Screen {
            pixels: p,
            w,
            h,
            label: unused,
        },
        paint,
    }
    .keyboard(&c.page, false)
}
#[no_mangle]
pub extern "C" fn ks_key(c: &mut Controls, w: i32, h: i32, x: i32, y: i32) -> i32 {
    c.page.at(w, h, x, y, false).map_or(0, |key| {
        let shifted = c.page.shift;
        let sym = c.page.press(&key);
        if shifted && !c.page.shift && sym > 0 {
            sym | 0x10000
        } else {
            sym
        }
    })
}
#[no_mangle]
pub unsafe extern "C" fn ks_find(c: &Controls, w: i32, h: i32, key: *const c_char) -> i32 {
    c.page
        .layout(w, h, false)
        .iter()
        .find(|k| k.s.eq_ignore_ascii_case(string(key)))
        .map_or(-1, |k| (k.y + 51) * w + k.x + k.w / 2)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn address_scheme_ignores_case() {
        assert_eq!(
            normalize("HTTPS://Example.com/Path?Q=A").as_deref(),
            Some("https://Example.com/Path?Q=A")
        );
        assert_eq!(normalize("Http://a.test").as_deref(), Some("http://a.test"));
        assert_eq!(normalize("FTP://a.test"), None);
    }
    #[test]
    fn bookmark_retry_clears_the_error() {
        let mut c = Controls {
            mode: MENU,
            error: true,
            rows: vec![("bookmark", "Could not save changes")],
            ..Default::default()
        };
        assert_eq!(c.tap(1264, 1680, 300, ROWS + 20), 15);
        assert!(!c.error);
    }
    #[test]
    fn address_and_keyboard() {
        for (w, h) in [(1264, 1680), (1680, 1264)] {
            let mut c = Controls {
                mode: EDIT,
                edit: "https://previous.test".into(),
                selected: true,
                ..Default::default()
            };
            for k in ["e", "x", "a", "m", "p", "l", "e", ".com", "Open"] {
                let key = c
                    .address
                    .layout(w, h, true)
                    .iter()
                    .find(|v| v.s == k)
                    .map(|v| (v.x + v.w / 2, v.y + 51))
                    .unwrap();
                assert_eq!(c.tap(w, h, key.0, key.1), if k == "Open" { 18 } else { 0 });
            }
            assert_eq!(c.arg.unwrap().to_bytes(), b"https://example.com");
            c.page.press("#+=");
            let symbols = c.page.layout(w, h, false);
            assert!(symbols.iter().any(|k| k.s == "~"));
            assert!(symbols
                .iter()
                .all(|k| k.x >= 0 && k.x + k.w <= w && k.y + 104 <= h));
        }
    }
    #[test]
    fn every_menu_row_is_on_screen_and_answers_taps() {
        extern "C" fn no_paint(
            _: i32,
            _: i32,
            _: i32,
            _: i32,
            _: i32,
            _: i32,
            _: i32,
            _: *const c_char,
        ) {
        }
        for (w, h) in [(1264, 1680), (1680, 1264)] {
            for (flags, want) in [
                (SAVE | CAN_BLOCK, vec![3, 15, 8, 7, 9, 19, 16, 17]),
                (SAVE, vec![3, 15, 8, 7, 9, 16, 17]),
                (CAN_BLOCK | BLOCKING, vec![3, 8, 7, 9, 19, 16, 17]),
            ] {
                let mut pixels = vec![0; (w * h) as usize];
                let mut c = Controls::default();
                let mut canvas = Canvas {
                    screen: Screen {
                        pixels: pixels.as_mut_ptr(),
                        w,
                        h,
                        label: unused,
                    },
                    paint: no_paint,
                };
                c.update_toolbar(&mut canvas, MENU, flags, "https://a.test", "", "auto");
                let pitch = c.row_pitch(h);
                assert!(pitch >= 100 && ROWS + pitch * want.len() as i32 <= h);
                let got: Vec<i32> = (0..want.len() as i32)
                    .map(|i| c.tap(w, h, 200, ROWS + i * pitch + pitch / 2))
                    .collect();
                assert_eq!(got, want);
            }
        }
    }
    #[test]
    fn keyboard_reuses_variants_until_geometry_changes() {
        let mut kb = Keyboard::default();
        let base = kb.layout(1264, 1680, true);
        assert!(Rc::ptr_eq(&base, &kb.layout(1264, 1680, true)));
        kb.press("Shift");
        let shifted = kb.layout(1264, 1680, true);
        assert!(shifted.iter().any(|k| k.s == "Q"));
        kb.press("Shift");
        assert!(Rc::ptr_eq(&base, &kb.layout(1264, 1680, true)));
        let rotated = kb.layout(1680, 1264, true);
        assert!(!Rc::ptr_eq(&base, &rotated));
        assert_eq!(rotated[0].y, 1264 - KEYS + 19);
    }

    #[test]
    fn toolbar_redraws_only_changed_editor_regions() {
        let (w, h) = (1264, 1680);
        let mut pixels = vec![0; (w * h) as usize];
        let mut full = pixels.clone();
        let mut c = Controls::default();
        extern "C" fn no_paint(
            _: i32,
            _: i32,
            _: i32,
            _: i32,
            _: i32,
            _: i32,
            _: i32,
            _: *const c_char,
        ) {
        }
        let mut canvas = Canvas {
            screen: Screen {
                pixels: pixels.as_mut_ptr(),
                w,
                h,
                label: unused,
            },
            paint: no_paint,
        };
        let draw = |c: &mut Controls, canvas: &mut Canvas| {
            c.update_toolbar(canvas, EDIT, 0, "https://before.test", "", "auto")
        };
        assert_eq!(draw(&mut c, &mut canvas), h);
        assert_eq!(draw(&mut c, &mut canvas), 0);
        let (start, end) = ((235 * w) as usize, (415 * w) as usize);
        let before = pixels.clone();
        c.edit = "after.test".into();
        c.selected = false;
        assert_eq!(draw(&mut c, &mut canvas), -1);
        assert_eq!(&pixels[..start], &before[..start]);
        assert_ne!(&pixels[start..end], &before[start..end]);
        assert_eq!(&pixels[end..], &before[end..]);

        c.address.press("Shift");
        assert_eq!(draw(&mut c, &mut canvas), h);
        assert_eq!(draw(&mut c, &mut canvas), 0);
        canvas.screen.pixels = full.as_mut_ptr();
        assert_eq!(draw(&mut c, &mut canvas), h);
        assert_eq!(pixels, full);

        full.fill(0);
        ks_invalidate(&mut c);
        assert_eq!(draw(&mut c, &mut canvas), h);
        assert_eq!(pixels, full);
        c.invalid = true;
        assert_eq!(draw(&mut c, &mut canvas), h);
    }

    #[test]
    fn no_script_addresses() {
        for v in [
            "file:///etc/passwd",
            "javascript:alert(1)",
            "data:text/plain,x",
            "http://a@b/",
            "a b",
        ] {
            assert!(normalize(v).is_none());
        }
    }
}
