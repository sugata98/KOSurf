// Copyright (C) 2026 Sugata Roy
// SPDX-License-Identifier: GPL-3.0-or-later
//
// One of KOSurf's own pages in its own web view: the toolbar
// (ui/toolbar.html) or the page keyboard (ui/keyboard.html). The page asks
// for actions by setting its title to "kosurf:<n>:<command>[:<argument>]"
// (ui/bridge.js), where <n> changes on every request and the argument is
// URI-encoded. The shell sends state back in the page's URL fragment, which
// the page reads on "hashchange".

#ifndef KOSURF_SHELL_TOOLBAR_H_
#define KOSURF_SHELL_TOOLBAR_H_

#include <memory>
#include <string>
#include <string_view>

#include "base/memory/raw_ptr.h"
#include "content/public/browser/web_contents_observer.h"
#include "url/gurl.h"

namespace aura {
class Window;
}

namespace content {
class BrowserContext;
class WebContents;
}  // namespace content

namespace kosurf {

class Toolbar : public content::WebContentsObserver {
 public:
  struct State {
    std::u16string title;
    GURL url;
    bool can_go_back = false;
    bool can_go_forward = false;
    bool loading = false;
    bool menu_open = false;
    bool picker_open = false;
    // "auto", "portrait" or "landscape" (see orientation.h).
    std::string orientation = "auto";
    // Article mode: "on", "off", or "na" where it does not apply (KOSurf's
    // own pages).
    std::string article = "na";

    bool operator==(const State&) const = default;
  };

  class Delegate {
   public:
    virtual void OnToolbarCommand(const std::string& command,
                                  const std::string& argument) = 0;

   protected:
    virtual ~Delegate() = default;
  };

  Toolbar(content::BrowserContext* context,
          Delegate* delegate,
          std::string_view page = "toolbar.html");
  Toolbar(const Toolbar&) = delete;
  Toolbar& operator=(const Toolbar&) = delete;
  ~Toolbar() override;

  aura::Window* native_view();
  void SetState(const State& state);

  // Parses "kosurf:<n>:<command>[:<argument>]" and decodes the argument.
  // Exposed for tests.
  static bool ParseCommand(const std::u16string& title,
                           std::string* sequence,
                           std::string* command,
                           std::string* argument);
  static std::string EncodeState(const State& state);

  // content::WebContentsObserver:
  void TitleWasSet(content::NavigationEntry* entry) override;

 private:
  std::unique_ptr<content::WebContents> contents_;
  raw_ptr<Delegate> delegate_;
  GURL page_;
  State state_;
  bool has_state_ = false;
  std::string last_sequence_;
};

}  // namespace kosurf

#endif  // KOSURF_SHELL_TOOLBAR_H_
