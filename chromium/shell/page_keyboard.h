// Copyright (C) 2026 Sugata Roy
// SPDX-License-Identifier: GPL-3.0-or-later
//
// The keyboard for text fields on web pages. The Kobo offers its keyboard
// only inside Nickel and Chromium's is ChromeOS-only, so KOSurf shows its
// own (ui/keyboard.html) along the bottom of the panel whenever a field on
// the page has focus, and types each key into it as a real key press.
//
// Tapping the keyboard never takes focus from the page: in this shell,
// focus moves only when KOSurf moves it, so the field keeps its caret.

#ifndef KOSURF_SHELL_PAGE_KEYBOARD_H_
#define KOSURF_SHELL_PAGE_KEYBOARD_H_

#include <memory>
#include <optional>
#include <string>

#include "base/memory/raw_ptr.h"
#include "base/timer/timer.h"
#include "kosurf/shell/toolbar.h"
#include "ui/base/ime/input_method_observer.h"
#include "ui/base/ime/text_input_type.h"
#include "ui/events/keycodes/dom/dom_key.h"
#include "ui/events/keycodes/keyboard_codes.h"

namespace aura {
class Window;
class WindowTreeHost;
}  // namespace aura

namespace content {
class BrowserContext;
class WebContents;
}  // namespace content

namespace ui {
class InputMethod;
}

namespace kosurf {

class PageKeyboard : public ui::InputMethodObserver, public Toolbar::Delegate {
 public:
  // Height of ui/keyboard.html in DIPs: five rows of 96 px keys, 8 px gaps,
  // 16 px padding above and below, and the 2 px rule along its top.
  static constexpr int kHeight = 5 * 96 + 4 * 8 + 2 * 16 + 2;

  class Delegate {
   public:
    virtual void OnPageKeyboardVisibilityChanged(bool visible) = 0;
    // The page being read: the one whose fields the keyboard types into.
    virtual content::WebContents* PageForKeyboard() = 0;

   protected:
    virtual ~Delegate() = default;
  };

  // One key press, as a hardware keyboard with a US layout would send it.
  struct KeyStroke {
    ui::KeyboardCode code = ui::VKEY_UNKNOWN;
    int flags = 0;
    ui::DomKey key;
  };

  PageKeyboard(aura::WindowTreeHost* host,
               content::BrowserContext* context,
               Delegate* delegate);
  PageKeyboard(const PageKeyboard&) = delete;
  PageKeyboard& operator=(const PageKeyboard&) = delete;
  ~PageKeyboard() override;

  aura::Window* native_view();
  bool visible() const { return visible_; }

  // Puts the keyboard away and takes focus off the field, so tapping the
  // field again brings the keyboard back.
  void Dismiss();

  // The key press for one character. Exposed for tests.
  static std::optional<KeyStroke> StrokeFor(char16_t c);

  // ui::InputMethodObserver:
  void OnFocus() override {}
  void OnBlur() override {}
  void OnCaretBoundsChanged(const ui::TextInputClient* client) override {}
  void OnTextInputStateChanged(const ui::TextInputClient* client) override;
  void OnInputMethodDestroyed(const ui::InputMethod* input_method) override;

  // Toolbar::Delegate (commands from ui/keyboard.html):
  void OnToolbarCommand(const std::string& command,
                        const std::string& argument) override;

 private:
  void SetVisible(bool visible);
  void Type(const std::u16string& text);
  void Press(const KeyStroke& stroke);
  void RunInFocusedFrame(const char* script);

  raw_ptr<ui::InputMethod> input_method_;
  raw_ptr<Delegate> delegate_;
  std::unique_ptr<Toolbar> view_;
  bool visible_ = false;
  ui::TextInputType last_type_ = ui::TEXT_INPUT_TYPE_NONE;
  // Focus moving from one field to the next passes through "no field"; wait
  // briefly before hiding so the keyboard does not flash off and on.
  base::OneShotTimer hide_timer_;
};

}  // namespace kosurf

#endif  // KOSURF_SHELL_PAGE_KEYBOARD_H_
