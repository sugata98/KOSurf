/* Tests for the kosurf E Ink refresh policy.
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

int main(void) {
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
