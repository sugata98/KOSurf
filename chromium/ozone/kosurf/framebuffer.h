// Copyright (C) 2026 Sugata Roy
// SPDX-License-Identifier: GPL-3.0-or-later
//
// The Linux framebuffer (/dev/fb0): opens and maps it, and copies rectangles
// of a BGRA page image onto it with rotation and pixel-format conversion.

#ifndef UI_OZONE_PLATFORM_KOSURF_FRAMEBUFFER_H_
#define UI_OZONE_PLATFORM_KOSURF_FRAMEBUFFER_H_

#include <cstddef>
#include <cstdint>
#include <memory>

#include "base/files/scoped_file.h"
#include "base/memory/raw_ptr_exclusion.h"
#include "ui/gfx/geometry/rect.h"
#include "ui/gfx/geometry/size.h"
#include "ui/ozone/platform/kosurf/kosurf_display.h"

namespace kosurf {

class Framebuffer {
 public:
  // Opens the device named by --kosurf-fb or KOSURF_FB, else /dev/fb0.
  static std::unique_ptr<Framebuffer> Open();

  // Reads only the visible size, without mapping. Empty on failure.
  static gfx::Size ProbeSize();

  ~Framebuffer();
  Framebuffer(const Framebuffer&) = delete;
  Framebuffer& operator=(const Framebuffer&) = delete;

  gfx::Size size() const { return size_; }
  int fd() const { return fd_.get(); }

  // Copies |logical_rect| of |src| (a BGRA image of the rotated page, |stride|
  // bytes per row) to the panel. Returns the rectangle that changed, in panel
  // pixels.
  gfx::Rect Blit(const uint8_t* src,
                 size_t stride,
                 const gfx::Size& logical_size,
                 const gfx::Rect& logical_rect,
                 Rotation rotation);

 private:
  struct Channel {
    uint32_t offset = 0;
    uint32_t length = 0;
  };

  Framebuffer();
  bool Init(base::ScopedFD fd);

  // Writes one pixel at panel coordinates.
  inline void Put(int x, int y, uint8_t b, uint8_t g, uint8_t r);

  base::ScopedFD fd_;
  // Both point into mmap()ed device memory, which raw_ptr cannot track.
  RAW_PTR_EXCLUSION uint8_t* map_ = nullptr;
  size_t map_length_ = 0;
  RAW_PTR_EXCLUSION uint8_t* visible_ = nullptr;  // First visible pixel (after pan offsets).
  size_t line_length_ = 0;
  int bits_per_pixel_ = 0;
  bool grayscale_ = false;
  Channel red_, green_, blue_;
  bool native_bgrx_ = false;  // 32 bpp laid out exactly like the page image.
  gfx::Size size_;
};

}  // namespace kosurf

#endif  // UI_OZONE_PLATFORM_KOSURF_FRAMEBUFFER_H_
