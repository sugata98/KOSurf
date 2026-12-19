// Copyright (C) 2026 Sugata Roy
// SPDX-License-Identifier: GPL-3.0-or-later

#include "kosurf/shell/reading.h"

#include <algorithm>
#include <utility>

#include "base/files/file_path.h"
#include "base/functional/bind.h"
#include "base/functional/callback_helpers.h"
#include "base/json/json_writer.h"
#include "base/strings/string_number_conversions.h"
#include "base/strings/utf_string_conversions.h"
#include "base/task/sequenced_task_runner.h"
#include "base/time/time.h"
#include "content/public/browser/navigation_handle.h"
#include "content/public/browser/render_frame_host.h"
#include "content/public/browser/web_contents.h"
#include "content/public/common/isolated_world_ids.h"
#include "kosurf/shell/library.h"
#include "net/base/filename_util.h"

namespace kosurf {

namespace {

constexpr base::TimeDelta kQuiet = base::Milliseconds(1500);
constexpr base::TimeDelta kAnswerWait = base::Milliseconds(600);

// Finds what scrolls the page (the page itself, or the box under the middle
// of the screen, as many generated pages scroll inside a box) and reports
// where it stands. The same rule as turning a page.
constexpr char kMeasure[] = R"JS((function() {
  var page = document.scrollingElement || document.documentElement;
  function scrolls(el) {
    if (!el || el.scrollHeight <= el.clientHeight + 1) return false;
    if (el === page) return true;
    var y = getComputedStyle(el).overflowY;
    return y === 'auto' || y === 'scroll';
  }
  var el = document.elementFromPoint(innerWidth / 2, innerHeight / 2);
  while (el && !scrolls(el)) el = el.parentElement;
  el = el || page;
  var path = [];
  if (el !== page) {
    for (var e = el; e && e !== document.body && e.parentElement;
         e = e.parentElement) {
      path.unshift(Array.prototype.indexOf.call(e.parentElement.children, e));
    }
  }
  var client = el === page ? innerHeight : el.clientHeight;
  return {top: Math.round(el.scrollTop), client: client,
          height: el.scrollHeight, scroller: path.join('/')};
})())JS";

// Scrolls back as far as the page allows, and keeps going for about three
// seconds while the page builds itself. Stops as soon as you scroll, and
// leaves the page alone if the browser's own history already placed it.
constexpr char kRestore[] = R"JS((function(top, path) {
  var page = document.scrollingElement || document.documentElement;
  function find() {
    if (!path) return page;
    var el = document.body;
    var steps = path.split('/');
    for (var i = 0; i < steps.length && el; i++) el = el.children[+steps[i]];
    return el || null;
  }
  var tries = 0, last = -1;
  (function attempt() {
    var el = find();
    if (el) {
      if (last < 0 && el.scrollTop > 4) return;
      if (last >= 0 && Math.abs(el.scrollTop - last) > 4) return;
      var max = Math.max(el.scrollHeight - el.clientHeight, 0);
      el.scrollTop = Math.min(top, max);
      last = el.scrollTop;
      if (max >= top - 1) return;
    }
    if (++tries <= 20) setTimeout(attempt, 150);
  })();
}))JS";

double Now() {
  return base::Time::Now().InSecondsFSinceUnixEpoch();
}

}  // namespace

Reading::Reading() = default;
Reading::~Reading() = default;

void Reading::Track(content::WebContents* contents) {
  if (contents == web_contents())
    return;
  save_timer_.Stop();
  Observe(contents);
}

void Reading::SaveSoon() {
  save_timer_.Start(FROM_HERE, kQuiet,
                    base::BindOnce(&Reading::SaveNow, base::Unretained(this),
                                   base::OnceClosure()));
}

void Reading::SaveNow(base::OnceClosure done) {
  save_timer_.Stop();
  // `done` runs once: when the page answers or after a short wait.
  base::OnceClosure on_answer;
  if (done) {
    auto [answer, timeout] = base::SplitOnceCallback(std::move(done));
    on_answer = std::move(answer);
    base::SequencedTaskRunner::GetCurrentDefault()->PostDelayedTask(
        FROM_HERE, std::move(timeout), kAnswerWait);
  }
  content::WebContents* page = web_contents();
  if (!page)
    return;
  const GURL url = page->GetLastCommittedURL();
  if (!ShouldTrack(url))
    return;
  page->GetPrimaryMainFrame()->ExecuteJavaScriptInIsolatedWorld(
      base::UTF8ToUTF16(kMeasure),
      base::BindOnce(&Reading::OnMeasured, weak_factory_.GetWeakPtr(), url,
                     std::move(on_answer)),
      content::ISOLATED_WORLD_ID_CONTENT_END);
}

void Reading::OnMeasured(const GURL& url,
                         base::OnceClosure done,
                         base::Value result) {
  if (auto position = FromMeasurement(result, Now()))
    Positions::Get().Set(url, *position);
  if (done)
    std::move(done).Run();
}

// static
bool Reading::ShouldTrack(const GURL& url) {
  if (url.SchemeIsHTTPOrHTTPS())
    return true;
  if (!url.SchemeIsFile())
    return false;
  base::FilePath path;
  if (!net::FileURLToFilePath(url, &path))
    return false;
  return !Library::UiDir().IsParent(path);
}

// static
std::optional<Positions::Position> Reading::FromMeasurement(
    const base::Value& result,
    double now) {
  if (!result.is_dict())
    return std::nullopt;
  const base::DictValue& dict = result.GetDict();
  const std::optional<double> top = dict.FindDouble("top");
  const std::optional<double> client = dict.FindDouble("client");
  const std::optional<double> height = dict.FindDouble("height");
  if (!top || !client || !height)
    return std::nullopt;
  Positions::Position position;
  position.top = std::max(0, static_cast<int>(*top));
  if (const std::string* scroller = dict.FindString("scroller"))
    position.scroller = *scroller;
  // How much of the page has been on screen: everything above the bottom
  // of the screen. A page that fits on one screen has been seen whole.
  position.progress =
      *height <= *client ? 1.0
                         : std::clamp((*top + *client) / *height, 0.0, 1.0);
  position.time = now;
  return position;
}

// static
std::string Reading::RestoreScript(const Positions::Position& position) {
  return std::string(kRestore) + "(" + base::NumberToString(position.top) +
         ", " + base::WriteJson(base::Value(position.scroller)).value_or("''") +
         ")";
}

void Reading::DidStartNavigation(content::NavigationHandle* navigation) {
  // Leaving the page: note where you were before it goes.
  if (navigation->IsInPrimaryMainFrame() && !navigation->IsSameDocument())
    SaveNow();
}

void Reading::DidFinishLoad(content::RenderFrameHost* frame,
                            const GURL& url) {
  if (!frame->IsInPrimaryMainFrame() || !ShouldTrack(url))
    return;
  std::optional<Positions::Position> position = Positions::Get().Find(url);
  if (!position || position->top <= 0)
    return;
  frame->ExecuteJavaScriptInIsolatedWorld(
      base::UTF8ToUTF16(RestoreScript(*position)), base::NullCallback(),
      content::ISOLATED_WORLD_ID_CONTENT_END);
}

}  // namespace kosurf
