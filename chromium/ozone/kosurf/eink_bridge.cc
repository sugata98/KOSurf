// Copyright (C) 2026 Sugata Roy
// SPDX-License-Identifier: GPL-3.0-or-later

#include "ui/ozone/platform/kosurf/eink_bridge.h"

#include <dlfcn.h>

#include <cstdlib>
#include <memory>

#include "base/functional/bind.h"
#include "base/logging.h"
#include "base/memory/raw_ptr_exclusion.h"
#include "base/no_destructor.h"

namespace kosurf {

namespace {

constexpr int kExpectedAbi = 1;
constexpr base::TimeDelta kTickInterval = base::Milliseconds(100);
// Keep ticking this long after the last update so deferred clean-ups run.
constexpr base::TimeDelta kTickLinger = base::Seconds(6);
// A settled flash waits for this long without new pixels, and never longer
// than kSettleLimit, in case the page keeps animating. Pixels that still
// arrive within kSettleFollow of the flash (a toolbar or page that redraws
// late) get one more flash.
constexpr base::TimeDelta kSettleQuiet = base::Milliseconds(500);
constexpr base::TimeDelta kSettleLimit = base::Seconds(5);
constexpr base::TimeDelta kSettleFollow = base::Milliseconds(2500);
constexpr int kMaxSettledFlashes = 2;

}  // namespace

struct EinkBridge::Api {
  // The dlopen() handle: owned by the dynamic loader, not by this code.
  RAW_PTR_EXCLUSION void* handle = nullptr;
  int (*abi_version)() = nullptr;
  int (*open)(int) = nullptr;
  void (*damage)(int, int, int, int, long long) = nullptr;
  void (*interaction)(int, long long) = nullptr;
  void (*tick)(long long) = nullptr;
  void (*clean)(int) = nullptr;
  void (*close)() = nullptr;
};

EinkBridge& EinkBridge::Get() {
  static base::NoDestructor<EinkBridge> bridge;
  return *bridge;
}

EinkBridge::EinkBridge() = default;
EinkBridge::~EinkBridge() = default;

long long EinkBridge::NowMs() {
  return (base::TimeTicks::Now() - base::TimeTicks()).InMilliseconds();
}

bool EinkBridge::Open(int fb_fd) {
  if (api_)
    return true;

  const char* path = getenv("KOSURF_EINK_LIB");
  if (!path || !*path)
    path = "libkosurf-eink.so";
  void* handle = dlopen(path, RTLD_NOW | RTLD_LOCAL);
  if (!handle) {
    LOG(WARNING) << "KOSurf: E Ink library not loaded (" << dlerror()
                 << "); the panel will not refresh.";
    return false;
  }

  auto api = std::make_unique<Api>();
  api->handle = handle;
  auto bind = [handle](const char* name) { return dlsym(handle, name); };
  api->abi_version =
      reinterpret_cast<int (*)()>(bind("kosurf_eink_abi_version"));
  api->open = reinterpret_cast<int (*)(int)>(bind("kosurf_eink_open"));
  api->damage = reinterpret_cast<void (*)(int, int, int, int, long long)>(
      bind("kosurf_eink_damage"));
  api->interaction = reinterpret_cast<void (*)(int, long long)>(
      bind("kosurf_eink_interaction"));
  api->tick = reinterpret_cast<void (*)(long long)>(bind("kosurf_eink_tick"));
  api->clean = reinterpret_cast<void (*)(int)>(bind("kosurf_eink_clean"));
  api->close = reinterpret_cast<void (*)()>(bind("kosurf_eink_close"));

  if (!api->abi_version || !api->open || !api->damage || !api->interaction ||
      !api->tick || !api->clean || !api->close) {
    LOG(ERROR) << "KOSurf: " << path << " is missing E Ink functions.";
    dlclose(handle);
    return false;
  }
  if (api->abi_version() != kExpectedAbi) {
    LOG(ERROR) << "KOSurf: " << path << " has E Ink ABI "
               << api->abi_version() << ", expected " << kExpectedAbi << ".";
    dlclose(handle);
    return false;
  }
  int result = api->open(fb_fd);
  if (result != 0) {
    LOG(ERROR) << "KOSurf: E Ink library could not open the panel (" << result
               << ").";
    dlclose(handle);
    return false;
  }

  api_ = std::move(api);
  {
    base::AutoLock hold(lock_);
    task_runner_ = base::SequencedTaskRunner::GetCurrentDefault();
  }
  return true;
}

void EinkBridge::Close() {
  {
    base::AutoLock hold(lock_);
    task_runner_ = nullptr;
  }
  tick_timer_.Stop();
  if (!api_)
    return;
  api_->close();
  dlclose(api_->handle);
  api_.reset();
}

void EinkBridge::Damage(const gfx::Rect& panel_rect) {
  if (!api_ || panel_rect.IsEmpty())
    return;
  api_->damage(panel_rect.x(), panel_rect.y(), panel_rect.width(),
               panel_rect.height(), NowMs());
  last_damage_ = base::TimeTicks::Now();
  damaged_since_request_ = true;
  KeepTicking();
}

bool EinkBridge::PostIfNeeded(base::OnceClosure task) {
  scoped_refptr<base::SequencedTaskRunner> runner;
  {
    base::AutoLock hold(lock_);
    runner = task_runner_;
  }
  if (!runner)
    return true;  // Not open: drop the call.
  if (runner->RunsTasksInCurrentSequence())
    return false;  // Caller runs it directly.
  runner->PostTask(FROM_HERE, std::move(task));
  return true;
}

void EinkBridge::Interaction(bool active) {
  if (PostIfNeeded(base::BindOnce(&EinkBridge::InteractionOnSequence,
                                  base::Unretained(this), active))) {
    return;
  }
  InteractionOnSequence(active);
}

void EinkBridge::InteractionOnSequence(bool active) {
  if (!api_)
    return;
  api_->interaction(active ? 1 : 0, NowMs());
  KeepTicking();
}

void EinkBridge::Clean(bool full) {
  if (PostIfNeeded(base::BindOnce(&EinkBridge::CleanOnSequence,
                                  base::Unretained(this), full))) {
    return;
  }
  CleanOnSequence(full);
}

void EinkBridge::CleanOnSequence(bool full) {
  if (!api_)
    return;
  api_->clean(full ? 1 : 0);
}

void EinkBridge::CleanWhenSettled() {
  if (PostIfNeeded(base::BindOnce(&EinkBridge::CleanWhenSettledOnSequence,
                                  base::Unretained(this)))) {
    return;
  }
  CleanWhenSettledOnSequence();
}

void EinkBridge::CleanWhenSettledOnSequence() {
  if (!api_)
    return;
  flash_after_settle_ = true;
  damaged_since_request_ = false;
  settled_flashes_ = 0;
  flash_requested_ = base::TimeTicks::Now();
  KeepTicking();
}

void EinkBridge::KeepTicking() {
  last_activity_ = base::TimeTicks::Now();
  if (!tick_timer_.IsRunning()) {
    tick_timer_.Start(FROM_HERE, kTickInterval,
                      base::BindRepeating(&EinkBridge::Tick,
                                          base::Unretained(this)));
  }
}

void EinkBridge::Tick() {
  if (!api_) {
    tick_timer_.Stop();
    return;
  }
  const base::TimeTicks now = base::TimeTicks::Now();
  if (flash_after_settle_) {
    const bool settled =
        damaged_since_request_ && now - last_damage_ >= kSettleQuiet;
    if (settled ||
        (settled_flashes_ == 0 && now - flash_requested_ >= kSettleLimit)) {
      api_->clean(1);
      LOG(INFO) << "KOSurf: settled flash";
      // Watch a little longer for late redraws, from this flash.
      ++settled_flashes_;
      damaged_since_request_ = false;
      flash_requested_ = now;
    }
    if (settled_flashes_ >= kMaxSettledFlashes ||
        (settled_flashes_ > 0 &&
         ((!damaged_since_request_ &&
           now - flash_requested_ >= kSettleFollow) ||
          now - flash_requested_ >= kSettleLimit))) {
      flash_after_settle_ = false;
    }
    last_activity_ = now;  // Keep ticking until it is done.
  }
  api_->tick(NowMs());
  if (now - last_activity_ > kTickLinger)
    tick_timer_.Stop();
}

}  // namespace kosurf
