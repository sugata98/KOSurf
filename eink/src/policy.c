/* KOSurf E Ink refresh policy.
 *
 * Copyright (C) 2026 Sugata Roy
 * SPDX-License-Identifier: GPL-3.0-or-later
 */
#include "policy.h"

#include <limits.h>
#include <string.h>

static const ke_rect kEmpty = {0, 0, 0, 0};

int ke_rect_empty(ke_rect r) {
  return r.w <= 0 || r.h <= 0;
}

ke_rect ke_rect_union(ke_rect a, ke_rect b) {
  if (ke_rect_empty(a))
    return b;
  if (ke_rect_empty(b))
    return a;
  int x0 = a.x < b.x ? a.x : b.x;
  int y0 = a.y < b.y ? a.y : b.y;
  int x1 = a.x + a.w > b.x + b.w ? a.x + a.w : b.x + b.w;
  int y1 = a.y + a.h > b.y + b.h ? a.y + a.h : b.y + b.h;
  ke_rect r = {x0, y0, x1 - x0, y1 - y0};
  return r;
}

ke_rect ke_rect_clip(ke_rect r, int w, int h) {
  int x0 = r.x < 0 ? 0 : r.x;
  int y0 = r.y < 0 ? 0 : r.y;
  int x1 = r.x + r.w > w ? w : r.x + r.w;
  int y1 = r.y + r.h > h ? h : r.y + r.h;
  if (x1 <= x0 || y1 <= y0)
    return kEmpty;
  ke_rect c = {x0, y0, x1 - x0, y1 - y0};
  return c;
}

void ke_config_default(ke_config* config) {
  config->burst_gap_ms = 250;
  config->frame_ms = 200;
  config->settle_ms = 700;
  config->full_every = 24;
  config->page_percent = 60;
  config->flash_percent = 0;
}

void ke_policy_init(ke_policy* p, int panel_w, int panel_h,
                    const ke_config* config, ke_emit_fn emit, void* ctx) {
  memset(p, 0, sizeof(*p));
  if (config)
    p->config = *config;
  else
    ke_config_default(&p->config);
  p->panel_w = panel_w;
  p->panel_h = panel_h;
  p->emit = emit;
  p->ctx = ctx;
  p->last_damage_ms = -1000000;
  p->last_flash_ms = -1000000;
  p->last_emit_ms = -1000000;
}

static ke_rect whole(const ke_policy* p) {
  ke_rect r = {0, 0, p->panel_w, p->panel_h};
  return r;
}

static long long area(ke_rect r) {
  return ke_rect_empty(r) ? 0 : (long long)r.w * r.h;
}

static void emit(ke_policy* p, ke_rect rect, ke_kind kind, long long now) {
  rect = ke_rect_clip(rect, p->panel_w, p->panel_h);
  if (ke_rect_empty(rect))
    return;
  /* FBInk refuses single rows and columns. Include one adjacent pixel,
   * expanding inward at the bottom and right edges. */
  if (rect.w == 1 && p->panel_w > 1) {
    if (rect.x == p->panel_w - 1) rect.x--;
    rect.w = 2;
  }
  if (rect.h == 1 && p->panel_h > 1) {
    if (rect.y == p->panel_h - 1) rect.y--;
    rect.h = 2;
  }
  /* Count high-fidelity refreshes towards the next flash, and turn one into
   * a flash once enough have built up. */
  if (kind == KE_QUALITY || kind == KE_CLEAN) {
    p->since_full++;
    if (!p->config.flash_percent && p->config.full_every > 0 &&
        p->since_full >= p->config.full_every) {
      kind = KE_FULL;
      rect = whole(p);
    }
  }
  if (kind == KE_FULL) {
    p->since_full = 0;
    p->flash_pending = 0;
    p->last_flash_ms = now;
    p->ghosted = kEmpty;
  } else if (kind == KE_FAST) {
    p->ghosted = ke_rect_union(p->ghosted, rect);
  } else if (kind == KE_CLEAN) {
    /* A clean that covers the ghosted area clears it. */
    ke_rect u = ke_rect_union(rect, p->ghosted);
    if (u.x == rect.x && u.y == rect.y && u.w == rect.w && u.h == rect.h)
      p->ghosted = kEmpty;
  }
  ke_refresh r = {rect, kind};
  p->last = rect;
  p->last_emit_ms = now;
  p->emit(p->ctx, &r);
}

/* Shows pending changes in quality mode, cleaning straight away when the
 * change is big enough to be a new page. */
static void flush_quality(ke_policy* p, long long now) {
  ke_rect r = p->pending;
  p->pending = kEmpty;
  if (ke_rect_empty(r))
    return;
  long long percent = area(r) * 100 / (area(whole(p)) ? area(whole(p)) : 1);
  ke_kind kind = percent >= p->config.page_percent ? KE_CLEAN : KE_QUALITY;
  if (kind == KE_CLEAN)
    r = ke_rect_union(r, p->ghosted);
  emit(p, r, kind, now);
}

static void flush_fast(ke_policy* p, long long now) {
  ke_rect r = p->pending;
  p->pending = kEmpty;
  emit(p, r, KE_FAST, now);
}

void ke_policy_damage(ke_policy* p, ke_rect rect, long long now_ms) {
  rect = ke_rect_clip(rect, p->panel_w, p->panel_h);
  if (ke_rect_empty(rect))
    return;
  /* Track actual invalidations, not the bounding box of disjoint keys.
   * A small looping diagram must not keep deferring a page cleanup. */
  if (p->config.flash_percent > 0 &&
      area(rect) * 100 >= area(whole(p)) * p->config.flash_percent) {
    p->flash_pending = 1;
    p->last_large_ms = now_ms;
  }
  const long long gap = now_ms - p->last_damage_ms;
  p->last_damage_ms = now_ms;
  p->pending = ke_rect_union(p->pending, rect);

  if (p->interacting || p->in_burst || gap < p->config.burst_gap_ms) {
    /* Part of a stream of changes: merge, and show at the frame rate. */
    p->in_burst = 1;
    if (now_ms - p->last_emit_ms >= p->config.frame_ms)
      flush_fast(p, now_ms);
    return;
  }
  /* A lone change: show it now, properly. */
  flush_quality(p, now_ms);
}

void ke_policy_interaction(ke_policy* p, int active, long long now_ms) {
  p->interacting = active ? 1 : 0;
  if (active) {
    p->in_burst = 1;
  } else {
    if (p->flash_pending)
      p->last_large_ms = now_ms;
    /* Let the settle timer start from the moment the finger lifts. */
    p->last_damage_ms = now_ms;
  }
}

static long long later(long long a, long long b) {
  return a > b ? a : b;
}

static int earlier_delay(int current, long long remaining) {
  int delay = remaining <= 0 ? 0 : remaining > INT_MAX ? INT_MAX : (int)remaining;
  return current < 0 || delay < current ? delay : current;
}

static int flash_delay(const ke_policy* p, long long now_ms) {
  if (p->config.flash_percent <= 0 || p->interacting)
    return -1;

  const long long cooldown = 1800 - (now_ms - p->last_flash_ms);
  int delay = -1;
  if (p->flash_pending)
    delay = earlier_delay(delay, later(cooldown, p->config.settle_ms -
                                         (now_ms - p->last_large_ms)));
  if (p->config.full_every > 0 && p->since_full >= p->config.full_every)
    delay = earlier_delay(delay, later(cooldown, 1400 -
                                         (now_ms - p->last_damage_ms)));
  return delay;
}

int ke_policy_next_ms(const ke_policy* p, long long now_ms) {
  int delay = flash_delay(p, now_ms);
  const long long quiet = now_ms - p->last_damage_ms;

  if (!ke_rect_empty(p->pending)) {
    const long long frame = p->config.frame_ms - (now_ms - p->last_emit_ms);
    delay = earlier_delay(delay, p->in_burst ? frame : 0);
  } else if (!p->interacting && p->in_burst) {
    /* End the burst so a later isolated change can use quality mode. */
    delay = earlier_delay(delay, p->config.burst_gap_ms - quiet);
  }

  if (!p->flash_pending && !p->interacting && !p->in_burst &&
      !ke_rect_empty(p->ghosted))
    delay = earlier_delay(delay, p->config.settle_ms - quiet);
  return delay;
}

void ke_policy_tick(ke_policy* p, long long now_ms) {
  const long long quiet = now_ms - p->last_damage_ms;

  /* The framebuffer already contains the latest pixels. A full update
   * includes any queued partial, so don't submit both in the same tick. */
  if (flash_delay(p, now_ms) == 0) {
    ke_policy_clean(p, 1, now_ms);
    return;
  }
  if (!ke_rect_empty(p->pending)) {
    if (!p->in_burst) {
      flush_quality(p, now_ms);
    } else if (now_ms - p->last_emit_ms >= p->config.frame_ms) {
      /* The last changes of a burst: show them fast now; they are cleaned
       * with the rest once things settle. */
      flush_fast(p, now_ms);
    }
  }

  if (p->in_burst && !p->interacting && quiet >= p->config.burst_gap_ms &&
      ke_rect_empty(p->pending)) {
    p->in_burst = 0;
  }

  if (!p->flash_pending && !p->interacting && !p->in_burst &&
      quiet >= p->config.settle_ms &&
      !ke_rect_empty(p->ghosted)) {
    ke_rect r = p->ghosted;
    emit(p, r, KE_CLEAN, now_ms);
    p->ghosted = kEmpty;
  }
}

void ke_policy_clean(ke_policy* p, int full, long long now_ms) {
  if (full) {
    p->pending = kEmpty;
    emit(p, whole(p), KE_FULL, now_ms);
    return;
  }
  ke_rect r = ke_rect_union(p->last, p->ghosted);
  if (ke_rect_empty(r))
    r = whole(p);
  emit(p, r, KE_CLEAN, now_ms);
  p->ghosted = kEmpty;
}
