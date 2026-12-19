// Copyright (C) 2026 Sugata Roy
// SPDX-License-Identifier: GPL-3.0-or-later
//
// Watches input before pages see it: the Kobo's page buttons (and Page Up /
// Page Down) turn the page, and in full screen a tap along the top edge
// brings the toolbar back. Run with --kosurf-log-keys to log key codes.

#ifndef KOSURF_SHELL_PAGE_KEYS_H_
#define KOSURF_SHELL_PAGE_KEYS_H_

#include "base/memory/raw_ptr.h"
#include "ui/events/event_handler.h"

namespace aura {
class Window;
}

namespace kosurf {

class PageKeys : public ui::EventHandler {
 public:
  class Delegate {
   public:
    // direction: +1 next page, -1 previous page.
    virtual void TurnPage(int direction) = 0;
    virtual bool IsFullscreen() const = 0;
    virtual void ExitFullscreen() = 0;
    // A scroll by touch has ended (or become a fling).
    virtual void OnPageScrolled() = 0;
    // The power button: hand the device back so it can sleep.
    virtual void OnPowerKey() = 0;

   protected:
    virtual ~Delegate() = default;
  };

  PageKeys(aura::Window* root, Delegate* delegate);
  PageKeys(const PageKeys&) = delete;
  PageKeys& operator=(const PageKeys&) = delete;
  ~PageKeys() override;

  // ui::EventHandler:
  void OnKeyEvent(ui::KeyEvent* event) override;
  void OnGestureEvent(ui::GestureEvent* event) override;

 private:
  raw_ptr<aura::Window> root_;
  raw_ptr<Delegate> delegate_;
  bool log_keys_;
};

}  // namespace kosurf

#endif  // KOSURF_SHELL_PAGE_KEYS_H_
