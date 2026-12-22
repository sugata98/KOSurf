/* KOSurf E Ink refresh interface.
 *
 * Copyright (C) 2026 Sugata Roy
 * SPDX-License-Identifier: GPL-3.0-or-later
 *
 * The browser's display layer loads libkosurf-eink.so at run time and calls
 * these functions. All rectangles are in framebuffer pixels (the panel's own
 * orientation), after the browser has written the pixels to /dev/fb0.
 *
 * The library owns the refresh policy: which waveform to use, when to merge
 * updates and when to clean ghosting. The browser only reports what changed
 * and when the user is touching the screen.
 */
#ifndef KOSURF_EINK_H_
#define KOSURF_EINK_H_

#ifdef __cplusplus
extern "C" {
#endif

/* Bumped when a function below changes meaning. */
#define KOSURF_EINK_ABI_VERSION 1

/* Returns KOSURF_EINK_ABI_VERSION of the loaded library. */
int kosurf_eink_abi_version(void);

/* Prepares the panel. fb_fd is an open descriptor for /dev/fb0.
 * Returns 0 on success, a negative errno value on failure. */
int kosurf_eink_open(int fb_fd);

/* Pixels in the rectangle changed. now_ms is a monotonic timestamp. */
void kosurf_eink_damage(int x, int y, int width, int height,
                        long long now_ms);

/* The user started (active = 1) or stopped (active = 0) touching or
 * scrolling. Lets the library use fast updates during interaction and clean
 * up afterwards. */
void kosurf_eink_interaction(int active, long long now_ms);

/* Flushes merged updates and runs deferred clean-ups. Hosts may call
 * periodically or schedule a one-shot timer with kosurf_eink_next_ms. */
void kosurf_eink_tick(long long now_ms);

/* Optional ABI 1 symbol. Returns milliseconds until the next tick is due,
 * 0 when due now or -1 when idle or closed. Requery after each policy call. */
int kosurf_eink_next_ms(long long now_ms);

/* Requests a clean refresh. full = 1 flashes the whole panel black and
 * white, full = 0 cleans the most recently changed area. */
void kosurf_eink_clean(int full);

/* Releases the panel. Safe to call more than once. */
void kosurf_eink_close(void);

#ifdef __cplusplus
}
#endif

#endif /* KOSURF_EINK_H_ */
