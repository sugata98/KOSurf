// Copyright (C) 2026 Sugata Roy
// SPDX-License-Identifier: GPL-3.0-or-later
//
// Software-only surfaces: the compositor draws each frame into a CPU canvas,
// which is copied to the framebuffer and reported to the E Ink library.
// There is no GPU. Pages that ask for WebGL get off-screen surfaces drawn by
// SwiftShader on the CPU; nothing on screen goes through GL.

#ifndef UI_OZONE_PLATFORM_KOSURF_KOSURF_SURFACE_FACTORY_H_
#define UI_OZONE_PLATFORM_KOSURF_KOSURF_SURFACE_FACTORY_H_

#include <memory>
#include <vector>

#include "ui/ozone/public/gl_ozone.h"
#include "ui/ozone/public/surface_factory_ozone.h"

namespace kosurf {

class KosurfSurfaceFactory : public ui::SurfaceFactoryOzone {
 public:
  KosurfSurfaceFactory();
  KosurfSurfaceFactory(const KosurfSurfaceFactory&) = delete;
  KosurfSurfaceFactory& operator=(const KosurfSurfaceFactory&) = delete;
  ~KosurfSurfaceFactory() override;

  // ui::SurfaceFactoryOzone:
  std::vector<gl::GLImplementationParts> GetAllowedGLImplementations() override;
  ui::GLOzone* GetGLOzone(
      const gl::GLImplementationParts& implementation) override;
  std::unique_ptr<ui::SurfaceOzoneCanvas> CreateCanvasForWidget(
      gfx::AcceleratedWidget widget) override;

 private:
  std::unique_ptr<ui::GLOzone> swiftshader_;
};

}  // namespace kosurf

#endif  // UI_OZONE_PLATFORM_KOSURF_KOSURF_SURFACE_FACTORY_H_
