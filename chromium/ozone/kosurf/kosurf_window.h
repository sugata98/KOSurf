// Copyright (C) 2026 Sugata Roy
// SPDX-License-Identifier: GPL-3.0-or-later
//
// The browser's only window. It always fills the panel, follows rotation,
// and receives every input event.

#ifndef UI_OZONE_PLATFORM_KOSURF_KOSURF_WINDOW_H_
#define UI_OZONE_PLATFORM_KOSURF_KOSURF_WINDOW_H_

#include <optional>
#include <string>

#include "base/memory/raw_ptr.h"
#include "ui/events/platform/platform_event_dispatcher.h"
#include "ui/gfx/geometry/rect.h"
#include "ui/ozone/platform/kosurf/kosurf_display.h"
#include "ui/platform_window/platform_window.h"
#include "ui/platform_window/platform_window_delegate.h"

namespace kosurf {

class KosurfWindow : public ui::PlatformWindow,
                     public ui::PlatformEventDispatcher,
                     public DisplayObserver {
 public:
  explicit KosurfWindow(ui::PlatformWindowDelegate* delegate);
  KosurfWindow(const KosurfWindow&) = delete;
  KosurfWindow& operator=(const KosurfWindow&) = delete;
  ~KosurfWindow() override;

  // ui::PlatformWindow:
  void Show(bool inactive) override;
  void Hide() override;
  void Close() override;
  bool IsVisible() const override;
  void PrepareForShutdown() override;
  void SetBoundsInPixels(const gfx::Rect& bounds) override;
  gfx::Rect GetBoundsInPixels() const override;
  void SetBoundsInDIP(const gfx::Rect& bounds) override;
  gfx::Rect GetBoundsInDIP() const override;
  void SetTitle(const std::u16string& title) override;
  void SetCapture() override;
  void ReleaseCapture() override;
  bool HasCapture() const override;
  void SetFullscreen(bool fullscreen, int64_t target_display_id) override;
  void Maximize() override;
  void Minimize() override;
  void Restore() override;
  ui::PlatformWindowState GetPlatformWindowState() const override;
  void Activate() override;
  void Deactivate() override;
  void SetUseNativeFrame(bool use_native_frame) override;
  bool ShouldUseNativeFrame() const override;
  void SetCursor(scoped_refptr<ui::PlatformCursor> cursor) override;
  void MoveCursorTo(const gfx::Point& location) override;
  void ConfineCursorToBounds(const gfx::Rect& bounds) override;
  void SetRestoredBoundsInDIP(const gfx::Rect& bounds) override;
  gfx::Rect GetRestoredBoundsInDIP() const override;
  void SetWindowIcons(const gfx::ImageSkia& window_icon,
                      const gfx::ImageSkia& app_icon) override;
  void SizeConstraintsChanged() override;

  // ui::PlatformEventDispatcher:
  bool CanDispatchEvent(const ui::PlatformEvent& event) override;
  uint32_t DispatchEvent(const ui::PlatformEvent& event) override;

  // DisplayObserver:
  void OnKosurfDisplayChanged() override;

 private:
  void TrackTouches(const ui::PlatformEvent& event);

  raw_ptr<ui::PlatformWindowDelegate> delegate_;
  gfx::Rect bounds_;
  bool visible_ = false;
  bool closed_ = false;
  bool has_capture_ = false;
  int touches_down_ = 0;
};

}  // namespace kosurf

#endif  // UI_OZONE_PLATFORM_KOSURF_KOSURF_WINDOW_H_
