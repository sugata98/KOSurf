// Copyright (C) 2026 Sugata Roy
// SPDX-License-Identifier: GPL-3.0-or-later

#include "kosurf/shell/page_keyboard.h"

#include <tuple>

#include "base/functional/callback_helpers.h"
#include "base/logging.h"
#include "base/strings/utf_string_conversions.h"
#include "base/time/time.h"
#include "content/public/browser/render_frame_host.h"
#include "content/public/browser/web_contents.h"
#include "content/public/common/isolated_world_ids.h"
#include "ui/aura/window.h"
#include "ui/aura/window_tree_host.h"
#include "ui/base/ime/input_method.h"
#include "ui/base/ime/text_input_client.h"
#include "ui/base/ime/text_input_type.h"
#include "ui/events/event.h"
#include "ui/events/keycodes/dom/dom_code.h"

namespace kosurf {

namespace {

constexpr base::TimeDelta kHideDelay = base::Milliseconds(250);

// Keeps the field in view once the page has shrunk to make room.
constexpr char kScrollFieldIntoView[] = R"JS((function() {
  var field = document.activeElement;
  if (!field) return;
  var go = function() { field.scrollIntoView({block: 'center'}); };
  addEventListener('resize', go, {once: true});
  setTimeout(go, 300);
})())JS";

constexpr char kBlurField[] =
    "document.activeElement && document.activeElement.blur()";

}  // namespace

PageKeyboard::PageKeyboard(aura::WindowTreeHost* host,
                           content::BrowserContext* context,
                           Delegate* delegate)
    : input_method_(host->GetInputMethod()),
      delegate_(delegate),
      view_(std::make_unique<Toolbar>(context, this, "keyboard.html")) {
  input_method_->AddObserver(this);
}

PageKeyboard::~PageKeyboard() {
  if (input_method_)
    input_method_->RemoveObserver(this);
}

aura::Window* PageKeyboard::native_view() {
  return view_->native_view();
}

// static
std::optional<PageKeyboard::KeyStroke> PageKeyboard::StrokeFor(char16_t c) {
  KeyStroke s;
  s.key = ui::DomKey::FromCharacter(c);
  if (c >= 'a' && c <= 'z') {
    s.code = static_cast<ui::KeyboardCode>(ui::VKEY_A + (c - 'a'));
  } else if (c >= 'A' && c <= 'Z') {
    s.code = static_cast<ui::KeyboardCode>(ui::VKEY_A + (c - 'A'));
    s.flags = ui::EF_SHIFT_DOWN;
  } else if (c >= '0' && c <= '9') {
    s.code = static_cast<ui::KeyboardCode>(ui::VKEY_0 + (c - '0'));
  } else {
    switch (c) {
      case ' ': s.code = ui::VKEY_SPACE; break;
      case '.': s.code = ui::VKEY_OEM_PERIOD; break;
      case ',': s.code = ui::VKEY_OEM_COMMA; break;
      case '-': s.code = ui::VKEY_OEM_MINUS; break;
      case '/': s.code = ui::VKEY_OEM_2; break;
      case '?': s.code = ui::VKEY_OEM_2; s.flags = ui::EF_SHIFT_DOWN; break;
      case '@': s.code = ui::VKEY_2; s.flags = ui::EF_SHIFT_DOWN; break;
      case ':': s.code = ui::VKEY_OEM_1; s.flags = ui::EF_SHIFT_DOWN; break;
      case ';': s.code = ui::VKEY_OEM_1; break;
      case '#': s.code = ui::VKEY_3; s.flags = ui::EF_SHIFT_DOWN; break;
      case '&': s.code = ui::VKEY_7; s.flags = ui::EF_SHIFT_DOWN; break;
      case '=': s.code = ui::VKEY_OEM_PLUS; break;
      case '%': s.code = ui::VKEY_5; s.flags = ui::EF_SHIFT_DOWN; break;
      case '_': s.code = ui::VKEY_OEM_MINUS; s.flags = ui::EF_SHIFT_DOWN; break;
      case '+': s.code = ui::VKEY_OEM_PLUS; s.flags = ui::EF_SHIFT_DOWN; break;
      case '!': s.code = ui::VKEY_1; s.flags = ui::EF_SHIFT_DOWN; break;
      case '$': s.code = ui::VKEY_4; s.flags = ui::EF_SHIFT_DOWN; break;
      case '*': s.code = ui::VKEY_8; s.flags = ui::EF_SHIFT_DOWN; break;
      case '(': s.code = ui::VKEY_9; s.flags = ui::EF_SHIFT_DOWN; break;
      case ')': s.code = ui::VKEY_0; s.flags = ui::EF_SHIFT_DOWN; break;
      case '[': s.code = ui::VKEY_OEM_4; break;
      case ']': s.code = ui::VKEY_OEM_6; break;
      case '~': s.code = ui::VKEY_OEM_3; s.flags = ui::EF_SHIFT_DOWN; break;
      case '\'': s.code = ui::VKEY_OEM_7; break;
      case '<': s.code = ui::VKEY_OEM_COMMA; s.flags = ui::EF_SHIFT_DOWN; break;
      case '>': s.code = ui::VKEY_OEM_PERIOD; s.flags = ui::EF_SHIFT_DOWN; break;
      case '|': s.code = ui::VKEY_OEM_5; s.flags = ui::EF_SHIFT_DOWN; break;
      case '^': s.code = ui::VKEY_6; s.flags = ui::EF_SHIFT_DOWN; break;
      case '"': s.code = ui::VKEY_OEM_7; s.flags = ui::EF_SHIFT_DOWN; break;
      default: return std::nullopt;
    }
  }
  return s;
}

void PageKeyboard::OnTextInputStateChanged(const ui::TextInputClient* client) {
  const ui::TextInputType type =
      client ? client->GetTextInputType() : ui::TEXT_INPUT_TYPE_NONE;
  const bool field = type != ui::TEXT_INPUT_TYPE_NONE;
  if (type != last_type_) {
    // Says when a page field gains or loses focus, for keyboard reports.
    LOG(INFO) << "KOSurf: text input type " << static_cast<int>(type);
    last_type_ = type;
  }
  if (field) {
    hide_timer_.Stop();
    if (!visible_) {
      SetVisible(true);
      RunInFocusedFrame(kScrollFieldIntoView);
    }
  } else if (visible_ && !hide_timer_.IsRunning()) {
    hide_timer_.Start(FROM_HERE, kHideDelay,
                      base::BindOnce(&PageKeyboard::SetVisible,
                                     base::Unretained(this), false));
  }
}

void PageKeyboard::OnInputMethodDestroyed(const ui::InputMethod* input_method) {
  if (input_method == input_method_)
    input_method_ = nullptr;
}

void PageKeyboard::OnToolbarCommand(const std::string& command,
                                    const std::string& argument) {
  if (command == "key") {
    Type(base::UTF8ToUTF16(argument));
  } else if (command == "delete") {
    Press({ui::VKEY_BACK, 0, ui::DomKey::BACKSPACE});
  } else if (command == "enter") {
    Press({ui::VKEY_RETURN, 0, ui::DomKey::ENTER});
  } else if (command == "hide") {
    Dismiss();
  }
}

void PageKeyboard::Dismiss() {
  hide_timer_.Stop();
  RunInFocusedFrame(kBlurField);
  SetVisible(false);
}

void PageKeyboard::SetVisible(bool visible) {
  if (visible_ == visible)
    return;
  visible_ = visible;
  delegate_->OnPageKeyboardVisibilityChanged(visible);
}

void PageKeyboard::Type(const std::u16string& text) {
  for (char16_t c : text) {
    if (auto stroke = StrokeFor(c))
      Press(*stroke);
  }
}

void PageKeyboard::Press(const KeyStroke& stroke) {
  if (!input_method_)
    return;
  // Through the input method, as a hardware key would go: the page gets
  // keydown, the character (inserted by the input method) and keyup.
  const base::TimeTicks now = base::TimeTicks::Now();
  ui::KeyEvent down(ui::EventType::kKeyPressed, stroke.code,
                    ui::DomCode::NONE, stroke.flags, stroke.key, now);
  std::ignore = input_method_->DispatchKeyEvent(&down);
  ui::KeyEvent up(ui::EventType::kKeyReleased, stroke.code, ui::DomCode::NONE,
                  stroke.flags, stroke.key, now);
  std::ignore = input_method_->DispatchKeyEvent(&up);
}

void PageKeyboard::RunInFocusedFrame(const char* script) {
  content::WebContents* page = delegate_->PageForKeyboard();
  content::RenderFrameHost* frame = page ? page->GetFocusedFrame() : nullptr;
  if (!frame)
    return;
  frame->ExecuteJavaScriptInIsolatedWorld(
      base::UTF8ToUTF16(script), base::NullCallback(),
      content::ISOLATED_WORLD_ID_CONTENT_END);
}

}  // namespace kosurf
