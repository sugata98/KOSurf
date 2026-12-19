// Copyright (C) 2026 Sugata Roy
// SPDX-License-Identifier: GPL-3.0-or-later
//
// The KOSurf Ozone platform: Chromium on a bare Linux framebuffer with evdev
// touch and buttons, for E Ink readers. Select it with --ozone-platform=KOSurf
// and run with --in-process-gpu --disable-gpu.

#include <memory>

#include "base/task/single_thread_task_runner.h"
#include "ui/base/cursor/cursor_factory.h"
#include "ui/base/ime/input_method_minimal.h"
#include "ui/display/types/native_display_delegate.h"
#include "ui/events/devices/device_data_manager.h"
#include "ui/events/ozone/device/device_manager.h"
#include "ui/events/ozone/evdev/event_factory_evdev.h"
#include "ui/events/ozone/layout/keyboard_layout_engine_manager.h"
#include "ui/events/ozone/layout/stub/stub_keyboard_layout_engine.h"
#include "ui/gfx/client_native_pixmap_factory.h"
#include "ui/ozone/common/bitmap_cursor_factory.h"
#include "ui/ozone/common/stub_client_native_pixmap_factory.h"
#include "ui/ozone/common/stub_overlay_manager.h"
#include "ui/ozone/platform/kosurf/framebuffer.h"
#include "ui/ozone/platform/kosurf/kosurf_display.h"
#include "ui/ozone/platform/kosurf/kosurf_screen.h"
#include "ui/ozone/platform/kosurf/kosurf_surface_factory.h"
#include "ui/ozone/platform/kosurf/kosurf_window.h"
#include "ui/ozone/platform/kosurf/touch_mapper.h"
#include "ui/ozone/public/gpu_platform_support_host.h"
#include "ui/ozone/public/ozone_platform.h"
#include "ui/ozone/public/system_input_injector.h"
#include "ui/platform_window/platform_window_init_properties.h"

namespace ui {

namespace {

class OzonePlatformKosurf : public OzonePlatform {
 public:
  OzonePlatformKosurf() = default;
  OzonePlatformKosurf(const OzonePlatformKosurf&) = delete;
  OzonePlatformKosurf& operator=(const OzonePlatformKosurf&) = delete;
  ~OzonePlatformKosurf() override = default;

  // OzonePlatform:
  SurfaceFactoryOzone* GetSurfaceFactoryOzone() override {
    return surface_factory_.get();
  }
  OverlayManagerOzone* GetOverlayManager() override {
    return overlay_manager_.get();
  }
  CursorFactory* GetCursorFactory() override { return cursor_factory_.get(); }
  InputController* GetInputController() override {
    return event_factory_->input_controller();
  }
  GpuPlatformSupportHost* GetGpuPlatformSupportHost() override {
    return gpu_platform_support_host_.get();
  }
  std::unique_ptr<SystemInputInjector> CreateSystemInputInjector() override {
    return event_factory_->CreateSystemInputInjector();
  }
  std::unique_ptr<PlatformWindow> CreatePlatformWindow(
      PlatformWindowDelegate* delegate,
      PlatformWindowInitProperties properties) override {
    return std::make_unique<kosurf::KosurfWindow>(delegate);
  }
  std::unique_ptr<display::NativeDisplayDelegate> CreateNativeDisplayDelegate()
      override {
    return nullptr;
  }
  std::unique_ptr<PlatformScreen> CreateScreen() override {
    return std::make_unique<kosurf::KosurfScreen>();
  }
  void InitScreen(PlatformScreen* screen) override {}
  std::unique_ptr<InputMethod> CreateInputMethod(
      ImeKeyEventDispatcher* ime_key_event_dispatcher,
      gfx::AcceleratedWidget widget) override {
    return std::make_unique<InputMethodMinimal>(ime_key_event_dispatcher);
  }
  bool IsWindowCompositingSupported() const override { return false; }

  bool InitializeUI(const InitParams& params) override {
    // The browser process needs the panel size before the compositor opens
    // the framebuffer.
    kosurf::SetPanelSize(kosurf::Framebuffer::ProbeSize());

    // TouchMapper registers before Aura initializes the input device list.
    DeviceDataManager::CreateInstance();
    device_manager_ = CreateDeviceManager();
    keyboard_layout_engine_ = std::make_unique<StubKeyboardLayoutEngine>();
    KeyboardLayoutEngineManager::SetKeyboardLayoutEngine(
        keyboard_layout_engine_.get());
    // E Ink readers have no pointer, so there is no cursor.
    event_factory_ = std::make_unique<EventFactoryEvdev>(
        /*cursor=*/nullptr, device_manager_.get(),
        KeyboardLayoutEngineManager::GetKeyboardLayoutEngine());
    // content_shell can attach the first window before the Ozone hook.
    event_factory_->SetUserInputTaskRunner(
        base::SingleThreadTaskRunner::GetCurrentDefault());
    touch_mapper_ = std::make_unique<kosurf::TouchMapper>();

    overlay_manager_ = std::make_unique<StubOverlayManager>();
    cursor_factory_ = std::make_unique<BitmapCursorFactory>();
    gpu_platform_support_host_.reset(CreateStubGpuPlatformSupportHost());
    if (!surface_factory_)
      surface_factory_ = std::make_unique<kosurf::KosurfSurfaceFactory>();
    return true;
  }

  void InitializeGPU(const InitParams& params) override {
    if (!surface_factory_)
      surface_factory_ = std::make_unique<kosurf::KosurfSurfaceFactory>();
    if (!overlay_manager_)
      overlay_manager_ = std::make_unique<StubOverlayManager>();
  }

  void PostCreateMainMessageLoop(
      base::OnceCallback<void()> shutdown_cb,
      scoped_refptr<base::SingleThreadTaskRunner> user_input_task_runner)
      override {
    if (!user_input_task_runner)
      return;
    event_factory_->SetUserInputTaskRunner(std::move(user_input_task_runner));
  }

 private:
  std::unique_ptr<DeviceManager> device_manager_;
  std::unique_ptr<KeyboardLayoutEngine> keyboard_layout_engine_;
  std::unique_ptr<EventFactoryEvdev> event_factory_;
  std::unique_ptr<kosurf::TouchMapper> touch_mapper_;
  std::unique_ptr<kosurf::KosurfSurfaceFactory> surface_factory_;
  std::unique_ptr<OverlayManagerOzone> overlay_manager_;
  std::unique_ptr<CursorFactory> cursor_factory_;
  std::unique_ptr<GpuPlatformSupportHost> gpu_platform_support_host_;
};

}  // namespace

OzonePlatform* CreateOzonePlatformKosurf() {
  return new OzonePlatformKosurf();
}

gfx::ClientNativePixmapFactory* CreateClientNativePixmapFactoryKosurf() {
  return CreateStubClientNativePixmapFactory();
}

}  // namespace ui
