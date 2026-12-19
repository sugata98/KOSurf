// Copyright (C) 2026 Sugata Roy
// SPDX-License-Identifier: GPL-3.0-or-later
//
// Remembers where you stopped on the page you are reading and puts you back
// there next time. A page is measured when you turn a page or stop
// scrolling (after a moment of quiet), when you leave it, when the menu
// opens and before kosurf closes. Positions are kept in Positions.

#ifndef KOSURF_SHELL_READING_H_
#define KOSURF_SHELL_READING_H_

#include <optional>
#include <string>

#include "base/functional/callback.h"
#include "base/memory/weak_ptr.h"
#include "base/timer/timer.h"
#include "base/values.h"
#include "content/public/browser/web_contents_observer.h"
#include "kosurf/shell/positions.h"
#include "url/gurl.h"

namespace kosurf {

class Reading : public content::WebContentsObserver {
 public:
  Reading();
  Reading(const Reading&) = delete;
  Reading& operator=(const Reading&) = delete;
  ~Reading() override;

  // Follows `contents`, the page being read (or nothing).
  void Track(content::WebContents* contents);

  // Measures the page after a moment of quiet.
  void SaveSoon();
  // Measures the page now; `done` runs once that is recorded, or after a
  // short wait if the page does not answer.
  void SaveNow(base::OnceClosure done = base::OnceClosure());

  // Whether a page's position is worth keeping: web pages and saved files,
  // not kosurf's own pages.
  static bool ShouldTrack(const GURL& url);
  // Turns the measuring script's answer into a position. Exposed for tests.
  static std::optional<Positions::Position> FromMeasurement(
      const base::Value& result,
      double now);
  // The script that scrolls back to `position`. Exposed for tests.
  static std::string RestoreScript(const Positions::Position& position);

  // content::WebContentsObserver:
  void DidStartNavigation(content::NavigationHandle* navigation) override;
  void DidFinishLoad(content::RenderFrameHost* frame,
                     const GURL& url) override;

 private:
  void OnMeasured(const GURL& url, base::OnceClosure done, base::Value result);

  base::OneShotTimer save_timer_;
  base::WeakPtrFactory<Reading> weak_factory_{this};
};

}  // namespace kosurf

#endif  // KOSURF_SHELL_READING_H_
