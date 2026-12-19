// Copyright (C) 2026 Sugata Roy
// SPDX-License-Identifier: GPL-3.0-or-later

#ifdef UNSAFE_BUFFERS_BUILD
// Raw pixel copies into the mapped framebuffer.
#pragma allow_unsafe_buffers
#endif

#include "ui/ozone/platform/kosurf/framebuffer.h"

#include <fcntl.h>
#include <linux/fb.h>
#include <sys/ioctl.h>
#include <sys/mman.h>
#include <unistd.h>

#include <cstdlib>
#include <cstring>
#include <string>

#include "base/command_line.h"
#include "base/logging.h"
#include "base/posix/eintr_wrapper.h"

namespace kosurf {

namespace {

std::string DevicePath() {
  const auto* cmd = base::CommandLine::ForCurrentProcess();
  if (cmd->HasSwitch("kosurf-fb"))
    return cmd->GetSwitchValueASCII("kosurf-fb");
  const char* env = getenv("KOSURF_FB");
  if (env && *env)
    return env;
  return "/dev/fb0";
}

// Scales an 8-bit value into a channel of |length| bits.
inline uint32_t Pack(uint8_t value, uint32_t length) {
  return length >= 8 ? static_cast<uint32_t>(value) << (length - 8)
                     : static_cast<uint32_t>(value) >> (8 - length);
}

}  // namespace

// static
gfx::Size Framebuffer::ProbeSize() {
  base::ScopedFD fd(
      HANDLE_EINTR(open(DevicePath().c_str(), O_RDONLY | O_CLOEXEC)));
  if (!fd.is_valid())
    return gfx::Size();
  fb_var_screeninfo var = {};
  if (ioctl(fd.get(), FBIOGET_VSCREENINFO, &var) != 0)
    return gfx::Size();
  return gfx::Size(static_cast<int>(var.xres), static_cast<int>(var.yres));
}

// static
std::unique_ptr<Framebuffer> Framebuffer::Open() {
  std::string path = DevicePath();
  base::ScopedFD fd(HANDLE_EINTR(open(path.c_str(), O_RDWR | O_CLOEXEC)));
  if (!fd.is_valid()) {
    PLOG(ERROR) << "kosurf: cannot open " << path;
    return nullptr;
  }
  std::unique_ptr<Framebuffer> fb(new Framebuffer());
  if (!fb->Init(std::move(fd)))
    return nullptr;
  return fb;
}

bool Framebuffer::Init(base::ScopedFD fd) {
  fb_var_screeninfo var = {};
  fb_fix_screeninfo fix = {};
  if (ioctl(fd.get(), FBIOGET_VSCREENINFO, &var) != 0 ||
      ioctl(fd.get(), FBIOGET_FSCREENINFO, &fix) != 0) {
    PLOG(ERROR) << "kosurf: framebuffer info";
    return false;
  }

  bits_per_pixel_ = static_cast<int>(var.bits_per_pixel);
  if (bits_per_pixel_ != 8 && bits_per_pixel_ != 16 && bits_per_pixel_ != 24 &&
      bits_per_pixel_ != 32) {
    LOG(ERROR) << "kosurf: unsupported framebuffer depth " << bits_per_pixel_;
    return false;
  }
  grayscale_ = var.grayscale != 0 || bits_per_pixel_ == 8;
  red_ = {var.red.offset, var.red.length};
  green_ = {var.green.offset, var.green.length};
  blue_ = {var.blue.offset, var.blue.length};
  if (!grayscale_ && (red_.length == 0 || green_.length == 0 ||
                      blue_.length == 0)) {
    // Some drivers leave the bitfields empty; assume the common layouts.
    if (bits_per_pixel_ == 16) {
      red_ = {11, 5};
      green_ = {5, 6};
      blue_ = {0, 5};
    } else {
      red_ = {16, 8};
      green_ = {8, 8};
      blue_ = {0, 8};
    }
  }
  native_bgrx_ = bits_per_pixel_ == 32 && !grayscale_ && blue_.offset == 0 &&
                 green_.offset == 8 && red_.offset == 16 &&
                 red_.length == 8 && green_.length == 8 && blue_.length == 8;

  line_length_ = fix.line_length;
  map_length_ = fix.smem_len;
  void* map = mmap(nullptr, map_length_, PROT_READ | PROT_WRITE, MAP_SHARED,
                   fd.get(), 0);
  if (map == MAP_FAILED) {
    PLOG(ERROR) << "kosurf: mmap framebuffer";
    return false;
  }
  map_ = static_cast<uint8_t*>(map);
  size_t pan = static_cast<size_t>(var.yoffset) * line_length_ +
               static_cast<size_t>(var.xoffset) * (bits_per_pixel_ / 8);
  if (pan >= map_length_)
    pan = 0;
  visible_ = map_ + pan;
  size_ = gfx::Size(static_cast<int>(var.xres), static_cast<int>(var.yres));
  fd_ = std::move(fd);

  LOG(INFO) << "kosurf: framebuffer " << size_.ToString() << " at "
            << bits_per_pixel_ << " bpp" << (grayscale_ ? " (grayscale)" : "")
            << ", stride " << line_length_;
  SetPanelSize(size_);
  return true;
}

Framebuffer::Framebuffer() = default;

Framebuffer::~Framebuffer() {
  if (map_)
    munmap(map_, map_length_);
}

inline void Framebuffer::Put(int x, int y, uint8_t b, uint8_t g, uint8_t r) {
  uint8_t* row = visible_ + static_cast<size_t>(y) * line_length_;
  if (grayscale_) {
    // ITU-R BT.601 luma, integer form.
    uint32_t luma = (r * 77u + g * 150u + b * 29u) >> 8;
    if (bits_per_pixel_ == 8) {
      row[x] = static_cast<uint8_t>(luma);
      return;
    }
    r = g = b = static_cast<uint8_t>(luma);
  }
  uint32_t value = (Pack(r, red_.length) << red_.offset) |
                   (Pack(g, green_.length) << green_.offset) |
                   (Pack(b, blue_.length) << blue_.offset);
  switch (bits_per_pixel_) {
    case 16:
      reinterpret_cast<uint16_t*>(row)[x] = static_cast<uint16_t>(value);
      break;
    case 24: {
      uint8_t* p = row + x * 3;
      p[0] = value & 0xff;
      p[1] = (value >> 8) & 0xff;
      p[2] = (value >> 16) & 0xff;
      break;
    }
    case 32:
      reinterpret_cast<uint32_t*>(row)[x] = value | 0xff000000u;
      break;
  }
}

gfx::Rect Framebuffer::Blit(const uint8_t* src,
                            size_t stride,
                            const gfx::Size& logical_size,
                            const gfx::Rect& logical_rect,
                            Rotation rotation) {
  gfx::Rect rect = logical_rect;
  rect.Intersect(gfx::Rect(logical_size));
  if (rect.IsEmpty() || !map_)
    return gfx::Rect();

  // Fast path: no rotation and identical pixel layout.
  if (rotation == Rotation::k0 && native_bgrx_ && logical_size == size_) {
    const size_t bytes = static_cast<size_t>(rect.width()) * 4;
    for (int y = rect.y(); y < rect.bottom(); ++y) {
      memcpy(visible_ + y * line_length_ + rect.x() * 4,
             src + y * stride + rect.x() * 4, bytes);
    }
    return rect;
  }

  for (int y = rect.y(); y < rect.bottom(); ++y) {
    const uint8_t* in = src + y * stride + rect.x() * 4;
    for (int x = rect.x(); x < rect.right(); ++x, in += 4) {
      gfx::Point p = LogicalToPanel(gfx::Point(x, y), rotation, size_);
      Put(p.x(), p.y(), in[0], in[1], in[2]);
    }
  }
  return LogicalRectToPanel(rect, rotation, size_);
}

}  // namespace kosurf
