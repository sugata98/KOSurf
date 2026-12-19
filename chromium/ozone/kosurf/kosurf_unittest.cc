// Copyright (C) 2026 Sugata Roy
// SPDX-License-Identifier: GPL-3.0-or-later

#include "testing/gtest/include/gtest/gtest.h"
#include "ui/gfx/geometry/point_f.h"
#include "ui/gfx/geometry/transform.h"
#include "ui/ozone/platform/kosurf/kosurf_display.h"
#include "ui/ozone/platform/kosurf/touch_mapper.h"

namespace kosurf {

namespace {

constexpr gfx::Size kPanel(1264, 1680);
constexpr Rotation kRotations[] = {Rotation::k0, Rotation::k90, Rotation::k180,
                                   Rotation::k270};

gfx::Size Logical(Rotation r) {
  return (r == Rotation::k90 || r == Rotation::k270)
             ? gfx::Size(kPanel.height(), kPanel.width())
             : kPanel;
}

}  // namespace

TEST(KosurfGeometry, LogicalCornersLandOnPanelCorners) {
  for (Rotation r : kRotations) {
    gfx::Size size = Logical(r);
    gfx::Point corners[] = {{0, 0},
                            {size.width() - 1, 0},
                            {0, size.height() - 1},
                            {size.width() - 1, size.height() - 1}};
    for (const gfx::Point& c : corners) {
      gfx::Point p = LogicalToPanel(c, r, kPanel);
      EXPECT_TRUE(p.x() == 0 || p.x() == kPanel.width() - 1)
          << static_cast<int>(r) << " " << c.ToString();
      EXPECT_TRUE(p.y() == 0 || p.y() == kPanel.height() - 1)
          << static_cast<int>(r) << " " << c.ToString();
    }
  }
}

TEST(KosurfGeometry, RotatedRectCoversSameArea) {
  for (Rotation r : kRotations) {
    gfx::Rect logical(10, 20, 300, 40);
    gfx::Rect panel = LogicalRectToPanel(logical, r, kPanel);
    EXPECT_EQ(logical.size().GetArea(), panel.size().GetArea())
        << static_cast<int>(r);
    EXPECT_TRUE(gfx::Rect(kPanel).Contains(panel));
  }
}

TEST(KosurfTouch, TouchFollowsPixelsInEveryRotation) {
  // A touch at a panel pixel must come out at the logical point that was
  // drawn at that pixel.
  TouchQuirks none;
  none.swap_known = true;
  for (Rotation r : kRotations) {
    gfx::Transform t = ComputeTouchTransform(kPanel, kPanel, r, none);
    gfx::Size size = Logical(r);
    for (int y = 0; y < size.height(); y += 97) {
      for (int x = 0; x < size.width(); x += 89) {
        gfx::Point panel = LogicalToPanel({x, y}, r, kPanel);
        gfx::PointF mapped = t.MapPoint(gfx::PointF(panel));
        EXPECT_NEAR(mapped.x(), x, 0.01) << static_cast<int>(r);
        EXPECT_NEAR(mapped.y(), y, 0.01) << static_cast<int>(r);
      }
    }
  }
}

TEST(KosurfTouch, SwappedAndScaledPanel) {
  // A touch panel reporting 0..4095 on swapped axes, mirrored on its x.
  TouchQuirks q = TouchQuirks::FromFlags("swap,mirror-x");
  gfx::Size touch(4096, 4096);
  gfx::Transform t = ComputeTouchTransform(touch, kPanel, Rotation::k0, q);
  // Raw (0, 0) -> swapped (0, 0) -> mirrored (4095, 0) -> panel right edge.
  gfx::PointF p = t.MapPoint(gfx::PointF(0, 0));
  EXPECT_NEAR(p.x(), 4095.0 * kPanel.width() / 4096, 0.01);
  EXPECT_NEAR(p.y(), 0, 0.01);
}

TEST(KosurfTouch, AutoSwapWhenOrientationsDiffer) {
  TouchQuirks automatic;
  // Landscape touch panel on a portrait display: axes are swapped.
  gfx::Transform t = ComputeTouchTransform(gfx::Size(1680, 1264), kPanel,
                                           Rotation::k0, automatic);
  gfx::PointF p = t.MapPoint(gfx::PointF(100, 0));
  EXPECT_NEAR(p.x(), 0, 0.01);
  EXPECT_NEAR(p.y(), 100, 0.01);
}

}  // namespace kosurf
