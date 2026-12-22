/* KOSurf E Ink refresh policy.
 *
 * Copyright (C) 2026 Sugata Roy
 * SPDX-License-Identifier: GPL-3.0-or-later
 *
 * Decides how and when changed areas of the panel are refreshed. It knows
 * nothing about the panel driver: every decision is handed to an emit
 * callback as a rectangle and a refresh kind, so the policy can be tested
 * on any machine.
 *
 * In short:
 *  - A lone change (a click, a typed letter, a page that finished loading)
 *    is shown at once in quality mode.
 *  - Changes that keep coming (scrolling, animation, touch in progress) are
 *    merged and shown in fast mode, at most once per frame interval.
 *  - Once things go quiet, everything shown in fast mode gets one clean
 *    refresh, which removes ghosting.
 *  - After a number of refreshes the panel gets a full flash, which clears
 *    the ghosting the clean refreshes leave behind.
 */
#ifndef KOSURF_EINK_POLICY_H_
#define KOSURF_EINK_POLICY_H_

#ifdef __cplusplus
extern "C" {
#endif

typedef struct {
  int x, y, w, h;
} ke_rect;

typedef enum {
  KE_FAST = 0,    /* Low latency, some ghosting (DU-like). */
  KE_QUALITY = 1, /* Normal partial update (AUTO/GL16-like). */
  KE_CLEAN = 2,   /* Partial, high fidelity, removes ghosting (GC16). */
  KE_FULL = 3,    /* Flashing, high fidelity (GC16 + flash). */
} ke_kind;

typedef struct {
  ke_rect rect;
  ke_kind kind;
} ke_refresh;

typedef void (*ke_emit_fn)(void* ctx, const ke_refresh* refresh);

typedef struct {
  /* A change arriving within this long of the previous one is part of a
   * burst and is merged instead of shown at once. */
  int burst_gap_ms;
  /* While in a burst, refresh at most this often. */
  int frame_ms;
  /* Clean up fast-mode areas after this long without changes. */
  int settle_ms;
  /* Flash the whole panel after this many quality or clean refreshes
   * (0 = never flash on its own). */
  int full_every;
  /* A quality refresh covering at least this percentage of the panel
   * counts as a page change and is cleaned straight away. */
  int page_percent;
  /* Optional settled flash for large changes (0 disables). */
  int flash_percent;
} ke_config;

/* Defaults suited to a 7" Kaleido 3 panel. */
void ke_config_default(ke_config* config);

typedef struct {
  ke_config config;
  int panel_w, panel_h;
  ke_emit_fn emit;
  void* ctx;

  ke_rect pending;        /* Changed, not yet shown. */
  ke_rect ghosted;        /* Shown in fast mode, not yet cleaned. */
  ke_rect last;           /* Most recently shown area. */
  int interacting;
  int in_burst;
  long long last_damage_ms;
  long long last_emit_ms;
  int flash_pending;
  long long last_large_ms;
  long long last_flash_ms;
  int since_full;         /* Quality and clean refreshes since a flash. */
} ke_policy;

void ke_policy_init(ke_policy* p, int panel_w, int panel_h,
                    const ke_config* config, ke_emit_fn emit, void* ctx);

void ke_policy_damage(ke_policy* p, ke_rect rect, long long now_ms);
void ke_policy_interaction(ke_policy* p, int active, long long now_ms);
void ke_policy_tick(ke_policy* p, long long now_ms);
/* Milliseconds until the next tick is due. Returns -1 when idle. */
int ke_policy_next_ms(const ke_policy* p, long long now_ms);
/* full = 1: flash the whole panel. full = 0: clean the last shown area. */
void ke_policy_clean(ke_policy* p, int full, long long now_ms);

/* Rectangle helpers, exposed for tests. */
int ke_rect_empty(ke_rect r);
ke_rect ke_rect_union(ke_rect a, ke_rect b);
ke_rect ke_rect_clip(ke_rect r, int w, int h);

#ifdef __cplusplus
}
#endif

#endif /* KOSURF_EINK_POLICY_H_ */
