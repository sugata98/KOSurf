// Copyright (C) 2026 Sugata Roy
// SPDX-License-Identifier: GPL-3.0-or-later

#include "kosurf/shell/kosurf_main_delegate.h"

#include "base/command_line.h"
#include "kosurf/shell/kosurf_browser_client.h"

namespace kosurf {

KosurfMainDelegate::KosurfMainDelegate() = default;
KosurfMainDelegate::~KosurfMainDelegate() = default;

std::optional<int> KosurfMainDelegate::BasicStartupComplete() {
  // Defaults for a Kobo: no GPU, compositing on a thread of the browser
  // process, and no sandbox (the Kobo kernel lacks the namespaces it needs).
  // Any of these can be overridden on the command line.
  auto* cmd = base::CommandLine::ForCurrentProcess();
  for (const char* sw : {"in-process-gpu", "disable-gpu", "no-sandbox"}) {
    if (!cmd->HasSwitch(sw))
      cmd->AppendSwitch(sw);
  }
  return content::ShellMainDelegate::BasicStartupComplete();
}

content::ContentBrowserClient* KosurfMainDelegate::CreateContentBrowserClient() {
  browser_client_ = std::make_unique<KosurfBrowserClient>();
  return browser_client_.get();
}

}  // namespace kosurf
