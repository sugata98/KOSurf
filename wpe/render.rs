// SPDX-License-Identifier: GPL-3.0-or-later
//! Native compositor. The frame producer may pad rows. The three KOSurf
//! buffers are tightly packed, in logical orientation, and never overlap.
use std::ops::Range;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Rect {
    pub x: usize,
    pub y: usize,
    pub right: usize,
    pub bottom: usize,
}
impl Rect {
    fn extend(&mut self, r: Self) {
        if self.bottom == 0 {
            *self = r;
            return;
        }
        self.x = self.x.min(r.x);
        self.right = self.right.max(r.right);
        self.y = self.y.min(r.y);
        self.bottom = self.bottom.max(r.bottom);
    }
}
pub struct Layout {
    pub w: usize,
    pub h: usize,
    pub top: usize,
    pub page_h: usize,
    pub ui_h: usize,
    pub picker: Option<Rect>,
    pub keyboard_top: usize,
}

// Reduce 16 pixels to a single difference word. No alignment requirement.
// ARMv7 on the Libra Colour supports NEON. Keep a portable reference path.
#[cfg(all(target_arch = "arm", kosurf_neon))]
#[inline(always)]
fn different(a: &[u32], b: &[u32]) -> bool {
    debug_assert!(a.len() >= 16 && b.len() >= 16);
    let diff: u32;
    unsafe {
        core::arch::asm!(
        ".fpu neon",
        "vld1.32 {{d0-d3}}, [{a}]!",
        "vld1.32 {{d4-d7}}, [{b}]!",
        "veor q0,q0,q2","veor q1,q1,q3",
        "vld1.32 {{d8-d11}}, [{a}]",
        "vld1.32 {{d12-d15}}, [{b}]",
        "veor q4,q4,q6","veor q5,q5,q7",
        "vorr q0,q0,q1","vorr q4,q4,q5","vorr q0,q0,q4",
        "vorr d0,d0,d1","vpmax.u32 d0,d0,d0","vmov.32 {diff},d0[0]",
        a=inout(reg) a.as_ptr()=>_, b=inout(reg) b.as_ptr()=>_, diff=lateout(reg) diff,
        out("q0") _,out("q1") _,out("q2") _,out("q3") _,out("q4") _,out("q5") _,out("q6") _,out("q7") _,
        options(readonly,nostack,preserves_flags)
        );
    }
    diff != 0
}
#[cfg(not(all(target_arch = "arm", kosurf_neon)))]
#[inline(always)]
fn different(a: &[u32], b: &[u32]) -> bool {
    a[..16] != b[..16]
}

fn span(a: &[u32], b: &[u32]) -> Range<usize> {
    let (mut l, mut r) = (0, a.len());
    while r - l >= 16 && !different(&a[l..], &b[l..]) {
        l += 16;
    }
    while r - l >= 16 && !different(&a[r - 16..], &b[r - 16..]) {
        r -= 16;
    }
    while l < r && a[l] == b[l] {
        l += 1;
    }
    while r > l && a[r - 1] == b[r - 1] {
        r -= 1;
    }
    l..r
}
#[inline]
fn over(ui: u32, page: u32) -> u32 {
    let alpha = ui >> 24;
    if alpha == 255 {
        return ui;
    }
    if alpha == 0 {
        return page;
    }
    let mut result = 0xff000000;
    for shift in [0, 8, 16] {
        let c = ((ui >> shift) & 255) + ((page >> shift) & 255) * (255 - alpha) / 255;
        result |= c.min(255) << shift;
    }
    result
}

// Horizontal runs on 64x32 tiles keep distant animations independent.
// Cap the number of physical updates for fragmented or full-page changes.
const TILE: usize = 64;
const MAX: usize = 8;
#[derive(Default)]
pub struct Damage {
    rects: [Rect; MAX],
    n: usize,
    pub pixels: usize,
}
impl Damage {
    pub fn rects(&self) -> &[Rect] {
        &self.rects[..self.n]
    }
    fn add(&mut self, r: Rect) {
        for prev in self.rects[..self.n].iter_mut().rev() {
            if prev.bottom + 24 >= r.y && prev.x <= r.right + 16 && r.x <= prev.right + 16 {
                prev.extend(r);
                return;
            }
        }
        if self.n == MAX {
            let mut all = r;
            for prev in self.rects() {
                all.extend(*prev)
            }
            self.n = 1;
            self.rects[0] = all;
        } else {
            self.rects[self.n] = r;
            self.n += 1;
        }
    }
}
pub struct Frame<'a> {
    pub data: &'a [u32],
    pub stride: usize,
    pub cols: usize,
    pub rows: usize,
}

pub fn compose(
    layout: &Layout,
    canvas: &mut [u32],
    page: &mut [u32],
    ui: &[u32],
    rows: Range<usize>,
    frame: Option<Frame>,
    asleep: bool,
) -> Damage {
    let mut damage = Damage::default();
    let w = layout.w;
    assert!(w > 0 && w <= 2048);
    let mut scratch = [0xffffffffu32; 2048];
    let mut tile_bits = 0u32;
    let mut bounds = [Rect::default(); 32];
    let mut start = rows.start;
    let end = rows.end.min(layout.h);
    while start < end {
        let stop = (start + 32).min(end);
        for y in start..stop {
            let py = y.wrapping_sub(layout.top);
            let mut range = 0..w;
            if let Some(f) = frame.as_ref() {
                if py >= f.rows || py >= layout.page_h {
                    continue;
                }
                let src = &f.data[py * f.stride..][..f.cols];
                let dst = &mut page[py * w..][..f.cols];
                range = span(dst, src);
                if range.is_empty() {
                    continue;
                }
                // Large scrolls are bandwidth bound. Sample the middle of a
                // broad span before overwriting the old row. When it changes
                // too, copy directly, avoiding tile comparisons and bookkeeping.
                // A false positive only expands the damage, never loses pixels.
                if !asleep
                    && y >= layout.ui_h
                    && y < layout.keyboard_top
                    && range.len() > w / 2
                    && range.len() >= 16
                {
                    let mid = (range.start + range.end) / 2;
                    if dst[mid - 8..mid + 8] != src[mid - 8..mid + 8] {
                        let area = range.clone();
                        dst[area.clone()].copy_from_slice(&src[area.clone()]);
                        canvas[y * w + area.start..y * w + area.end]
                            .copy_from_slice(&src[area.clone()]);
                        damage.add(Rect {
                            x: area.start,
                            y,
                            right: area.end,
                            bottom: y + 1,
                        });
                        damage.pixels += area.len();
                        continue;
                    }
                }
                dst[range.clone()].copy_from_slice(&src[range.clone()]);
            }
            if asleep || y >= layout.keyboard_top {
                continue;
            }
            let dst = &mut canvas[y * w..][..w];
            let p = if py < layout.page_h {
                Some(&page[py * w..][..w])
            } else {
                None
            };
            let source = if y < layout.ui_h {
                let clip = layout.picker.filter(|_| y >= 112);
                for x in range.clone() {
                    let bg = p.map_or(u32::MAX, |row| row[x]);
                    scratch[x] = if clip
                        .is_some_and(|r| y < r.y || y >= r.bottom || x < r.x || x >= r.right)
                    {
                        bg
                    } else {
                        over(ui[y * w + x], bg)
                    };
                }
                &scratch[..w]
            } else if let Some(row) = p {
                row
            } else {
                scratch[range.clone()].fill(u32::MAX);
                &scratch[..w]
            };
            // A fresh unobscured web frame has already been compared with the page.
            if frame.is_none() || y < layout.ui_h {
                let s = span(&dst[range.clone()], &source[range.clone()]);
                range = range.start + s.start..range.start + s.end;
            }
            if range.is_empty() {
                continue;
            }
            let mut x = range.start;
            while x < range.end {
                let tile = x / TILE;
                let next = ((tile + 1) * TILE).min(range.end);
                if x == range.start || next == range.end || dst[x..next] != source[x..next] {
                    dst[x..next].copy_from_slice(&source[x..next]);
                    tile_bits |= 1 << tile;
                    bounds[tile].extend(Rect {
                        x,
                        y,
                        right: next,
                        bottom: y + 1,
                    });
                    damage.pixels += next - x;
                }
                x = next;
            }
        }
        while tile_bits != 0 {
            let i = tile_bits.trailing_zeros() as usize;
            damage.add(std::mem::take(&mut bounds[i]));
            tile_bits &= tile_bits - 1;
        }
        start = stop;
    }
    damage
}

#[derive(Default)]
pub struct Pace {
    active: u8,
    quiet: u8,
}
impl Pace {
    pub fn delay(&mut self, pixels: usize, area: usize, touch: bool, hidden: bool) -> u32 {
        if hidden {
            self.active = 0;
            return 300;
        }
        if pixels == 0 {
            self.quiet = self.quiet.saturating_add(1);
            self.active = 0
        } else {
            self.quiet = 0;
            self.active = self.active.saturating_add(1)
        }
        if touch {
            return if pixels > area / 2 { 80 } else { 60 };
        }
        if self.quiet >= 3 {
            return 450;
        }
        if pixels > area / 2 {
            return 180;
        }
        if self.active >= 2 {
            return 125;
        }
        if pixels > 0 {
            150
        } else {
            300
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn all_tails() {
        for n in 1..100 {
            let a = vec![0; n];
            let mut b = a.clone();
            assert!(span(&a, &b).is_empty());
            for x in 0..n {
                b[x] = 1;
                assert_eq!(span(&a, &b), x..x + 1);
                b[x] = 0;
            }
        }
    }
    #[test]
    fn padded_and_sparse() {
        let l = Layout {
            w: 390,
            h: 97,
            top: 1,
            page_h: 96,
            ui_h: 1,
            picker: None,
            keyboard_top: 97,
        };
        let mut screen = vec![0; 390 * 97];
        let mut page = screen.clone();
        let ui = screen.clone();
        let mut f = vec![0; 400 * 96];
        f[2] = 1;
        f[380] = 2;
        f[394] = 3;
        let d = compose(
            &l,
            &mut screen,
            &mut page,
            &ui,
            1..97,
            Some(Frame {
                data: &f,
                stride: 400,
                cols: 390,
                rows: 96,
            }),
            false,
        );
        assert_eq!(d.rects().len(), 2);
        assert_eq!(page[2], 1);
        assert_eq!(screen[770], 2);
        assert_eq!(screen[784], 0);
    }
    #[test]
    fn pacing() {
        let mut p = Pace::default();
        assert_eq!(p.delay(1, 20, true, false), 60);
        assert_eq!(p.delay(1, 20, false, false), 125);
        for _ in 0..3 {
            p.delay(0, 20, false, false);
        }
        assert_eq!(p.delay(0, 20, false, false), 450);
        assert_eq!(p.delay(0, 20, true, true), 300);
    }
}

#[cfg(test)]
mod correctness {
    use super::*;

    #[test]
    fn random_frames_match_full_redraw_and_cover_all_damage() {
        let mut seed = 11u32;
        for (w, h) in [(19, 9), (1264, 75), (1680, 64)] {
            let mut screen = vec![0; w * h];
            let mut page = screen.clone();
            let mut source = vec![0; (w + 4) * h];
            let l = Layout {
                w,
                h,
                top: 0,
                page_h: h,
                ui_h: 0,
                picker: None,
                keyboard_top: h,
            };
            for step in 0..9 {
                let before = screen.clone();
                for p in &mut source {
                    seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
                    if step % 3 == 0 || seed % 317 == 0 {
                        *p = seed;
                    }
                }
                let d = compose(
                    &l,
                    &mut screen,
                    &mut page,
                    &[],
                    0..h,
                    Some(Frame {
                        data: &source,
                        stride: w + 4,
                        cols: w,
                        rows: h,
                    }),
                    false,
                );
                assert!(d.rects().len() <= 8);
                for y in 0..h {
                    assert_eq!(screen[y * w..][..w], source[y * (w + 4)..][..w]);
                    for x in 0..w {
                        if screen[y * w + x] != before[y * w + x] {
                            assert!(d
                                .rects()
                                .iter()
                                .any(|r| x >= r.x && x < r.right && y >= r.y && y < r.bottom));
                        }
                    }
                }
            }
        }
    }
    #[test]
    fn overlay_keyboard_and_sleep_are_independent_of_page_updates() {
        let mut l = Layout {
            w: 64,
            h: 6,
            top: 1,
            page_h: 5,
            ui_h: 2,
            picker: None,
            keyboard_top: 5,
        };
        let mut screen = vec![0; 384];
        let mut page = screen.clone();
        let mut ui = vec![0xff111111; 384];
        ui[64] = 0x80800000;
        let data = vec![0xff0000ff; 320];
        let frame = || {
            Some(Frame {
                data: &data,
                stride: 64,
                cols: 64,
                rows: 5,
            })
        };
        let d = compose(&l, &mut screen, &mut page, &ui, 1..6, frame(), true);
        assert_eq!(d.pixels, 0);
        assert!(screen.iter().all(|&p| p == 0));
        compose(&l, &mut screen, &mut page, &ui, 0..6, None, false);
        assert_eq!(screen[0], 0xff111111);
        assert_eq!(screen[64], 0xff80007f);
        assert_eq!(screen[130], data[0]);
        assert_eq!(screen[321], 0);
        l.keyboard_top = 6;
        l.ui_h = 1;
        compose(&l, &mut screen, &mut page, &ui, 0..6, None, false);
        assert_eq!(screen[64..], data);
    }
}
