// Copyright (C) 2026 Sugata Roy
// SPDX-License-Identifier: GPL-3.0-or-later
//
// Maps touch panel coordinates to page pixels. Chromium's evdev reader
// reports raw panel units; this installs one transform per touchscreen
// (through DeviceDataManager) that scales them to the display and applies the
// current rotation, so touch stays aligned in portrait and landscape.
//
// Panels that report swapped or mirrored axes are handled with
// --kosurf-touch=<flags> (or KOSURF_TOUCH), a comma-separated list of
// "swap", "noswap", "mirror-x" and "mirror-y". Without "swap"/"noswap" the
// axes are swapped when the panel's long side doesn't match the display's.

#ifndef UI_OZONE_PLATFORM_KOSURF_TOUCH_MAPPER_H_
#define UI_OZONE_PLATFORM_KOSURF_TOUCH_MAPPER_H_

#include <string>

#include "base/component_export.h"

#include "ui/events/devices/input_device_event_observer.h"
#include "ui/gfx/geometry/transform.h"
#include "ui/ozone/platform/kosurf/kosurf_display.h"

namespace kosurf {

struct COMPONENT_EXPORT(OZONE) TouchQuirks {
  bool swap_known = false;  // swap was set explicitly.
  bool swap = false;
  bool mirror_x = false;
  bool mirror_y = false;

  static TouchQuirks FromFlags(const std::string& flags);
};

// Raw panel units (touch_size) -> logical page pixels. Exposed for tests.
COMPONENT_EXPORT(OZONE) gfx::Transform ComputeTouchTransform(const gfx::Size& touch_size,
                                     const gfx::Size& panel,
                                     Rotation rotation,
                                     const TouchQuirks& quirks);

class TouchMapper : public ui::InputDeviceEventObserver,
                    public DisplayObserver {
 public:
  TouchMapper();
  TouchMapper(const TouchMapper&) = delete;
  TouchMapper& operator=(const TouchMapper&) = delete;
  ~TouchMapper() override;

  // ui::InputDeviceEventObserver:
  void OnInputDeviceConfigurationChanged(uint8_t input_device_types) override;
  void OnDeviceListsComplete() override;

  // DisplayObserver:
  void OnKosurfDisplayChanged() override;

 private:
  void Update();

  TouchQuirks quirks_;
};

}  // namespace kosurf

#endif  // UI_OZONE_PLATFORM_KOSURF_TOUCH_MAPPER_H_
