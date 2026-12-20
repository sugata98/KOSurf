// Copyright (C) 2026 Sugata Roy
// SPDX-License-Identifier: GPL-3.0-or-later

#include "ui/ozone/platform/kosurf/kosurf_surface_factory.h"

#include "base/logging.h"
#include "skia/ext/legacy_display_globals.h"
#include "third_party/skia/include/core/SkCanvas.h"
#include "third_party/skia/include/core/SkImageInfo.h"
#include "third_party/skia/include/core/SkPixmap.h"
#include "third_party/skia/include/core/SkSurface.h"
#include "ui/gfx/geometry/rect.h"
#include "ui/gfx/vsync_provider.h"
#include "ui/gl/gl_display.h"
#include "ui/gl/gl_implementation.h"
#include "ui/gl/gl_surface_egl.h"
#include "ui/gl/init/gl_factory.h"
#include "ui/ozone/platform/kosurf/eink_bridge.h"
#include "ui/ozone/platform/kosurf/framebuffer.h"
#include "ui/ozone/platform/kosurf/kosurf_display.h"
#include "ui/ozone/common/egl_util.h"
#include "ui/ozone/common/gl_ozone_egl.h"
#include "ui/ozone/public/surface_ozone_canvas.h"

namespace kosurf {

namespace {

class FramebufferCanvas : public ui::SurfaceOzoneCanvas {
 public:
  explicit FramebufferCanvas(std::unique_ptr<Framebuffer> fb)
      : fb_(std::move(fb)) {
    EinkBridge::Get().Open(fb_->fd());
  }
  FramebufferCanvas(const FramebufferCanvas&) = delete;
  FramebufferCanvas& operator=(const FramebufferCanvas&) = delete;
  ~FramebufferCanvas() override { EinkBridge::Get().Close(); }

  // ui::SurfaceOzoneCanvas:
  SkCanvas* GetCanvas() override {
    return surface_ ? surface_->getCanvas() : nullptr;
  }

  void ResizeCanvas(const gfx::Size& viewport_size, float scale) override {
    if (surface_ && size_ == viewport_size)
      return;
    size_ = viewport_size;
    SkSurfaceProps props = skia::LegacyDisplayGlobals::GetSkSurfaceProps();
    // Skia's N32 is BGRA on Linux; spell it out so Blit() can rely on it.
    surface_ = SkSurfaces::Raster(
        SkImageInfo::Make(size_.width(), size_.height(),
                          kBGRA_8888_SkColorType, kPremul_SkAlphaType),
        &props);
    if (surface_)
      surface_->getCanvas()->clear(SK_ColorWHITE);
    next_present_is_full_ = true;
  }

  void PresentCanvas(const gfx::Rect& damage) override {
    if (!surface_)
      return;
    // While a rotation is in progress the compositor may still deliver a
    // frame of the old size; drawing it rotated would scramble the panel.
    if (size_ != LogicalSize())
      return;

    gfx::Rect rect = next_present_is_full_ ? gfx::Rect(size_) : damage;
    next_present_is_full_ = false;

    SkPixmap pixels;
    if (!surface_->peekPixels(&pixels))
      return;
    gfx::Rect panel_rect = fb_->Blit(
        static_cast<const uint8_t*>(pixels.addr()), pixels.rowBytes(), size_,
        rect, CurrentRotation());
    EinkBridge::Get().Damage(panel_rect);
  }

  std::unique_ptr<gfx::VSyncProvider> CreateVSyncProvider() override {
    return nullptr;
  }

 private:
  std::unique_ptr<Framebuffer> fb_;
  sk_sp<SkSurface> surface_;
  gfx::Size size_;
  bool next_present_is_full_ = true;
};

// GL for pages only: ANGLE over SwiftShader, into off-screen buffers. The
// screen itself is never a GL surface, so there is no view surface to give.
class OffscreenGLOzone : public ui::GLOzoneEGL {
 public:
  OffscreenGLOzone() = default;
  OffscreenGLOzone(const OffscreenGLOzone&) = delete;
  OffscreenGLOzone& operator=(const OffscreenGLOzone&) = delete;
  ~OffscreenGLOzone() override = default;

  // ui::GLOzone:
  scoped_refptr<gl::GLSurface> CreateViewGLSurface(
      gl::GLDisplay* display,
      gfx::AcceleratedWidget window) override {
    return nullptr;
  }

  scoped_refptr<gl::GLSurface> CreateOffscreenGLSurface(
      gl::GLDisplay* display,
      const gfx::Size& size) override {
    return gl::InitializeGLSurface(
        base::MakeRefCounted<gl::PbufferGLSurfaceEGL>(
            display->GetAs<gl::GLDisplayEGL>(), size));
  }

 protected:
  // ui::GLOzoneEGL:
  gl::EGLDisplayPlatform GetNativeDisplay() override {
    return gl::EGLDisplayPlatform(EGL_DEFAULT_DISPLAY);
  }

  bool LoadGLES2Bindings(
      const gl::GLImplementationParts& implementation) override {
    return ui::LoadDefaultEGLGLES2Bindings(implementation);
  }
};

}  // namespace

KosurfSurfaceFactory::KosurfSurfaceFactory()
    : swiftshader_(std::make_unique<OffscreenGLOzone>()) {}
KosurfSurfaceFactory::~KosurfSurfaceFactory() = default;

std::vector<gl::GLImplementationParts>
KosurfSurfaceFactory::GetAllowedGLImplementations() {
  // No GPU. The screen is drawn by Skia on the CPU; ANGLE, backed by
  // SwiftShader, is offered only so pages can use WebGL.
  return {gl::GLImplementationParts(gl::kGLImplementationEGLANGLE)};
}

ui::GLOzone* KosurfSurfaceFactory::GetGLOzone(
    const gl::GLImplementationParts& implementation) {
  return implementation.gl == gl::kGLImplementationEGLANGLE
             ? swiftshader_.get()
             : nullptr;
}

std::unique_ptr<ui::SurfaceOzoneCanvas>
KosurfSurfaceFactory::CreateCanvasForWidget(gfx::AcceleratedWidget widget) {
  std::unique_ptr<Framebuffer> fb = Framebuffer::Open();
  if (!fb) {
    LOG(ERROR) << "KOSurf: no framebuffer; nothing will be shown.";
    return nullptr;
  }
  return std::make_unique<FramebufferCanvas>(std::move(fb));
}

}  // namespace kosurf
