// Copyright (C) 2026 Sugata Roy
// SPDX-License-Identifier: GPL-3.0-or-later

#include "ui/ozone/platform/kosurf/kosurf_display.h"

#include <atomic>

#include "base/check_op.h"
#include "base/command_line.h"
#include "base/no_destructor.h"
#include "base/observer_list.h"
#include "base/strings/string_number_conversions.h"
#include "base/strings/string_split.h"
#include "ui/ozone/platform/kosurf/eink_bridge.h"

namespace kosurf {

namespace {

constexpr char kPanelSizeSwitch[] = "kosurf-panel-size";
constexpr char kRotationSwitch[] = "kosurf-rotation";

std::atomic<int> g_panel_width{0};
std::atomic<int> g_panel_height{0};
std::atomic<int> g_rotation{-1};

base::ObserverList<DisplayObserver>& Observers() {
  static base::NoDestructor<base::ObserverList<DisplayObserver>> observers;
  return *observers;
}

gfx::Size PanelSizeFromSwitch() {
  const auto* cmd = base::CommandLine::ForCurrentProcess();
  if (!cmd->HasSwitch(kPanelSizeSwitch))
    return gfx::Size();
  std::vector<std::string> parts =
      base::SplitString(cmd->GetSwitchValueASCII(kPanelSizeSwitch), "x",
                        base::TRIM_WHITESPACE, base::SPLIT_WANT_NONEMPTY);
  int w = 0, h = 0;
  if (parts.size() != 2 || !base::StringToInt(parts[0], &w) ||
      !base::StringToInt(parts[1], &h) || w <= 0 || h <= 0) {
    return gfx::Size();
  }
  return gfx::Size(w, h);
}

Rotation RotationFromDegrees(int degrees) {
  switch (((degrees % 360) + 360) % 360) {
    case 90:
      return Rotation::k90;
    case 180:
      return Rotation::k180;
    case 270:
      return Rotation::k270;
    default:
      return Rotation::k0;
  }
}

}  // namespace

void SetPanelSize(const gfx::Size& size) {
  if (size.IsEmpty())
    return;
  g_panel_width = size.width();
  g_panel_height = size.height();
}

gfx::Size PanelSize() {
  if (g_panel_width > 0)
    return gfx::Size(g_panel_width, g_panel_height);
  gfx::Size from_switch = PanelSizeFromSwitch();
  if (!from_switch.IsEmpty())
    return from_switch;
  return gfx::Size(1264, 1680);
}

Rotation CurrentRotation() {
  int r = g_rotation;
  if (r < 0) {
    int degrees = 0;
    base::StringToInt(base::CommandLine::ForCurrentProcess()->GetSwitchValueASCII(
                          kRotationSwitch),
                      &degrees);
    r = static_cast<int>(RotationFromDegrees(degrees));
    g_rotation = r;
  }
  return static_cast<Rotation>(r);
}

gfx::Size LogicalSize() {
  gfx::Size panel = PanelSize();
  Rotation r = CurrentRotation();
  if (r == Rotation::k90 || r == Rotation::k270)
    return gfx::Size(panel.height(), panel.width());
  return panel;
}

void SetRotation(Rotation rotation) {
  if (CurrentRotation() == rotation)
    return;
  g_rotation = static_cast<int>(rotation);
  for (auto& observer : Observers())
    observer.OnKosurfDisplayChanged();
  // The whole page is redrawn in the new orientation. Flash once that
  // redraw has landed, so neither orientation's image is left behind.
  EinkBridge::Get().CleanWhenSettled();
}

void RotateClockwise() {
  SetRotation(RotationFromDegrees(static_cast<int>(CurrentRotation()) + 90));
}

void RequestCleanRefresh(bool full) {
  EinkBridge::Get().Clean(full);
}

void ReportInteraction(bool active) {
  EinkBridge::Get().Interaction(active);
}

void AddDisplayObserver(DisplayObserver* observer) {
  Observers().AddObserver(observer);
}

void RemoveDisplayObserver(DisplayObserver* observer) {
  Observers().RemoveObserver(observer);
}

gfx::Point LogicalToPanel(const gfx::Point& p,
                          Rotation r,
                          const gfx::Size& panel) {
  const int w = panel.width();
  const int h = panel.height();
  switch (r) {
    case Rotation::k0:
      return p;
    case Rotation::k90:
      return gfx::Point(w - 1 - p.y(), p.x());
    case Rotation::k180:
      return gfx::Point(w - 1 - p.x(), h - 1 - p.y());
    case Rotation::k270:
      return gfx::Point(p.y(), h - 1 - p.x());
  }
}

gfx::Rect LogicalRectToPanel(const gfx::Rect& rect,
                             Rotation r,
                             const gfx::Size& panel) {
  if (rect.IsEmpty())
    return gfx::Rect();
  gfx::Point a = LogicalToPanel(rect.origin(), r, panel);
  gfx::Point b = LogicalToPanel(
      gfx::Point(rect.right() - 1, rect.bottom() - 1), r, panel);
  gfx::Rect out = gfx::BoundingRect(a, b);
  // BoundingRect is exclusive of the far corner; include it.
  out.set_width(out.width() + 1);
  out.set_height(out.height() + 1);
  out.Intersect(gfx::Rect(panel));
  return out;
}

}  // namespace kosurf
