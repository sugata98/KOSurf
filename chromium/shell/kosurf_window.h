// Copyright (C) 2026 Sugata Roy
// SPDX-License-Identifier: GPL-3.0-or-later
//
// KOSurf's window: one full-panel host holding the toolbar on top and the
// page being read below. Replaces content_shell's own window code, so every
// virtual of ShellPlatformDelegate that depends on it is overridden here.

#ifndef KOSURF_SHELL_KOSURF_WINDOW_H_
#define KOSURF_SHELL_KOSURF_WINDOW_H_

#include <memory>
#include <string>
#include <vector>

#include "base/values.h"
#include "base/memory/raw_ptr.h"
#include "base/memory/weak_ptr.h"
#include "content/shell/browser/shell_platform_delegate.h"
#include "kosurf/shell/page_keyboard.h"
#include "kosurf/shell/page_keys.h"
#include "kosurf/shell/article_mode.h"
#include "kosurf/shell/reading.h"
#include "kosurf/shell/toolbar.h"
#include "ui/aura/window_observer.h"

namespace content {
class ShellPlatformDataAura;
}

namespace kosurf {

class PageFocus;

class ReaderWindow : public content::ShellPlatformDelegate,
                     public Toolbar::Delegate,
                     public PageKeys::Delegate,
                     public PageKeyboard::Delegate,
                     public aura::WindowObserver {
 public:
  // Toolbar height in DIPs (112 px at the default scale; see DESIGN.md).
  static constexpr int kToolbarHeight = 112;

  ReaderWindow();
  ReaderWindow(const ReaderWindow&) = delete;
  ReaderWindow& operator=(const ReaderWindow&) = delete;
  ~ReaderWindow() override;

  // content::ShellPlatformDelegate:
  void Initialize(const gfx::Size& default_window_size) override;
  void CreatePlatformWindow(content::Shell* shell,
                            const gfx::Size& initial_size) override;
  void CleanUp(content::Shell* shell) override;
  void SetContents(content::Shell* shell) override;
  void ResizeWebContent(content::Shell* shell,
                        const gfx::Size& content_size) override;
  void EnableUIControl(content::Shell* shell,
                       UIControl control,
                       bool is_enabled) override;
  void SetAddressBarURL(content::Shell* shell, const GURL& url) override;
  void SetIsLoading(content::Shell* shell, bool loading) override;
  void SetTitle(content::Shell* shell, const std::u16string& title) override;
  void MainFrameCreated(content::Shell* shell,
                        content::RenderFrameHost* main_frame) override;
  std::unique_ptr<content::JavaScriptDialogManager>
  CreateJavaScriptDialogManager(content::Shell* shell) override;
  bool DestroyShell(content::Shell* shell) override;
  gfx::NativeWindow GetNativeWindow(content::Shell* shell) override;

  // Toolbar::Delegate:
  void OnToolbarCommand(const std::string& command,
                        const std::string& argument) override;

  // PageKeys::Delegate:
  void TurnPage(int direction) override;
  bool IsFullscreen() const override;
  void ExitFullscreen() override;
  void OnPageScrolled() override;
  void OnPowerKey() override;

  // PageKeyboard::Delegate:
  void OnPageKeyboardVisibilityChanged(bool visible) override;
  content::WebContents* PageForKeyboard() override;

  // aura::WindowObserver:
  void OnWindowBoundsChanged(aura::Window* window,
                             const gfx::Rect& old_bounds,
                             const gfx::Rect& new_bounds,
                             ui::PropertyChangeReason reason) override;

 private:
  void Layout();
  void UpdateToolbar();
  void StartCommandScript();
  void TapFirstField();
  void TapAt(base::Value point);
  // Saves are done; flush cookies and exit (see .cc).
  void Leave();
  // Leaves a note for the launcher (see kobo/README.md), then closes.
  void HandBack(const std::string& reason, const GURL& url);
  void SetMenuOpen(bool open, bool picker = false);
  void SetFullscreen(bool fullscreen);
  content::WebContents* active_contents() const;

  std::unique_ptr<content::ShellPlatformDataAura> platform_;
  // Child of the host's root window, sized to it; holds the two views.
  std::unique_ptr<aura::Window> container_;
  std::unique_ptr<Toolbar> toolbar_;
  std::unique_ptr<PageKeys> page_keys_;
  std::unique_ptr<PageKeyboard> page_keyboard_;
  std::unique_ptr<Reading> reading_;
  std::unique_ptr<ArticleMode> article_;

  // Windows in the order they were opened; the last one is shown.
  std::vector<raw_ptr<content::Shell>> shells_;
  std::unique_ptr<PageFocus> page_focus_;

  bool fullscreen_ = false;
  bool menu_open_ = false;
  bool picker_open_ = false;
  bool handing_back_ = false;

  base::WeakPtrFactory<ReaderWindow> weak_factory_{this};
};

}  // namespace kosurf

#endif  // KOSURF_SHELL_KOSURF_WINDOW_H_
