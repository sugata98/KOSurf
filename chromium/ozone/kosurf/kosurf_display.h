// Copyright (C) 2026 Sugata Roy
// SPDX-License-Identifier: GPL-3.0-or-later
//
// Process-wide display state for kosurf: the panel's native size and the
// current logical rotation. The browser (window, touch mapping) and the
// display compositor (framebuffer canvas) both read it. kosurf runs the
// compositor in the browser process (--in-process-gpu), so a single copy is
// shared by both.
//
// This header is also the interface the reader shell uses to rotate the
// view and to ask for a clean E Ink refresh.

#ifndef UI_OZONE_PLATFORM_KOSURF_KOSURF_DISPLAY_H_
#define UI_OZONE_PLATFORM_KOSURF_KOSURF_DISPLAY_H_

#include "base/component_export.h"
#include "base/observer_list_types.h"
#include "ui/gfx/geometry/point.h"
#include "ui/gfx/geometry/rect.h"
#include "ui/gfx/geometry/size.h"

namespace kosurf {

// Clockwise rotation of the page relative to the panel's native orientation.
enum class Rotation { k0 = 0, k90 = 90, k180 = 180, k270 = 270 };

class COMPONENT_EXPORT(OZONE) DisplayObserver : public base::CheckedObserver {
 public:
  // Called on the UI thread after the logical size or rotation changed.
  virtual void OnKosurfDisplayChanged() = 0;
};

// The panel's size in its native orientation, read from /dev/fb0 when the
// platform starts. Falls back to the --kosurf-panel-size=WxH switch, then to
// 1264x1680 (Kobo Libra Colour).
COMPONENT_EXPORT(OZONE) gfx::Size PanelSize();

COMPONENT_EXPORT(OZONE) Rotation CurrentRotation();

// The page's size after rotation: PanelSize() or its transpose.
COMPONENT_EXPORT(OZONE) gfx::Size LogicalSize();

// Rotates the view. Must be called on the UI thread. Notifies observers.
COMPONENT_EXPORT(OZONE) void SetRotation(Rotation rotation);

// Steps through 0, 90, 180, 270.
COMPONENT_EXPORT(OZONE) void RotateClockwise();

// Asks the E Ink library for a clean refresh (full = whole panel flash).
COMPONENT_EXPORT(OZONE) void RequestCleanRefresh(bool full);

// Reports the start or end of touch interaction to the E Ink library.
COMPONENT_EXPORT(OZONE) void ReportInteraction(bool active);

COMPONENT_EXPORT(OZONE) void AddDisplayObserver(DisplayObserver* observer);
COMPONENT_EXPORT(OZONE) void RemoveDisplayObserver(DisplayObserver* observer);

// Geometry helpers. Logical coordinates are what the page sees; panel
// coordinates are framebuffer pixels.
COMPONENT_EXPORT(OZONE) gfx::Point LogicalToPanel(const gfx::Point& p, Rotation r, const gfx::Size& panel);
COMPONENT_EXPORT(OZONE) gfx::Rect LogicalRectToPanel(const gfx::Rect& rect,
                             Rotation r,
                             const gfx::Size& panel);

// Platform-internal: records the panel size found by the framebuffer probe.
COMPONENT_EXPORT(OZONE) void SetPanelSize(const gfx::Size& size);

}  // namespace kosurf

#endif  // UI_OZONE_PLATFORM_KOSURF_KOSURF_DISPLAY_H_
