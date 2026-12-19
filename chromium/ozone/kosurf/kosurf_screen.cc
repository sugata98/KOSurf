// Copyright (C) 2026 Sugata Roy
// SPDX-License-Identifier: GPL-3.0-or-later

#include "ui/ozone/platform/kosurf/kosurf_screen.h"

#include "base/command_line.h"
#include "base/strings/string_number_conversions.h"

namespace kosurf {

namespace {

// Page zoom for the panel's density, from --kosurf-scale (default 1).
// Chromium's own --force-device-scale-factor still overrides this.
float ScaleFactor() {
  double scale = 1.0;
  base::StringToDouble(
      base::CommandLine::ForCurrentProcess()->GetSwitchValueASCII(
          "kosurf-scale"),
      &scale);
  return scale >= 0.5 && scale <= 4.0 ? static_cast<float>(scale) : 1.0f;
}

display::Display::Rotation ToDisplayRotation(Rotation r) {
  switch (r) {
    case Rotation::k0:
      return display::Display::ROTATE_0;
    case Rotation::k90:
      return display::Display::ROTATE_90;
    case Rotation::k180:
      return display::Display::ROTATE_180;
    case Rotation::k270:
      return display::Display::ROTATE_270;
  }
}

}  // namespace

KosurfScreen::KosurfScreen() {
  displays_.push_back(BuildDisplay());
  AddDisplayObserver(this);
}

KosurfScreen::~KosurfScreen() {
  RemoveDisplayObserver(this);
}

display::Display KosurfScreen::BuildDisplay() const {
  const float scale = ScaleFactor();
  const gfx::Size pixels = LogicalSize();
  // Display bounds are in DIPs; the panel size is in pixels.
  gfx::Rect bounds_in_dip(
      gfx::ScaleToFlooredSize(pixels, 1.0f / scale));
  display::Display display(kDisplayId, bounds_in_dip);
  display.set_device_scale_factor(scale);
  display.set_work_area(bounds_in_dip);
  display.set_rotation(ToDisplayRotation(CurrentRotation()));
  display.set_size_in_pixels(pixels);
  return display;
}

const std::vector<display::Display>& KosurfScreen::GetAllDisplays() const {
  return displays_;
}

display::Display KosurfScreen::GetPrimaryDisplay() const {
  return displays_.front();
}

display::Display KosurfScreen::GetDisplayForAcceleratedWidget(
    gfx::AcceleratedWidget widget) const {
  return displays_.front();
}

gfx::Point KosurfScreen::GetCursorScreenPoint() const {
  return gfx::Point();
}

gfx::AcceleratedWidget KosurfScreen::GetAcceleratedWidgetAtScreenPoint(
    const gfx::Point& point_in_dip) const {
  return kWidget;
}

display::Display KosurfScreen::GetDisplayNearestPoint(
    const gfx::Point& point_in_dip) const {
  return displays_.front();
}

display::Display KosurfScreen::GetDisplayMatching(
    const gfx::Rect& match_rect) const {
  return displays_.front();
}

void KosurfScreen::AddObserver(display::DisplayObserver* observer) {
  observers_.AddObserver(observer);
}

void KosurfScreen::RemoveObserver(display::DisplayObserver* observer) {
  observers_.RemoveObserver(observer);
}

void KosurfScreen::OnKosurfDisplayChanged() {
  displays_.front() = BuildDisplay();
  const uint32_t changed = display::DisplayObserver::DISPLAY_METRIC_BOUNDS |
                           display::DisplayObserver::DISPLAY_METRIC_WORK_AREA |
                           display::DisplayObserver::DISPLAY_METRIC_ROTATION;
  for (auto& observer : observers_)
    observer.OnDisplayMetricsChanged(displays_.front(), changed);
}

}  // namespace kosurf
