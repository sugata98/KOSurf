// Copyright (C) 2026 Sugata Roy
// SPDX-License-Identifier: GPL-3.0-or-later

#include "kosurf/shell/article_mode.h"

#include <utility>

#include "base/files/file_util.h"
#include "base/files/important_file_writer.h"
#include "base/functional/bind.h"
#include "base/logging.h"
#include "base/strings/string_util.h"
#include "base/strings/utf_string_conversions.h"
#include "base/task/thread_pool.h"
#include "content/public/browser/render_frame_host.h"
#include "content/public/browser/web_contents.h"
#include "content/public/common/isolated_world_ids.h"
#include "kosurf/shell/library.h"
#include "kosurf/shell/positions.h"
#include "kosurf/shell/reading.h"

namespace kosurf {

namespace {

constexpr char kSetting[] = "article-mode";
// Large enough for the script, small enough to refuse anything else.
constexpr size_t kMaxScript = 256 * 1024;

}  // namespace

ArticleMode::ArticleMode(base::OnceClosure loaded) : loaded_(std::move(loaded)) {
  base::ThreadPool::PostTaskAndReplyWithResult(
      FROM_HERE, {base::MayBlock(), base::TaskPriority::USER_BLOCKING},
      base::BindOnce([] {
        std::string script;
        if (!base::ReadFileToStringWithMaxSize(
                Library::UiDir().Append("article.js"), &script, kMaxScript)) {
          LOG(ERROR) << "KOSurf: cannot read ui/article.js";
          script.clear();
        }
        std::string setting;
        base::ReadFileToStringWithMaxSize(
            Positions::DataDir().Append(kSetting), &setting, 16);
        return std::make_pair(
            std::move(script),
            base::TrimWhitespaceASCII(setting, base::TRIM_ALL) == "on");
      }),
      base::BindOnce(
          [](base::WeakPtr<ArticleMode> self,
             std::pair<std::string, bool> loaded) {
            if (self)
              self->OnLoaded(std::move(loaded.first), loaded.second);
          },
          weak_factory_.GetWeakPtr()));
}

ArticleMode::~ArticleMode() = default;

void ArticleMode::OnLoaded(std::string script, bool enabled) {
  script_ = base::UTF8ToUTF16(script);
  if (!user_changed_)
    enabled_ = enabled;
  std::move(loaded_).Run();
  // The first page may have come in before the script did.
  if (enabled_ && web_contents())
    Apply(web_contents()->GetPrimaryMainFrame(), true);
}

void ArticleMode::Track(content::WebContents* contents) {
  if (contents != web_contents())
    Observe(contents);
}

void ArticleMode::SetEnabled(bool enabled) {
  user_changed_ = true;
  enabled_ = enabled;
  if (web_contents())
    Apply(web_contents()->GetPrimaryMainFrame(), enabled);
  Positions::StorageRunner()->PostTask(
      FROM_HERE,
      base::BindOnce(
          [](bool enabled) {
            const base::FilePath dir = Positions::DataDir();
            base::CreateDirectory(dir);
            base::ImportantFileWriter::WriteFileAtomically(
                dir.Append(kSetting), enabled ? "on" : "off");
          },
          enabled));
}

std::string ArticleMode::StateFor(const GURL& url) const {
  if (!Reading::ShouldTrack(url))
    return "na";
  return enabled_ ? "on" : "off";
}

// static
std::string ArticleMode::CallFor(bool on) {
  return on ? "\n;window.kosurfArticle(true);"
            : "\n;window.kosurfArticle(false);";
}

void ArticleMode::Apply(content::RenderFrameHost* frame, bool on) {
  if (script_.empty() || !frame ||
      !Reading::ShouldTrack(frame->GetLastCommittedURL())) {
    return;
  }
  // The script defines kosurfArticle once per page and keeps its state in
  // KOSurf's isolated world; running it again only makes the call.
  frame->ExecuteJavaScriptInIsolatedWorld(
      script_ + base::UTF8ToUTF16(CallFor(on)), base::NullCallback(),
      content::ISOLATED_WORLD_ID_CONTENT_END);
}

void ArticleMode::DOMContentLoaded(content::RenderFrameHost* frame) {
  // As soon as the text is in, before images and late scripts.
  if (enabled_ && frame->IsInPrimaryMainFrame())
    Apply(frame, true);
}

void ArticleMode::DidFinishLoad(content::RenderFrameHost* frame,
                                const GURL& url) {
  // Again once everything is in: images now have their size, and the page's
  // own scripts may have added content or motion.
  if (enabled_ && frame->IsInPrimaryMainFrame())
    Apply(frame, true);
}

}  // namespace kosurf
