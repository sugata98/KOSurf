// Copyright (C) 2026 Sugata Roy
// SPDX-License-Identifier: GPL-3.0-or-later

#include "kosurf/shell/page_keys.h"

#include "base/command_line.h"
#include "base/logging.h"
#include "ui/aura/window.h"
#include "ui/events/event.h"
#include "ui/events/keycodes/keyboard_codes.h"

namespace kosurf {

namespace {

// The top part of the screen that brings the toolbar back in full screen.
constexpr float kTopEdge = 0.15f;

int Direction(ui::KeyboardCode code) {
  switch (code) {
    case ui::VKEY_NEXT:  // Page Down
    case ui::VKEY_F24:   // Kobo page-forward button
      return 1;
    case ui::VKEY_PRIOR:  // Page Up
    case ui::VKEY_F23:    // Kobo page-back button
      return -1;
    default:
      return 0;
  }
}

}  // namespace

PageKeys::PageKeys(aura::Window* root, Delegate* delegate)
    : root_(root),
      delegate_(delegate),
      log_keys_(base::CommandLine::ForCurrentProcess()->HasSwitch(
          "kosurf-log-keys")) {
  root_->AddPreTargetHandler(this);
}

PageKeys::~PageKeys() {
  root_->RemovePreTargetHandler(this);
}

void PageKeys::OnKeyEvent(ui::KeyEvent* event) {
  if (log_keys_) {
    LOG(INFO) << "KOSurf: key " << event->key_code() << " scan "
              << event->scan_code()
              << (event->type() == ui::EventType::kKeyPressed ? " down"
                                                               : " up");
  }
  if (event->key_code() == ui::VKEY_POWER) {
    if (event->type() == ui::EventType::kKeyPressed)
      delegate_->OnPowerKey();
    event->SetHandled();
    return;
  }
  const int direction = Direction(event->key_code());
  if (!direction)
    return;
  if (event->type() == ui::EventType::kKeyPressed)
    delegate_->TurnPage(direction);
  event->SetHandled();
}

void PageKeys::OnGestureEvent(ui::GestureEvent* event) {
  if (event->type() == ui::EventType::kGestureScrollEnd ||
      event->type() == ui::EventType::kScrollFlingStart) {
    delegate_->OnPageScrolled();
    return;
  }
  if (event->type() != ui::EventType::kGestureTap ||
      !delegate_->IsFullscreen()) {
    return;
  }
  const float y = event->root_location_f().y();
  if (y < root_->bounds().height() * kTopEdge) {
    delegate_->ExitFullscreen();
    event->SetHandled();
  }
}

}  // namespace kosurf
