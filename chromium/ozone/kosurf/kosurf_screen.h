// Copyright (C) 2026 Sugata Roy
// SPDX-License-Identifier: GPL-3.0-or-later
//
// One display: the E Ink panel, sized and rotated as kosurf_display says.

#ifndef UI_OZONE_PLATFORM_KOSURF_KOSURF_SCREEN_H_
#define UI_OZONE_PLATFORM_KOSURF_KOSURF_SCREEN_H_

#include <vector>

#include "base/observer_list.h"
#include "ui/display/display.h"
#include "ui/display/display_observer.h"
#include "ui/gfx/display_color_spaces.h"
#include "ui/ozone/platform/kosurf/kosurf_display.h"
#include "ui/ozone/public/platform_screen.h"

namespace kosurf {

class KosurfScreen : public ui::PlatformScreen, public DisplayObserver {
 public:
  static constexpr int64_t kDisplayId = 1;
  static constexpr gfx::AcceleratedWidget kWidget = 1;

  KosurfScreen();
  KosurfScreen(const KosurfScreen&) = delete;
  KosurfScreen& operator=(const KosurfScreen&) = delete;
  ~KosurfScreen() override;

  // ui::PlatformScreen:
  const std::vector<display::Display>& GetAllDisplays() const override;
  display::Display GetPrimaryDisplay() const override;
  display::Display GetDisplayForAcceleratedWidget(
      gfx::AcceleratedWidget widget) const override;
  gfx::Point GetCursorScreenPoint() const override;
  gfx::AcceleratedWidget GetAcceleratedWidgetAtScreenPoint(
      const gfx::Point& point_in_dip) const override;
  display::Display GetDisplayNearestPoint(
      const gfx::Point& point_in_dip) const override;
  display::Display GetDisplayMatching(
      const gfx::Rect& match_rect) const override;
  void AddObserver(display::DisplayObserver* observer) override;
  void RemoveObserver(display::DisplayObserver* observer) override;

  // DisplayObserver:
  void OnKosurfDisplayChanged() override;

 private:
  display::Display BuildDisplay() const;

  std::vector<display::Display> displays_;
  base::ObserverList<display::DisplayObserver> observers_;
};

}  // namespace kosurf

#endif  // UI_OZONE_PLATFORM_KOSURF_KOSURF_SCREEN_H_
