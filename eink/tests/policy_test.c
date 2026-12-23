/* Tests for the KOSurf E Ink refresh policy.
 *
 * Copyright (C) 2026 Sugata Roy
 * SPDX-License-Identifier: GPL-3.0-or-later
 */
#include <stdio.h>
#include <stdlib.h>

#include "../src/policy.h"

#define W 1264
#define H 1680

static ke_refresh log_[512];
static int count;
static int failures;

static void record(void* ctx, const ke_refresh* r) {
  (void)ctx;
  if (count < 512)
    log_[count] = *r;
  count++;
}

#define CHECK(cond)                                              \
  do {                                                           \
    if (!(cond)) {                                               \
      fprintf(stderr, "%s:%d: %s\n", __FILE__, __LINE__, #cond); \
      failures++;                                                \
    }                                                            \
  } while (0)

static ke_policy fresh(int full_every) {
  ke_config c;
  ke_config_default(&c);
  c.full_every = full_every;
  ke_policy p;
  ke_policy_init(&p, W, H, &c, record, NULL);
  count = 0;
  return p;
}

static int count_kind(ke_kind kind) {
  int n = 0;
  for (int i = 0; i < count && i < 512; i++)
    n += log_[i].kind == kind;
  return n;
}

static void run_ticks(ke_policy* p, long long from, long long to) {
  for (long long t = from; t <= to; t += 100)
    ke_policy_tick(p, t);
}

static void lone_change_is_shown_at_once(void) {
  ke_policy p = fresh(0);
  ke_rect r = {100, 200, 50, 40};
  ke_policy_damage(&p, r, 10000);
  CHECK(count == 1);
  CHECK(log_[0].kind == KE_QUALITY);
  CHECK(log_[0].rect.x == 100 && log_[0].rect.w == 50);
  run_ticks(&p, 10100, 12000);
  CHECK(count == 1); /* Nothing ghosted, so nothing to clean. */
}

static void new_page_is_cleaned_at_once(void) {
  ke_policy p = fresh(0);
  ke_rect r = {0, 100, W, H - 100};
  ke_policy_damage(&p, r, 10000);
  CHECK(count == 1);
  CHECK(log_[0].kind == KE_CLEAN);
}

static void scrolling_is_fast_then_cleaned(void) {
  ke_policy p = fresh(0);
  ke_policy_interaction(&p, 1, 10000);
  for (long long t = 10000; t <= 11000; t += 16) {
    ke_rect r = {0, 120, W, H - 120};
    ke_policy_damage(&p, r, t);
    if (t % 100 < 16)
      ke_policy_tick(&p, t);
  }
  int fast = count_kind(KE_FAST);
  CHECK(fast >= 4 && fast <= 7); /* About one per 200 ms. */
  CHECK(count_kind(KE_QUALITY) == 0);
  CHECK(count_kind(KE_CLEAN) == 0); /* Not while the finger is down. */
  ke_policy_interaction(&p, 0, 11000);
  run_ticks(&p, 11100, 13000);
  CHECK(count_kind(KE_CLEAN) == 1);
  CHECK(log_[count - 1].kind == KE_CLEAN);
  CHECK(log_[count - 1].rect.y == 120 && log_[count - 1].rect.h == H - 120);
}

static void animation_is_rate_limited_and_cleaned(void) {
  ke_policy p = fresh(0);
  for (long long t = 10000; t <= 12000; t += 33) {
    ke_rect r = {300, 300, 200, 200};
    ke_policy_damage(&p, r, t);
    if (t % 100 < 33)
      ke_policy_tick(&p, t);
  }
  /* The first frame is shown properly, the rest fast at about 5 per s. */
  CHECK(log_[0].kind == KE_QUALITY);
  int fast = count_kind(KE_FAST);
  CHECK(fast >= 8 && fast <= 12);
  run_ticks(&p, 12100, 14000);
  CHECK(log_[count - 1].kind == KE_CLEAN);
  run_ticks(&p, 14100, 20000);
  CHECK(log_[count - 1].kind == KE_CLEAN); /* And only once. */
  CHECK(count_kind(KE_CLEAN) == 1);
}

static void flashes_after_enough_refreshes(void) {
  ke_policy p = fresh(3);
  for (int i = 0; i < 3; i++) {
    ke_rect r = {10, 10 + i * 100, 20, 20};
    ke_policy_damage(&p, r, 10000 + i * 5000);
  }
  CHECK(count == 3);
  CHECK(log_[0].kind == KE_QUALITY && log_[1].kind == KE_QUALITY);
  CHECK(log_[2].kind == KE_FULL);
  CHECK(log_[2].rect.w == W && log_[2].rect.h == H);
}

static void clean_requests(void) {
  ke_policy p = fresh(0);
  ke_policy_clean(&p, 1, 10000);
  CHECK(count == 1 && log_[0].kind == KE_FULL && log_[0].rect.w == W);
  ke_rect r = {40, 50, 60, 70};
  ke_policy_damage(&p, r, 20000);
  ke_policy_clean(&p, 0, 20100);
  CHECK(log_[count - 1].kind == KE_CLEAN);
  CHECK(log_[count - 1].rect.x == 40 && log_[count - 1].rect.h == 70);
}

static void off_panel_changes_are_clipped(void) {
  ke_policy p = fresh(0);
  ke_rect outside = {W + 10, 0, 50, 50};
  ke_policy_damage(&p, outside, 10000);
  CHECK(count == 0);
  ke_rect edge = {W - 10, H - 10, 50, 50};
  ke_policy_damage(&p, edge, 20000);
  CHECK(count == 1 && log_[0].rect.w == 10 && log_[0].rect.h == 10);
}

static void settled_page_flash(void) {
  ke_policy p = fresh(5);
  p.config.flash_percent = 45;
  ke_rect page = {0, 112, W, H - 112};
  ke_rect small = {64, 156, 150, 120};
  ke_policy_interaction(&p, 1, 10000);
  ke_policy_damage(&p, page, 10000);
  run_ticks(&p, 10100, 11100);
  CHECK(count_kind(KE_FULL) == 0);
  ke_policy_interaction(&p, 0, 11100);
  ke_policy_damage(&p, page, 11500);
  for (long long t = 11600; t < 12200; t += 100) {
    ke_policy_damage(&p, small, t);
    ke_policy_tick(&p, t);
  }
  CHECK(count_kind(KE_FULL) == 0);
  ke_policy_tick(&p, 12200);
  CHECK(count_kind(KE_FULL) == 1);
  CHECK(log_[count - 1].rect.w == W && log_[count - 1].rect.h == H);
  ke_policy_damage(&p, page, 12300);
  run_ticks(&p, 12400, 13900);
  CHECK(count_kind(KE_FULL) == 1);
  run_ticks(&p, 14000, 17000);
  CHECK(count_kind(KE_FULL) == 2);
  ke_policy_damage(&p, page, 19000);
  ke_policy_clean(&p, 1, 19100);
  run_ticks(&p, 19200, 24000);
  CHECK(count_kind(KE_FULL) == 3);
}

static void slow_motion_finishes_with_one_flash(void) {
  ke_policy p = fresh(5);
  p.config.flash_percent = 45;
  for (int i = 0; i < 6; ++i) {
    long long t = 10000 + i * 1000;
    ke_policy_damage(&p, (ke_rect){i * 150, 500, 145, 100}, t);
    run_ticks(&p, t + 100, t + 900);
    CHECK(count_kind(KE_FULL) == 0);
  }
  run_ticks(&p, 16000, 20000);
  CHECK(count_kind(KE_FULL) == 1);
}

static void two_pass_article_playback(void) {
  for (int h = 600; h <= H; h += H - 600) {
    ke_policy p = fresh(5);
    p.config.flash_percent = 75;
    p.config.settle_ms = 1600;
    for (int i = 0; i < 16; ++i) {
      long long t = 10000 + i * 800;
      ke_policy_damage(&p, (ke_rect){0, 0, W, h}, t);
      run_ticks(&p, t + 50, t + 799);
      CHECK(count_kind(KE_FULL) == 0);
    }
    run_ticks(&p, 22800, 28000);
    CHECK(count_kind(KE_FULL) == 1);
  }
}

static void next_tick_follows_damage_and_interaction(void) {
  ke_policy p = fresh(0);
  const ke_rect key = {20, 20, 100, 50};
  CHECK(ke_policy_next_ms(&p, 10000) == -1);
  ke_policy_damage(&p, key, 10000);
  CHECK(count_kind(KE_QUALITY) == 1);
  CHECK(ke_policy_next_ms(&p, 10000) == -1);
  ke_policy_interaction(&p, 1, 10010);
  CHECK(ke_policy_next_ms(&p, 10010) == -1);
  ke_policy_damage(&p, key, 10030);
  CHECK(ke_policy_next_ms(&p, 10030) == 170);
  CHECK(ke_policy_next_ms(&p, 10200) == 0);
  ke_policy_tick(&p, 10200);
  CHECK(count_kind(KE_FAST) == 1);
  CHECK(ke_policy_next_ms(&p, 10200) == -1);
  ke_policy_interaction(&p, 0, 10323);
  CHECK(ke_policy_next_ms(&p, 10323) == 250);
  ke_policy_tick(&p, 10573);
  CHECK(ke_policy_next_ms(&p, 10573) == 450);
  ke_policy_tick(&p, 11023);
  CHECK(count_kind(KE_CLEAN) == 1);
  CHECK(ke_policy_next_ms(&p, 11023) == -1);
}

static void next_tick_respects_flash_settle_and_cooldown(void) {
  ke_policy p = fresh(0);
  p.config.flash_percent = 45;
  const ke_rect page = {0, 0, W, H};
  ke_policy_clean(&p, 1, 10000);
  ke_policy_damage(&p, page, 10100);
  CHECK(ke_policy_next_ms(&p, 10100) == 1700);
  ke_policy_tick(&p, 11800);
  CHECK(count_kind(KE_FULL) == 2);
  CHECK(ke_policy_next_ms(&p, 11800) == -1);
  ke_policy_damage(&p, page, 14000);
  CHECK(ke_policy_next_ms(&p, 14000) == 700);
  ke_policy_clean(&p, 1, 14100);
  CHECK(ke_policy_next_ms(&p, 14100) == -1);
}

static void next_tick_schedules_periodic_flash_only_after_quiet(void) {
  ke_policy p = fresh(1);
  p.config.flash_percent = 45;
  const ke_rect key = {20, 20, 100, 50};
  ke_policy_damage(&p, key, 10000);
  CHECK(ke_policy_next_ms(&p, 10000) == 1400);
  ke_policy_interaction(&p, 1, 10100);
  CHECK(ke_policy_next_ms(&p, 12000) == -1);
  ke_policy_interaction(&p, 0, 12000);
  CHECK(ke_policy_next_ms(&p, 12000) == 250);
  ke_policy_tick(&p, 12250);
  CHECK(ke_policy_next_ms(&p, 12250) == 1150);
  ke_policy_tick(&p, 13400);
  CHECK(count_kind(KE_FULL) == 1);
  CHECK(ke_policy_next_ms(&p, 13400) == -1);
}

static void thin_updates_are_safe_for_fbink(void) {
  ke_policy p = fresh(0);
  ke_policy_interaction(&p, 1, 10000);
  ke_policy_damage(&p, (ke_rect){48, 1599, 1168, 1}, 10001);
  CHECK(count == 1 && log_[0].kind == KE_FAST);
  CHECK(log_[0].rect.y == 1599 && log_[0].rect.h == 2);
  p = fresh(0);
  ke_policy_damage(&p, (ke_rect){W-1, H-1, 8, 8}, 10000);
  CHECK(count == 1);
  CHECK(log_[0].rect.x == W-2 && log_[0].rect.w == 2);
  CHECK(log_[0].rect.y == H-2 && log_[0].rect.h == 2);
}

int main(void) {
  thin_updates_are_safe_for_fbink();
  next_tick_follows_damage_and_interaction();
  next_tick_respects_flash_settle_and_cooldown();
  next_tick_schedules_periodic_flash_only_after_quiet();
  two_pass_article_playback();
  settled_page_flash();
  slow_motion_finishes_with_one_flash();
  lone_change_is_shown_at_once();
  new_page_is_cleaned_at_once();
  scrolling_is_fast_then_cleaned();
  animation_is_rate_limited_and_cleaned();
  flashes_after_enough_refreshes();
  clean_requests();
  off_panel_changes_are_clipped();
  if (failures) {
    fprintf(stderr, "%d check(s) failed\n", failures);
    return 1;
  }
  printf("policy: all tests passed\n");
  return 0;
}
