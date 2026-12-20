// Copyright (C) 2026 Sugata Roy
// SPDX-License-Identifier: GPL-3.0-or-later

#include "kosurf/shell/toolbar.h"

#include "base/strings/escape.h"
#include "base/strings/utf_string_conversions.h"
#include "content/public/browser/navigation_controller.h"
#include "content/public/browser/web_contents.h"
#include "kosurf/shell/library.h"
#include "net/base/filename_util.h"
#include "ui/aura/window.h"

namespace kosurf {

namespace {

constexpr char kPrefix[] = "kosurf:";

std::string Flag(bool value) {
  return value ? "1" : "0";
}

}  // namespace

Toolbar::Toolbar(content::BrowserContext* context,
                 Delegate* delegate,
                 std::string_view page)
    : delegate_(delegate),
      page_(net::FilePathToFileURL(Library::UiDir().Append(page))) {
  contents_ =
      content::WebContents::Create(content::WebContents::CreateParams(context));
  // The rotation chooser overlays the page without resizing its viewport.
  if (page == "toolbar.html")
    contents_->SetPageBaseBackgroundColor(SK_ColorTRANSPARENT);
  Observe(contents_.get());
  contents_->GetController().LoadURL(page_, content::Referrer(),
                                     ui::PAGE_TRANSITION_AUTO_TOPLEVEL,
                                     std::string());
}

Toolbar::~Toolbar() = default;

aura::Window* Toolbar::native_view() {
  return contents_->GetNativeView();
}

// static
std::string Toolbar::EncodeState(const State& s) {
  auto enc = [](const std::string& v) {
    return base::EscapeQueryParamValue(v, /*use_plus=*/false);
  };
  return "title=" + enc(base::UTF16ToUTF8(s.title)) +
         "&url=" + enc(s.url.spec()) + "&back=" + Flag(s.can_go_back) +
         "&forward=" + Flag(s.can_go_forward) +
         (s.picker_open ? "&picker=1" : "") +
         "&loading=" + Flag(s.loading) + "&menu=" + Flag(s.menu_open) +
         "&orientation=" + enc(s.orientation) + "&article=" + enc(s.article);
}

void Toolbar::SetState(const State& state) {
  if (has_state_ && state == state_)
    return;
  state_ = state;
  has_state_ = true;
  GURL::Replacements replace;
  const std::string ref = EncodeState(state);
  replace.SetRefStr(ref);
  content::NavigationController::LoadURLParams params(
      page_.ReplaceComponents(replace));
  params.transition_type = ui::PAGE_TRANSITION_AUTO_TOPLEVEL;
  params.should_replace_current_entry = true;
  contents_->GetController().LoadURLWithParams(params);
}

// static
bool Toolbar::ParseCommand(const std::u16string& title,
                           std::string* sequence,
                           std::string* command,
                           std::string* argument) {
  const std::string text = base::UTF16ToUTF8(title);
  if (!text.starts_with(kPrefix))
    return false;
  const std::string rest = text.substr(sizeof(kPrefix) - 1);
  const size_t a = rest.find(':');
  if (a == std::string::npos || a == 0)
    return false;
  *sequence = rest.substr(0, a);
  const size_t b = rest.find(':', a + 1);
  *command = rest.substr(a + 1, b == std::string::npos ? std::string::npos
                                                       : b - a - 1);
  *argument = b == std::string::npos
                  ? std::string()
                  : base::UnescapeBinaryURLComponent(rest.substr(b + 1));
  return !command->empty();
}

void Toolbar::TitleWasSet(content::NavigationEntry* entry) {
  std::string sequence, command, argument;
  if (!ParseCommand(contents_->GetTitle(), &sequence, &command, &argument))
    return;
  if (sequence == last_sequence_)
    return;  // The same request reported twice.
  last_sequence_ = sequence;
  delegate_->OnToolbarCommand(command, argument);
}

}  // namespace kosurf
