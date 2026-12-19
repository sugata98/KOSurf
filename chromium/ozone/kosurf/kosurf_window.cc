// Copyright (C) 2026 Sugata Roy
// SPDX-License-Identifier: GPL-3.0-or-later

#include "ui/ozone/platform/kosurf/kosurf_window.h"

#include "ui/base/cursor/platform_cursor.h"
#include "ui/events/event.h"
#include "ui/events/platform/platform_event_source.h"
#include "ui/ozone/platform/kosurf/kosurf_screen.h"

namespace kosurf {

KosurfWindow::KosurfWindow(ui::PlatformWindowDelegate* delegate)
    : delegate_(delegate), bounds_(LogicalSize()) {
  AddDisplayObserver(this);
  if (auto* source = ui::PlatformEventSource::GetInstance())
    source->AddPlatformEventDispatcher(this);
  delegate_->OnAcceleratedWidgetAvailable(KosurfScreen::kWidget);
}

KosurfWindow::~KosurfWindow() {
  RemoveDisplayObserver(this);
  if (auto* source = ui::PlatformEventSource::GetInstance())
    source->RemovePlatformEventDispatcher(this);
}

void KosurfWindow::Show(bool inactive) {
  if (visible_)
    return;
  visible_ = true;
  delegate_->OnActivationChanged(true);
  delegate_->OnDamageRect(gfx::Rect(bounds_.size()));
}

void KosurfWindow::Hide() {
  visible_ = false;
}

void KosurfWindow::Close() {
  if (closed_)
    return;
  closed_ = true;
  visible_ = false;
  if (auto* source = ui::PlatformEventSource::GetInstance())
    source->RemovePlatformEventDispatcher(this);
  delegate_->OnClosed();
}

bool KosurfWindow::IsVisible() const {
  return visible_;
}

void KosurfWindow::PrepareForShutdown() {}

void KosurfWindow::SetBoundsInPixels(const gfx::Rect& bounds) {
  // The window always covers the whole panel. Tell the caller what it got.
  if (bounds != bounds_)
    delegate_->OnBoundsChanged({/*origin_changed=*/bounds.origin() !=
                                bounds_.origin()});
}

gfx::Rect KosurfWindow::GetBoundsInPixels() const {
  return bounds_;
}

void KosurfWindow::SetBoundsInDIP(const gfx::Rect& bounds) {
  SetBoundsInPixels(delegate_->ConvertRectToPixels(bounds));
}

gfx::Rect KosurfWindow::GetBoundsInDIP() const {
  return delegate_->ConvertRectToDIP(bounds_);
}

void KosurfWindow::SetTitle(const std::u16string& title) {}

void KosurfWindow::SetCapture() {
  has_capture_ = true;
}

void KosurfWindow::ReleaseCapture() {
  if (!has_capture_)
    return;
  has_capture_ = false;
  delegate_->OnLostCapture();
}

bool KosurfWindow::HasCapture() const {
  return has_capture_;
}

void KosurfWindow::SetFullscreen(bool fullscreen, int64_t target_display_id) {}
void KosurfWindow::Maximize() {}
void KosurfWindow::Minimize() {}
void KosurfWindow::Restore() {}

ui::PlatformWindowState KosurfWindow::GetPlatformWindowState() const {
  return ui::PlatformWindowState::kFullScreen;
}

void KosurfWindow::Activate() {
  delegate_->OnActivationChanged(true);
}

void KosurfWindow::Deactivate() {}

void KosurfWindow::SetUseNativeFrame(bool use_native_frame) {}

bool KosurfWindow::ShouldUseNativeFrame() const {
  return false;
}

void KosurfWindow::SetCursor(scoped_refptr<ui::PlatformCursor> cursor) {}
void KosurfWindow::MoveCursorTo(const gfx::Point& location) {}
void KosurfWindow::ConfineCursorToBounds(const gfx::Rect& bounds) {}
void KosurfWindow::SetRestoredBoundsInDIP(const gfx::Rect& bounds) {}

gfx::Rect KosurfWindow::GetRestoredBoundsInDIP() const {
  return GetBoundsInDIP();
}

void KosurfWindow::SetWindowIcons(const gfx::ImageSkia& window_icon,
                                  const gfx::ImageSkia& app_icon) {}

void KosurfWindow::SizeConstraintsChanged() {}

bool KosurfWindow::CanDispatchEvent(const ui::PlatformEvent& event) {
  return !closed_;
}

void KosurfWindow::TrackTouches(const ui::PlatformEvent& event) {
  if (!event->IsTouchEvent())
    return;
  switch (event->type()) {
    case ui::EventType::kTouchPressed:
      if (touches_down_++ == 0)
        ReportInteraction(true);
      break;
    case ui::EventType::kTouchReleased:
    case ui::EventType::kTouchCancelled:
      if (touches_down_ > 0 && --touches_down_ == 0)
        ReportInteraction(false);
      break;
    default:
      break;
  }
}

uint32_t KosurfWindow::DispatchEvent(const ui::PlatformEvent& event) {
  TrackTouches(event);
  delegate_->DispatchEvent(event);
  return ui::POST_DISPATCH_STOP_PROPAGATION;
}

void KosurfWindow::OnKosurfDisplayChanged() {
  gfx::Rect new_bounds(LogicalSize());
  const bool resized = new_bounds != bounds_;
  bounds_ = new_bounds;
  if (resized)
    delegate_->OnBoundsChanged({/*origin_changed=*/false});
  // A 180° turn keeps the size, so ask for a full redraw either way.
  delegate_->OnDamageRect(gfx::Rect(bounds_.size()));
}

}  // namespace kosurf
