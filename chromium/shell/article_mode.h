// Copyright (C) 2026 Sugata Roy
// SPDX-License-Identifier: GPL-3.0-or-later
//
// Article mode: while it is on, every web page and saved page is set in
// KOSurf's reading format (ui/article.js) as soon as its text is in, and
// set back when it is turned off. The choice is kept in data/article-mode.

#ifndef KOSURF_SHELL_ARTICLE_MODE_H_
#define KOSURF_SHELL_ARTICLE_MODE_H_

#include <string>

#include "base/functional/callback.h"
#include "base/memory/weak_ptr.h"
#include "content/public/browser/web_contents_observer.h"
#include "url/gurl.h"

namespace kosurf {

class ArticleMode : public content::WebContentsObserver {
 public:
  explicit ArticleMode(base::OnceClosure loaded);
  ArticleMode(const ArticleMode&) = delete;
  ArticleMode& operator=(const ArticleMode&) = delete;
  ~ArticleMode() override;

  // Follows `contents`, the page being read (or nothing).
  void Track(content::WebContents* contents);

  bool enabled() const { return enabled_; }
  // Turns the mode on or off, for the page on screen and those to come.
  void SetEnabled(bool enabled);
  // "on", "off", or "na" for a page it does not apply to.
  std::string StateFor(const GURL& url) const;

  // The call that sets a page in the format, or back. Exposed for tests.
  static std::string CallFor(bool on);

  // content::WebContentsObserver:
  void DOMContentLoaded(content::RenderFrameHost* frame) override;
  void DidFinishLoad(content::RenderFrameHost* frame,
                     const GURL& url) override;

 private:
  void OnLoaded(std::string script, bool enabled);
  void Apply(content::RenderFrameHost* frame, bool on);

  std::u16string script_;
  base::OnceClosure loaded_;
  bool user_changed_ = false;
  bool enabled_ = false;
  base::WeakPtrFactory<ArticleMode> weak_factory_{this};
};

}  // namespace kosurf

#endif  // KOSURF_SHELL_ARTICLE_MODE_H_
