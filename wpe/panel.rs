// Framebuffer damage and Linux input decoding. The WebKit host owns device handles
// and dispatches the resulting events to WPE and FBInk.

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Damage {
    x: i32,
    y: i32,
    w: i32,
    h: i32,
}

#[no_mangle]
pub unsafe extern "C" fn kosurf_panel_present(
    canvas: *const u32,
    fb: *mut u32,
    stride: usize,
    pw: i32,
    ph: i32,
    rotation: i32,
    rect: Damage,
    damage: &mut Damage,
) -> i32 {
    let (lw, lh) = match rotation {
        90 | 270 => (ph, pw),
        _ => (pw, ph),
    };
    let x = rect.x.max(0);
    let y = rect.y.max(0);
    let right = rect.x.saturating_add(rect.w).min(lw);
    let bottom = rect.y.saturating_add(rect.h).min(lh);
    if right <= x || bottom <= y || stride < pw as usize || canvas.is_null() || fb.is_null() {
        return 0;
    }

    let (w, h) = (right - x, bottom - y);
    *damage = match rotation {
        90 => Damage {
            x: pw - bottom,
            y: x,
            w: h,
            h: w,
        },
        180 => Damage {
            x: pw - right,
            y: ph - bottom,
            w,
            h,
        },
        270 => Damage {
            x: y,
            y: ph - right,
            w: h,
            h: w,
        },
        _ => Damage { x, y, w, h },
    };

    if std::ptr::eq(canvas, fb) {
        return 1;
    }

    // The WebKit host supplies a contiguous canvas and a separate mapped
    // framebuffer. The mapping only needs to include the last visible pixel.
    let (lw, pw, ph) = (lw as usize, pw as usize, ph as usize);
    let src = unsafe { std::slice::from_raw_parts(canvas, lw * lh as usize) };
    let dst = unsafe { std::slice::from_raw_parts_mut(fb, (ph - 1) * stride + pw) };
    let (x, y, right, bottom) = (x as usize, y as usize, right as usize, bottom as usize);
    match rotation {
        90 | 270 => {
            // Keep a 16x16 source block hot while transposing it. Clip the last
            // tile in both directions so narrow E Ink updates stay narrow.
            for ty in (y..bottom).step_by(16) {
                let end = (ty + 16).min(bottom);
                for tx in (x..right).step_by(16) {
                    for lx in tx..(tx + 16).min(right) {
                        let dy = if rotation == 90 { lx } else { ph - 1 - lx };
                        let row = &mut dst[dy * stride..][..pw];
                        for ly in ty..end {
                            let dx = if rotation == 90 { pw - 1 - ly } else { ly };
                            row[dx] = src[ly * lw + lx];
                        }
                    }
                }
            }
        }
        180 => {
            for ly in y..bottom {
                let row = &mut dst[(ph - 1 - ly) * stride..][pw - right..pw - x];
                let pixels = &src[ly * lw..][x..right];
                for (dest, pixel) in row.iter_mut().zip(pixels.iter().rev()) {
                    *dest = *pixel;
                }
            }
        }
        _ => {
            for ly in y..bottom {
                dst[ly * stride..][x..right].copy_from_slice(&src[ly * lw..][x..right]);
            }
        }
    }
    1
}

// Linux's input-event-codes.h assigns these values across architectures.
const EV_SYN: u16 = 0;
const EV_KEY: u16 = 1;
const EV_ABS: u16 = 3;
const EV_MSC: u16 = 4;
const SYN_REPORT: u16 = 0;
const MSC_RAW: u16 = 3;
const ABS_MT_SLOT: u16 = 47;
const ABS_MT_POSITION_X: u16 = 53;
const ABS_MT_POSITION_Y: u16 = 54;
const ABS_MT_TRACKING_ID: u16 = 57;
const BTN_TOUCH: u16 = 330;
const KEY_PAGEUP: u16 = 104;
const KEY_PAGEDOWN: u16 = 109;
const KEY_F23: u16 = 193;
const KEY_F24: u16 = 194;

#[repr(C)]
#[derive(Default)]
pub struct TouchState {
    slot: i32,
    down: i32,
    was_down: i32,
    raw_x: i32,
    raw_y: i32,
}

#[repr(C)]
pub struct TouchCalibration {
    min_x: i32,
    min_y: i32,
    width: i32,
    height: i32,
    swap_xy: i32,
    mirror_x: i32,
    mirror_y: i32,
}

#[repr(C)]
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Point {
    x: i32,
    y: i32,
}

fn map_touch(state: &TouchState, cal: &TouchCalibration, pw: i32, ph: i32, rotation: i32) -> Point {
    let mut x = f64::from(state.raw_x) - f64::from(cal.min_x);
    let mut y = f64::from(state.raw_y) - f64::from(cal.min_y);
    let mut w = f64::from(cal.width.max(1));
    let mut h = f64::from(cal.height.max(1));
    if cal.swap_xy != 0 {
        std::mem::swap(&mut x, &mut y);
        std::mem::swap(&mut w, &mut h);
    }
    if cal.mirror_x != 0 {
        x = w - 1.0 - x;
    }
    if cal.mirror_y != 0 {
        y = h - 1.0 - y;
    }
    let px = (x * f64::from(pw) / w) as i32;
    let py = (y * f64::from(ph) / h) as i32;
    let reverse_x = (pw - 1).saturating_sub(px);
    let reverse_y = (ph - 1).saturating_sub(py);
    match rotation {
        90 => Point {
            x: py,
            y: reverse_x,
        },
        180 => Point {
            x: reverse_x,
            y: reverse_y,
        },
        270 => Point {
            x: reverse_y,
            y: px,
        },
        _ => Point { x: px, y: py },
    }
}

#[no_mangle]
pub extern "C" fn kosurf_panel_touch(
    state: &mut TouchState,
    cal: &TouchCalibration,
    kind: u16,
    code: u16,
    value: i32,
    asleep: i32,
    pw: i32,
    ph: i32,
    rotation: i32,
    point: &mut Point,
) -> i32 {
    match (kind, code) {
        (EV_ABS, ABS_MT_SLOT) => state.slot = value,
        (EV_ABS, ABS_MT_TRACKING_ID) if state.slot == 0 => state.down = i32::from(value >= 0),
        (EV_ABS, ABS_MT_POSITION_X) if state.slot == 0 => state.raw_x = value,
        (EV_ABS, ABS_MT_POSITION_Y) if state.slot == 0 => state.raw_y = value,
        (EV_KEY, BTN_TOUCH) => state.down = i32::from(value != 0),
        (EV_SYN, SYN_REPORT) if asleep != 0 => state.was_down = 0,
        (EV_SYN, SYN_REPORT) => {
            let action = match (state.was_down, state.down) {
                (0, 1) => 1,
                (1, 1) => 2,
                (1, 0) => 3,
                _ => 0,
            };
            state.was_down = state.down;
            if action != 0 {
                *point = map_touch(state, cal, pw, ph, rotation);
            }
            return action;
        }
        _ => {}
    }
    0
}

#[no_mangle]
pub extern "C" fn kosurf_panel_button(kind: u16, code: u16, value: i32, asleep: i32) -> i32 {
    if kind == EV_MSC && code == MSC_RAW {
        return 4;
    }
    if kind != EV_KEY || value != 1 || asleep != 0 {
        return 0;
    }
    match code {
        KEY_PAGEDOWN | KEY_F24 => 1,
        KEY_PAGEUP | KEY_F23 => -1,
        _ => 2, // The host still records interaction for other key presses.
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn copies_clipped_region_with_padded_rows_in_every_rotation() {
        for (rotation, expected, pixels) in [
            (
                0,
                Damage {
                    x: 0,
                    y: 0,
                    w: 2,
                    h: 2,
                },
                [1, 2, 0, 0, 4, 5, 0, 0],
            ),
            (
                90,
                Damage {
                    x: 1,
                    y: 0,
                    w: 2,
                    h: 2,
                },
                [0, 3, 1, 0, 0, 4, 2, 0],
            ),
            (
                180,
                Damage {
                    x: 1,
                    y: 0,
                    w: 2,
                    h: 2,
                },
                [0, 5, 4, 0, 0, 2, 1, 0],
            ),
            (
                270,
                Damage {
                    x: 0,
                    y: 0,
                    w: 2,
                    h: 2,
                },
                [2, 4, 0, 0, 1, 3, 0, 0],
            ),
        ] {
            let src = [1, 2, 3, 4, 5, 6];
            let mut dst = [0; 8];
            let mut damage = expected;
            let rect = Damage {
                x: -1,
                y: 0,
                w: 3,
                h: 2,
            };
            assert_eq!(
                unsafe {
                    kosurf_panel_present(
                        src.as_ptr(),
                        dst.as_mut_ptr(),
                        4,
                        3,
                        2,
                        rotation,
                        rect,
                        &mut damage,
                    )
                },
                1
            );
            assert_eq!(damage, expected);
            assert_eq!(dst, pixels);
        }
    }

    #[test]
    fn shared_unrotated_canvas_reports_damage_without_copying() {
        let mut pixels = [0; 6];
        let ptr = pixels.as_mut_ptr();
        let rect = Damage {
            x: 2,
            y: 1,
            w: 8,
            h: 9,
        };
        let mut damage = rect;
        assert_eq!(
            unsafe { kosurf_panel_present(ptr, ptr, 3, 3, 2, 0, rect, &mut damage) },
            1
        );
        assert_eq!(
            damage,
            Damage {
                x: 2,
                y: 1,
                w: 1,
                h: 1
            }
        );
        let empty = Damage { x: 3, ..rect };
        assert_eq!(
            unsafe { kosurf_panel_present(ptr, ptr, 3, 3, 2, 0, empty, &mut damage) },
            0
        );
    }

    #[test]
    fn only_slot_zero_moves_the_pointer_and_sleep_resets_dispatch() {
        let mut state = TouchState::default();
        let cal = TouchCalibration {
            min_x: 10,
            min_y: 20,
            width: 100,
            height: 200,
            swap_xy: 1,
            mirror_x: 1,
            mirror_y: 0,
        };
        let mut point = Point::default();
        let mut event = |kind, code, value, asleep| {
            let action = kosurf_panel_touch(
                &mut state, &cal, kind, code, value, asleep, 200, 100, 90, &mut point,
            );
            (action, point.x, point.y)
        };
        event(EV_ABS, ABS_MT_TRACKING_ID, 17, 0);
        event(EV_ABS, ABS_MT_POSITION_X, 30, 0);
        event(EV_ABS, ABS_MT_POSITION_Y, 80, 0);
        assert_eq!(event(EV_SYN, SYN_REPORT, 0, 0), (1, 20, 60));
        event(EV_ABS, ABS_MT_SLOT, 1, 0);
        event(EV_ABS, ABS_MT_POSITION_Y, 140, 0);
        assert_eq!(event(EV_SYN, SYN_REPORT, 0, 0), (2, 20, 60));
        assert_eq!(event(EV_SYN, SYN_REPORT, 0, 1).0, 0);
        assert_eq!(event(EV_SYN, SYN_REPORT, 0, 0), (1, 20, 60));
        event(EV_KEY, BTN_TOUCH, 0, 0);
        assert_eq!(event(EV_SYN, SYN_REPORT, 0, 0), (3, 20, 60));
    }

    #[test]
    fn classifies_page_turns_and_sensor_reports() {
        assert_eq!(kosurf_panel_button(EV_KEY, KEY_F24, 1, 0), 1);
        assert_eq!(kosurf_panel_button(EV_KEY, KEY_PAGEUP, 1, 0), -1);
        assert_eq!(kosurf_panel_button(EV_KEY, 116, 1, 0), 2);
        assert_eq!(kosurf_panel_button(EV_KEY, KEY_PAGEDOWN, 2, 0), 0);
        assert_eq!(kosurf_panel_button(EV_KEY, KEY_F23, 1, 1), 0);
        assert_eq!(kosurf_panel_button(EV_MSC, MSC_RAW, 0, 1), 4);
    }
}
