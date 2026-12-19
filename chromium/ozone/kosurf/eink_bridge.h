// Copyright (C) 2026 Sugata Roy
// SPDX-License-Identifier: GPL-3.0-or-later
//
// Loads libkosurf-eink.so (see eink/include/kosurf_eink.h) at run time and
// forwards display updates to it. Every call into the library happens on the
// sequence that opened it (the compositor thread); calls from other threads
// are posted there. Without the library the browser still draws to the
// framebuffer, but an E Ink panel will not refresh.

#ifndef UI_OZONE_PLATFORM_KOSURF_EINK_BRIDGE_H_
#define UI_OZONE_PLATFORM_KOSURF_EINK_BRIDGE_H_

#include <memory>

#include "base/memory/scoped_refptr.h"
#include "base/no_destructor.h"
#include "base/synchronization/lock.h"
#include "base/task/sequenced_task_runner.h"
#include "base/time/time.h"
#include "base/timer/timer.h"
#include "ui/gfx/geometry/rect.h"

namespace kosurf {

class EinkBridge {
 public:
  static EinkBridge& Get();

  EinkBridge(const EinkBridge&) = delete;
  EinkBridge& operator=(const EinkBridge&) = delete;

  // Loads the library and opens the panel. Call on the compositor sequence.
  // Returns false if no library could be used.
  bool Open(int fb_fd);
  void Close();

  // Compositor sequence only.
  void Damage(const gfx::Rect& panel_rect);

  // Any thread.
  void Interaction(bool active);
  void Clean(bool full);
  // Flashes the whole panel once the next redraw has landed and the screen
  // has gone quiet, such as after the screen turns.
  void CleanWhenSettled();

 private:
  friend class base::NoDestructor<EinkBridge>;

  struct Api;

  EinkBridge();
  ~EinkBridge();

  void InteractionOnSequence(bool active);
  void CleanOnSequence(bool full);
  void CleanWhenSettledOnSequence();
  void KeepTicking();
  void Tick();
  bool PostIfNeeded(base::OnceClosure task);

  static long long NowMs();

  std::unique_ptr<Api> api_;

  base::Lock lock_;
  scoped_refptr<base::SequencedTaskRunner> task_runner_;  // Guarded by lock_.

  base::RepeatingTimer tick_timer_;
  base::TimeTicks last_activity_;

  // CleanWhenSettled(): when it was asked for, and whether a redraw has
  // arrived since.
  bool flash_after_settle_ = false;
  bool damaged_since_request_ = false;
  int settled_flashes_ = 0;
  base::TimeTicks flash_requested_;
  base::TimeTicks last_damage_;
};

}  // namespace kosurf

#endif  // UI_OZONE_PLATFORM_KOSURF_EINK_BRIDGE_H_
