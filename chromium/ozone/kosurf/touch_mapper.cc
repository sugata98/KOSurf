// Copyright (C) 2026 Sugata Roy
// SPDX-License-Identifier: GPL-3.0-or-later

#include "ui/ozone/platform/kosurf/touch_mapper.h"

#include <cstdlib>
#include <string>
#include <vector>

#include "base/command_line.h"
#include "base/logging.h"
#include "base/strings/string_split.h"
#include "ui/events/devices/device_data_manager.h"
#include "ui/events/devices/touch_device_transform.h"
#include "ui/ozone/platform/kosurf/kosurf_screen.h"

namespace kosurf {

namespace {

// A 2D affine map: x' = a*x + c*y + e, y' = b*x + d*y + f.
struct Affine {
  double a = 1, b = 0, c = 0, d = 1, e = 0, f = 0;

  // Returns |next| applied after |this|.
  Affine Then(const Affine& next) const {
    Affine r;
    r.a = next.a * a + next.c * b;
    r.b = next.b * a + next.d * b;
    r.c = next.a * c + next.c * d;
    r.d = next.b * c + next.d * d;
    r.e = next.a * e + next.c * f + next.e;
    r.f = next.b * e + next.d * f + next.f;
    return r;
  }
};

std::string QuirkFlags() {
  const auto* cmd = base::CommandLine::ForCurrentProcess();
  if (cmd->HasSwitch("kosurf-touch"))
    return cmd->GetSwitchValueASCII("kosurf-touch");
  const char* env = getenv("KOSURF_TOUCH");
  return env ? env : "";
}

}  // namespace

// static
TouchQuirks TouchQuirks::FromFlags(const std::string& flags) {
  TouchQuirks q;
  for (const auto& flag : base::SplitString(
           flags, ",", base::TRIM_WHITESPACE, base::SPLIT_WANT_NONEMPTY)) {
    if (flag == "swap") {
      q.swap_known = true;
      q.swap = true;
    } else if (flag == "noswap") {
      q.swap_known = true;
      q.swap = false;
    } else if (flag == "mirror-x") {
      q.mirror_x = true;
    } else if (flag == "mirror-y") {
      q.mirror_y = true;
    } else {
      LOG(WARNING) << "KOSurf: unknown touch flag '" << flag << "'";
    }
  }
  return q;
}

gfx::Transform ComputeTouchTransform(const gfx::Size& touch_size,
                                     const gfx::Size& panel,
                                     Rotation rotation,
                                     const TouchQuirks& quirks) {
  if (touch_size.IsEmpty() || panel.IsEmpty())
    return gfx::Transform();

  double tw = touch_size.width();
  double th = touch_size.height();
  const double pw = panel.width();
  const double ph = panel.height();

  bool swap = quirks.swap;
  if (!quirks.swap_known)
    swap = (tw > th) != (pw > ph);

  Affine m;
  // 1. Swap axes so the touch panel matches the display's orientation.
  if (swap) {
    m = m.Then({0, 1, 1, 0, 0, 0});
    std::swap(tw, th);
  }
  // 2. Mirror.
  if (quirks.mirror_x)
    m = m.Then({-1, 0, 0, 1, tw - 1, 0});
  if (quirks.mirror_y)
    m = m.Then({1, 0, 0, -1, 0, th - 1});
  // 3. Scale touch units to panel pixels.
  m = m.Then({pw / tw, 0, 0, ph / th, 0, 0});
  // 4. Panel pixels to the rotated page (inverse of LogicalToPanel).
  switch (rotation) {
    case Rotation::k0:
      break;
    case Rotation::k90:  // lx = py, ly = W-1-px
      m = m.Then({0, -1, 1, 0, 0, pw - 1});
      break;
    case Rotation::k180:  // lx = W-1-px, ly = H-1-py
      m = m.Then({-1, 0, 0, -1, pw - 1, ph - 1});
      break;
    case Rotation::k270:  // lx = H-1-py, ly = px
      m = m.Then({0, 1, -1, 0, ph - 1, 0});
      break;
  }
  return gfx::Transform::Affine(m.a, m.b, m.c, m.d, m.e, m.f);
}

TouchMapper::TouchMapper() : quirks_(TouchQuirks::FromFlags(QuirkFlags())) {
  ui::DeviceDataManager::GetInstance()->AddObserver(this);
  AddDisplayObserver(this);
}

TouchMapper::~TouchMapper() {
  RemoveDisplayObserver(this);
  if (ui::DeviceDataManager::HasInstance())
    ui::DeviceDataManager::GetInstance()->RemoveObserver(this);
}

void TouchMapper::OnInputDeviceConfigurationChanged(
    uint8_t input_device_types) {
  if (input_device_types & ui::InputDeviceEventObserver::kTouchscreen)
    Update();
}

void TouchMapper::OnDeviceListsComplete() {
  Update();
}

void TouchMapper::OnKosurfDisplayChanged() {
  Update();
}

void TouchMapper::Update() {
  auto* manager = ui::DeviceDataManager::GetInstance();
  std::vector<ui::TouchDeviceTransform> transforms;
  for (const auto& device : manager->GetTouchscreenDevices()) {
    ui::TouchDeviceTransform t;
    t.display_id = KosurfScreen::kDisplayId;
    t.device_id = device.id;
    t.transform = ComputeTouchTransform(device.size, PanelSize(),
                                        CurrentRotation(), quirks_);
    transforms.push_back(t);
  }
  manager->ConfigureTouchDevices(transforms);
}

}  // namespace kosurf
