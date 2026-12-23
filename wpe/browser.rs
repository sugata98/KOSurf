// SPDX-License-Identifier: GPL-3.0-or-later
//! Native start screen. All calls run on the GLib UI thread.
mod blocks;
mod cache;
mod controls;
mod panel;
mod places;
use places::Places;
use std::{
    ffi::{c_char, CStr, CString},
    path::Path,
};

type Label = extern "C" fn(i32, i32, i32, i32, i32, i32, *const c_char);
struct Screen {
    pixels: *mut u32,
    w: i32,
    h: i32,
    label: Label,
}
impl Screen {
    fn rect(&mut self, x: i32, y: i32, w: i32, h: i32, c: u32) {
        for row in y.max(0)..(y + h).min(self.h) {
            let start = row * self.w;
            let a = (start + x.clamp(0, self.w)) as usize;
            let b = (start + (x + w).clamp(0, self.w)) as usize;
            if b > a {
                unsafe { std::slice::from_raw_parts_mut(self.pixels.add(a), b - a) }
                    .fill(0xff000000 | c * 0x010101)
            }
        }
    }
    fn text(&self, x: i32, y: i32, width: i32, size: i32, weight: i32, gray: i32, s: &str) {
        if let Ok(s) = CString::new(s) {
            (self.label)(x, y, width, size, weight, gray, s.as_ptr())
        }
    }
    fn rule(&mut self, y: i32) {
        self.rect(60, y, self.w - 120, 2, 180)
    }
    fn outline(&mut self, x: i32, y: i32, w: i32, h: i32, r: i32) {
        for i in 0..h {
            let dy = (r - i.min(h - 1 - i)).max(0);
            let dx = r - ((r * r - dy * dy) as f64).sqrt() as i32;
            self.rect(x + dx, y + i, w - 2 * dx, 1, 63);
            if i >= 3 && i < h - 3 {
                let d = r - (((r - 3).pow(2) - dy * dy).max(0) as f64).sqrt() as i32;
                self.rect(x + d, y + i, w - 2 * d, 1, 255)
            }
        }
    }
}
#[derive(Clone, Copy)]
enum Action {
    Tab(usize),
    Open(usize),
    Remove(usize),
    TogglePin(usize),
    OpenPin(usize),
    TurnPins(i32),
    Link(&'static str),
    Turn(i32),
    Clear,
    Edit,
}
struct Hit(i32, i32, i32, i32, Action);
#[derive(Default)]
struct State {
    tab: usize,
    page: usize,
    pins_page: usize,
    confirm: bool,
    error: bool,
    hits: Vec<Hit>,
    url: Option<CString>,
}
pub struct Browser {
    places: Places,
    ui: State,
}
const PINS_PER_PAGE: usize = 3;

fn host(url: &str) -> &str {
    url.split_once("://")
        .map_or(url, |(_, v)| v)
        .split(['/', '?', '#'])
        .next()
        .unwrap_or(url)
}
impl Browser {
    fn draw(&mut self, mut s: Screen) {
        let ui = &mut self.ui;
        let w = s.w;
        let h = s.h;
        ui.hits.clear();
        s.rect(0, 0, w, h, 255);
        // Three staggered strokes form the folded-page mark.
        for i in 0..3 {
            s.rect(63 + i * 21, 60 - i * 10, 12, 47, 18);
        }
        s.text(145, 73, 360, 58, 1, 10, "KOSurf");
        s.outline(500, 25, w - 560, 100, 30);
        s.text(537, 75, w - 655, 34, 0, 68, "Enter a web address");
        s.text(w - 137, 73, 65, 42, 0, 10, "→");
        ui.hits.push(Hit(500, 25, w - 560, 100, Action::Edit));
        let col = (w - 120) / 3;
        s.rule(261);
        for (i, name) in ["Home", "Bookmarks", "History"].iter().enumerate() {
            let x = 60 + col * i as i32;
            let selected = ui.tab == i;
            s.text(
                x + 3,
                204,
                col - 8,
                40,
                selected as i32,
                if selected { 0 } else { 75 },
                name,
            );
            if selected {
                s.rect(x, 255, [137, 267, 168][i], 8, 0)
            }
            ui.hits.push(Hit(x, 149, col, 117, Action::Tab(i)));
        }
        let mut top = 289;
        if ui.tab == 0 {
            s.text(60, 339, w - 550, 30, 1, 74, "QUICK LINKS");
            let pins = self.places.bookmarks.iter().filter(|entry| entry.pinned);
            let pin_count = pins.clone().count();
            let last = pin_count.saturating_sub(1) / PINS_PER_PAGE;
            ui.pins_page = ui.pins_page.min(last);
            if pin_count == 0 {
                s.text(61, 443, w - 120, 34, 0, 64, "Pin a page from Bookmarks.");
            }
            if ui.pins_page > 0 {
                s.text(w - 495, 339, 195, 34, 1, 20, "← Previous");
                ui.hits
                    .push(Hit(w - 510, 294, 205, 83, Action::TurnPins(-1)));
            }
            if ui.pins_page < last {
                s.text(w - 221, 339, 160, 34, 1, 20, "Next →");
                ui.hits
                    .push(Hit(w - 240, 294, 195, 83, Action::TurnPins(1)));
            }
            for (i, entry) in pins
                .skip(ui.pins_page * PINS_PER_PAGE)
                .take(PINS_PER_PAGE)
                .enumerate()
            {
                let x = 60 + i as i32 * col;
                let title = if entry.title.trim().is_empty() || entry.title.chars().count()>13 {
                    host(&entry.url)
                } else {
                    &entry.title
                };
                s.outline(x, 388, col - 17, 121, 21);
                s.text(x + 24, 448, col - 102, 33, 1, 15, title.strip_prefix("www.").unwrap_or(title));
                s.text(x + col - 94, 446, 60, 41, 0, 30, "↗");
                ui.hits.push(Hit(
                    x,
                    388,
                    col - 17,
                    121,
                    Action::OpenPin(ui.pins_page * PINS_PER_PAGE + i),
                ));
            }
            top = 554;
        }
        let history = ui.tab != 1;
        let entries = if history {
            &self.places.history
        } else {
            &self.places.bookmarks
        };
        let heading = match ui.tab {
            0 => "RECENTLY VISITED".to_owned(),
            1 => format!("SAVED PAGES   ·   {}", entries.len()),
            _ => format!("RECENT PAGES   ·   {}", entries.len()),
        };
        s.text(
            60,
            top + 44,
            w - 460,
            30,
            1,
            74,
            if ui.error {
                "Could not save changes"
            } else {
                &heading
            },
        );
        if ui.tab == 2 && !entries.is_empty() {
            s.text(
                w - 405,
                top + 44,
                345,
                32,
                ui.confirm as i32,
                20,
                if ui.confirm {
                    "Tap again to clear"
                } else {
                    "Clear history"
                },
            );
            ui.hits.push(Hit(w - 430, top, 385, 99, Action::Clear));
        }
        if ui.tab == 1 {
            s.text(w - 290, top + 44, 225, 30, 0, 30, "Offline demos ↗");
            ui.hits.push(Hit(
                w - 315,
                top,
                270,
                96,
                Action::Link("file:///opt/kosurf/demos.html"),
            ));
        }
        top += 104;
        s.rule(top);
        let rows = ((h - top - 114) / 148).max(1) as usize;
        let last = entries.len().saturating_sub(1) / rows;
        ui.page = ui.page.min(last);
        if entries.is_empty() {
            s.text(
                61,
                top + 105,
                w - 128,
                43,
                1,
                16,
                if history {
                    "No recent pages"
                } else {
                    "No bookmarks yet"
                },
            );
            s.text(
                61,
                top + 184,
                w - 128,
                34,
                0,
                64,
                if history {
                    "Pages you visit will appear here."
                } else {
                    "Open a web page and choose  ···  →  Add bookmark."
                },
            );
        }
        for (i, e) in entries.iter().enumerate().skip(ui.page * rows).take(rows) {
            let y = top + (i % rows) as i32 * 148;
            let domain = host(&e.url);
            let title = if e.title.trim().is_empty() {
                domain
            } else {
                &e.title
            };
            let open_width = if ui.tab == 1 { w - 398 } else { w - 235 };
            s.text(62, y + 49, open_width - 10, 40, 1, 10, title);
            let sub = e.url.split(['?', '#']).next().unwrap_or(domain);
            s.text(
                62,
                y + 105,
                open_width - 10,
                31,
                0,
                70,
                sub.strip_prefix("https://").unwrap_or(sub),
            );
            s.rule(y + 148);
            ui.hits.push(Hit(60, y, open_width, 148, Action::Open(i)));
            if ui.tab == 1 {
                s.text(
                    w - 310,
                    y + 74,
                    125,
                    34,
                    e.pinned as i32,
                    30,
                    if e.pinned { "Unpin" } else { "Pin" },
                );
                ui.hits
                    .push(Hit(w - 338, y, 163, 148, Action::TogglePin(i)));
            }
            if ui.tab == 0 {
                s.text(w - 134, y + 74, 80, 46, 0, 22, "→");
                ui.hits.push(Hit(w - 175, y, 135, 148, Action::Open(i)));
            } else {
                s.text(w - 134, y + 74, 80, 50, 0, 30, "×");
                ui.hits.push(Hit(w - 175, y, 135, 148, Action::Remove(i)));
            }
        }
        if last > 0 {
            s.text(
                w / 2 - 55,
                h - 61,
                240,
                32,
                0,
                45,
                &format!("{} / {}", ui.page + 1, last + 1),
            );
            if ui.page > 0 {
                s.text(60, h - 61, 300, 37, 1, 0, "←  Previous");
                ui.hits.push(Hit(0, h - 115, 370, 115, Action::Turn(-1)))
            }
            if ui.page < last {
                s.text(w - 226, h - 61, 180, 37, 1, 0, "Next  →");
                ui.hits
                    .push(Hit(w - 370, h - 115, 370, 115, Action::Turn(1)))
            }
        }
    }
    fn act(&mut self, a: Action) -> i32 {
        let ui = &mut self.ui;
        let confirm = ui.confirm;
        ui.confirm = false;
        ui.error = false;
        let hist = ui.tab != 1;
        match a {
            Action::Edit => return 2,
            Action::Clear => {
                if confirm {
                    ui.error = !self.places.clear_history()
                } else {
                    ui.confirm = true
                }
            }
            Action::Turn(n) => ui.page = ui.page.saturating_add_signed(n as isize),
            Action::Tab(t) => {
                ui.tab = t;
                ui.page = 0
            }
            Action::TurnPins(n) => ui.pins_page = ui.pins_page.saturating_add_signed(n as isize),
            Action::TogglePin(i) => ui.error = !self.places.toggle_pin(i),
            Action::OpenPin(i) => {
                if let Some(entry) = self
                    .places
                    .bookmarks
                    .iter()
                    .filter(|entry| entry.pinned)
                    .nth(i)
                {
                    ui.url = CString::new(entry.url.as_str()).ok();
                    return 1;
                }
            }
            Action::Remove(i) => ui.error = !self.places.remove(hist, i),
            Action::Link(url) => {
                ui.url = CString::new(url).ok();
                return 1;
            }
            Action::Open(i) => {
                let list = if hist {
                    &self.places.history
                } else {
                    &self.places.bookmarks
                };
                if let Some(entry) = list.get(i) {
                    ui.url = CString::new(entry.url.as_str()).ok();
                    return 1;
                }
            }
        }
        0
    }
}
// The WebKit host owns one instance for the main loop. Strings are borrowed only
// for the call. The returned destination stays valid until the next action.
unsafe fn string<'a>(s: *const c_char) -> &'a str {
    if s.is_null() {
        ""
    } else {
        CStr::from_ptr(s).to_str().unwrap_or("")
    }
}
#[no_mangle]
pub unsafe extern "C" fn ks_open(path: *const c_char) -> *mut Browser {
    let mut places = Places::open(Path::new(string(path)));
    // kosurf.sh sets this when it could not open the saved profile.
    if std::env::var_os("KOSURF_TEMPORARY").is_some() {
        places.make_read_only();
    }
    Box::into_raw(Box::new(Browser {
        places,
        ui: State::default(),
    }))
}
#[no_mangle]
pub unsafe extern "C" fn ks_close(b: *mut Browser) {
    if !b.is_null() {
        drop(Box::from_raw(b))
    }
}
#[no_mangle]
pub unsafe extern "C" fn ks_place(
    b: &mut Browser,
    op: i32,
    url: *const c_char,
    title: *const c_char,
) -> i32 {
    let u = string(url);
    let t = string(title);
    (match op {
        1 => b.places.visit(u, t),
        2 => b.places.toggle(u, t),
        3 => places::allowed_url(u),
        _ => b.places.saved(u),
    }) as i32
}
#[no_mangle]
pub unsafe extern "C" fn ks_draw(b: &mut Browser, p: *mut u32, w: i32, h: i32, label: Label) {
    b.draw(Screen {
        pixels: p,
        w,
        h,
        label,
    });
}
#[no_mangle]
pub extern "C" fn ks_event(b: &mut Browser, x: i32, y: i32, turn: i32) -> i32 {
    if turn != 0 {
        return b.act(Action::Turn(turn));
    }
    if let Some(hit) =
        b.ui.hits
            .iter()
            .find(|Hit(l, t, w, h, _)| x >= *l && y >= *t && x < l + w && y < t + h)
    {
        return b.act(hit.4);
    }
    0
}
#[no_mangle]
pub extern "C" fn ks_destination(b: &Browser) -> *const c_char {
    b.ui.url.as_ref().map_or(std::ptr::null(), |s| s.as_ptr())
}
#[no_mangle]
pub extern "C" fn ks_reset(b: &mut Browser) {
    b.ui = State::default()
}

#[cfg(test)]
mod tests {
    use super::*;
    extern "C" fn label(x: i32, y: i32, _: i32, _: i32, _: i32, _: i32, _: *const c_char) {
        assert!(x >= 0 && y >= 0);
    }
    #[test]
    fn bookmarks_pin_and_home_pages_open_the_correct_destination() {
        let dir = std::env::temp_dir().join(format!("ks-pins-{}", std::process::id()));
        let mut b = Browser {
            places: Places::open(&dir),
            ui: State::default(),
        };
        let (w, h) = (1264, 1568);
        let mut pixels = vec![0u32; (w * h) as usize];
        let render =
            |b: &mut Browser, p: &mut Vec<u32>| unsafe { ks_draw(b, p.as_mut_ptr(), w, h, label) };
        for i in 0..4 {
            assert!(b.places.toggle(&format!("https://example.com/{i}"), "Test"));
        }
        render(&mut b, &mut pixels);
        assert_eq!(ks_event(&mut b, 110, 420, 0), 0);
        ks_event(&mut b, 520, 210, 0);
        render(&mut b, &mut pixels);
        for i in 0..4 {
            assert_eq!(ks_event(&mut b, w - 270, 460 + i * 148, 0), 0);
        }
        assert_eq!(ks_event(&mut b, w - 180, 326, 0), 1);
        assert_eq!(
            b.ui.url.as_ref().unwrap().as_bytes(),
            b"file:///opt/kosurf/demos.html"
        );
        ks_event(&mut b, 110, 210, 0);
        render(&mut b, &mut pixels);
        ks_event(&mut b, w - 150, 325, 0);
        render(&mut b, &mut pixels);
        assert_eq!(b.ui.pins_page, 1);
        assert_eq!(ks_event(&mut b, 110, 420, 0), 1);
        assert_eq!(
            b.ui.url.as_ref().unwrap().as_bytes(),
            b"https://example.com/0"
        );
        ks_event(&mut b, w - 430, 325, 0);
        assert_eq!(b.ui.pins_page, 0);
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn controls_and_pagination_in_both_rotations() {
        let dir = std::env::temp_dir().join(format!("ks-home-{}", std::process::id()));
        let mut b = Browser {
            places: Places::open(&dir),
            ui: State::default(),
        };
        for i in 0..15 {
            assert!(b.places.visit(&format!("https://example.com/{i}"), "Test"))
        }
        for (w, h) in [(1264, 1568), (1680, 1152)] {
            let mut pixels = vec![0u32; (w * h) as usize];
            let render = |b: &mut Browser, p: &mut Vec<u32>| unsafe {
                ks_draw(b, p.as_mut_ptr(), w, h, label)
            };
            ks_reset(&mut b);
            render(&mut b, &mut pixels);
            assert_eq!(ks_event(&mut b, 550, 65, 0), 2);
            assert_eq!(ks_event(&mut b, 200, 722, 0), 1);
            assert_eq!(
                b.ui.url.as_ref().unwrap().as_bytes(),
                b"https://example.com/14"
            );
            ks_event(&mut b, w - 280, 193, 0);
            assert_eq!(b.ui.tab, 2);
            render(&mut b, &mut pixels);
            ks_event(&mut b, 0, 0, 1);
            render(&mut b, &mut pixels);
            assert_eq!(b.ui.page, 1);
            ks_event(&mut b, w - 180, 319, 0);
            assert!(b.ui.confirm);
            assert_eq!(b.places.history.len(), 15);
        }
        drop(b);
        std::fs::remove_dir_all(dir).unwrap();
    }
}
