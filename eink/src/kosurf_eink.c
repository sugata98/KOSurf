/* libkosurf-eink: E Ink refreshes for the KOSurf browser, through FBInk.
 *
 * Copyright (C) 2026 Sugata Roy
 * SPDX-License-Identifier: GPL-3.0-or-later
 *
 * Implements include/kosurf_eink.h. The refresh policy (policy.c) decides
 * what to refresh and how; this file turns its decisions into FBInk calls.
 *
 * Environment (all optional):
 *   KOSURF_EINK_FAST, _QUALITY, _CLEAN, _FULL   waveform for each kind:
 *       AUTO, DU, DU4, A2, GL16, GL16_FAST, GC16, GC16_FAST, REAGL,
 *       GCC16, GLRC16
 *   KOSURF_EINK_FAST_DITHER    none (default) or ordered
 *   KOSURF_EINK_FULL_EVERY     periodic refresh count (0 disables count)
 *   KOSURF_EINK_FLASH_AREA     percent of panel triggering a settled flash
 *   KOSURF_EINK_FRAME_MS       fastest refresh interval while scrolling
 *   KOSURF_EINK_SETTLE_MS      quiet time before ghosting is cleaned
 *   KOSURF_EINK_DEBUG=1        log every refresh to stderr
 */
#include "kosurf_eink.h"

#include <errno.h>
#include <linux/fb.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <strings.h>
#include <sys/ioctl.h>

#include "fbink.h"
#include "policy.h"

#define KE_EXPORT __attribute__((visibility("default")))

typedef struct {
  int open;
  int fd;
  int debug;
  int color_panel;
  FBInkConfig cfg[4]; /* One per ke_kind. */
  ke_policy policy;
} ke_state;

static ke_state g;

static const struct {
  const char* name;
  WFM_MODE_INDEX_T mode;
} kWaveforms[] = {
    {"AUTO", WFM_AUTO},           {"DU", WFM_DU},
    {"DU4", WFM_DU4},             {"A2", WFM_A2},
    {"GL16", WFM_GL16},           {"GL16_FAST", WFM_GL16_FAST},
    {"GC16", WFM_GC16},           {"GC16_FAST", WFM_GC16_FAST},
    {"REAGL", WFM_REAGL},         {"GCC16", WFM_GCC16},
    {"GLRC16", WFM_GLRC16},
};

static const char* kKindNames[] = {"fast", "quality", "clean", "full"};

static WFM_MODE_INDEX_T waveform_from_env(const char* var,
                                          WFM_MODE_INDEX_T fallback) {
  const char* value = getenv(var);
  if (!value || !*value)
    return fallback;
  for (size_t i = 0; i < sizeof(kWaveforms) / sizeof(kWaveforms[0]); i++) {
    if (strcasecmp(value, kWaveforms[i].name) == 0)
      return kWaveforms[i].mode;
  }
  fprintf(stderr, "kosurf-eink: unknown waveform %s=%s, using default\n",
          var, value);
  return fallback;
}

static int int_from_env(const char* var, int fallback, int min, int max) {
  const char* value = getenv(var);
  if (!value || !*value)
    return fallback;
  char* end = NULL;
  long n = strtol(value, &end, 10);
  if (*end || n < min || n > max) {
    fprintf(stderr, "kosurf-eink: ignoring %s=%s\n", var, value);
    return fallback;
  }
  return (int)n;
}

static void emit(void* ctx, const ke_refresh* r) {
  ke_state* s = ctx;
  const FBInkConfig* cfg = &s->cfg[r->kind];
  int rv = fbink_refresh(s->fd, (uint32_t)r->rect.y, (uint32_t)r->rect.x,
                         (uint32_t)r->rect.w, (uint32_t)r->rect.h, cfg);
  if (s->debug || rv < 0) {
    fprintf(stderr, "kosurf-eink: %s %dx%d+%d+%d%s\n", kKindNames[r->kind],
            r->rect.w, r->rect.h, r->rect.x, r->rect.y,
            rv < 0 ? " failed" : "");
  }
}

KE_EXPORT int kosurf_eink_abi_version(void) {
  return KOSURF_EINK_ABI_VERSION;
}

KE_EXPORT int kosurf_eink_open(int fb_fd) {
  if (g.open)
    return 0;
  memset(&g, 0, sizeof(g));
  g.fd = fb_fd;
  g.debug = getenv("KOSURF_EINK_DEBUG") != NULL;

  /* The browser writes framebuffer pixels as the kernel lays them out, so
   * refresh in the same coordinates: no FBInk viewport shift. */
  FBInkConfig base;
  memset(&base, 0, sizeof(base));
  base.is_quiet = !g.debug;
  base.is_verbose = g.debug;
  base.no_viewport = true;
  int rv = fbink_init(fb_fd, &base);
  if (rv < 0) {
    fprintf(stderr, "kosurf-eink: fbink_init failed (%d)\n", rv);
    return rv;
  }

  FBInkState state;
  memset(&state, 0, sizeof(state));
  fbink_get_state(&base, &state);
  g.color_panel = state.has_color_panel;

  struct fb_var_screeninfo var;
  memset(&var, 0, sizeof(var));
  if (ioctl(fb_fd, FBIOGET_VSCREENINFO, &var) != 0)
    return -errno;

  for (int k = 0; k < 4; k++)
    g.cfg[k] = base;
  g.cfg[KE_FAST].wfm_mode = waveform_from_env("KOSURF_EINK_FAST", WFM_DU);
  g.cfg[KE_QUALITY].wfm_mode =
      waveform_from_env("KOSURF_EINK_QUALITY", WFM_AUTO);
  g.cfg[KE_CLEAN].wfm_mode = waveform_from_env("KOSURF_EINK_CLEAN", WFM_GC16);
  g.cfg[KE_FULL].wfm_mode = waveform_from_env(
      "KOSURF_EINK_FULL", g.color_panel ? WFM_GCC16 : WFM_GC16);
  g.cfg[KE_FULL].is_flashing = true;

  const char* dither = getenv("KOSURF_EINK_FAST_DITHER");
  if (dither && strcasecmp(dither, "ordered") == 0)
    g.cfg[KE_FAST].dithering_mode = HWD_ORDERED;

  ke_config config;
  ke_config_default(&config);
  config.flash_percent =
      int_from_env("KOSURF_EINK_FLASH_AREA", 0, 0, 100);
  config.full_every =
      int_from_env("KOSURF_EINK_FULL_EVERY", config.full_every, 0, 1000);
  config.frame_ms =
      int_from_env("KOSURF_EINK_FRAME_MS", config.frame_ms, 50, 2000);
  config.settle_ms =
      int_from_env("KOSURF_EINK_SETTLE_MS", config.settle_ms, 100, 10000);

  ke_policy_init(&g.policy, (int)var.xres, (int)var.yres, &config, emit, &g);
  g.open = 1;

  fprintf(stderr,
          "kosurf-eink: FBInk %s on %s (%ux%u, %s panel)\n", fbink_version(),
          state.device_name, var.xres, var.yres,
          g.color_panel ? "colour" : "greyscale");
  return 0;
}

KE_EXPORT void kosurf_eink_damage(int x, int y, int width, int height,
                                  long long now_ms) {
  if (!g.open)
    return;
  ke_rect r = {x, y, width, height};
  ke_policy_damage(&g.policy, r, now_ms);
}

KE_EXPORT void kosurf_eink_interaction(int active, long long now_ms) {
  if (g.open)
    ke_policy_interaction(&g.policy, active, now_ms);
}

KE_EXPORT void kosurf_eink_tick(long long now_ms) {
  if (g.open)
    ke_policy_tick(&g.policy, now_ms);
}

KE_EXPORT int kosurf_eink_next_ms(long long now_ms) {
  return g.open ? ke_policy_next_ms(&g.policy, now_ms) : -1;
}

KE_EXPORT void kosurf_eink_clean(int full) {
  if (g.open)
    ke_policy_clean(&g.policy, full, g.policy.last_emit_ms);
}

KE_EXPORT void kosurf_eink_close(void) {
  if (!g.open)
    return;
  /* The descriptor belongs to the browser; FBInk only releases its own
   * state here. */
  fbink_close(-1);
  g.open = 0;
}
