// Copyright (C) 2026 Sugata Roy
// SPDX-License-Identifier: GPL-3.0-or-later
//
// Which way the page faces: following the device (Auto-rotate) or held in
// portrait or landscape. The Kobo's tilt sensor reports through its input
// device as EV_MSC/MSC_RAW events with four values, one per way up; KOSurf
// reads them itself because Chromium's evdev code ignores them.
//
// Portrait and Landscape still follow the sensor between the two ways up of
// that orientation (so turning the device over keeps the text upright), but
// never switch between portrait and landscape.

#ifndef UI_OZONE_PLATFORM_KOSURF_ORIENTATION_H_
#define UI_OZONE_PLATFORM_KOSURF_ORIENTATION_H_

#include <optional>
#include <string_view>

#include "base/component_export.h"
#include "ui/ozone/platform/kosurf/kosurf_display.h"

namespace kosurf {

enum class OrientationMode { kAuto, kPortrait, kLandscape };

// "auto", "portrait", "landscape"; nullopt for anything else.
COMPONENT_EXPORT(OZONE)
std::optional<OrientationMode> OrientationModeFromString(std::string_view s);
COMPONENT_EXPORT(OZONE) std::string_view ToString(OrientationMode mode);

COMPONENT_EXPORT(OZONE) OrientationMode CurrentOrientationMode();

// Sets the mode and turns the page to match, on the UI thread.
COMPONENT_EXPORT(OZONE) void SetOrientationMode(OrientationMode mode);

// Starts reading the tilt sensor on the current (UI) thread. Safe to call
// more than once; does nothing on devices without one.
COMPONENT_EXPORT(OZONE) void StartOrientationSensor();

// The way up a sensor value means, as a page rotation; nullopt for values
// that are not a way up (face up, face down). Exposed for tests.
COMPONENT_EXPORT(OZONE) std::optional<Rotation> RotationFromSensor(int raw);

// The rotation to show, given the mode, the last way up the sensor reported
// (if any) and the rotation shown now. Exposed for tests.
COMPONENT_EXPORT(OZONE)
Rotation ChooseRotation(OrientationMode mode,
                        std::optional<Rotation> sensed,
                        Rotation current);

}  // namespace kosurf

#endif  // UI_OZONE_PLATFORM_KOSURF_ORIENTATION_H_
