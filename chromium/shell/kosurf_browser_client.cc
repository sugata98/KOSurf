// Copyright (C) 2026 Sugata Roy
// SPDX-License-Identifier: GPL-3.0-or-later

#include "kosurf/shell/kosurf_browser_client.h"

#include "base/command_line.h"
#include "content/shell/browser/shell.h"
#include "kosurf/shell/kosurf_window.h"
#include "kosurf/shell/library.h"
#include "url/gurl.h"

namespace kosurf {

KosurfBrowserMainParts::KosurfBrowserMainParts() = default;
KosurfBrowserMainParts::~KosurfBrowserMainParts() = default;

void KosurfBrowserMainParts::InitializeMessageLoopContext() {
  // A URL on the command line opens directly; otherwise start in the library.
  GURL start;
  const auto& args = base::CommandLine::ForCurrentProcess()->GetArgs();
  if (!args.empty())
    start = GURL(args.front());
  if (!start.is_valid())
    start = Library::Refresh();
  content::Shell::CreateNewWindow(browser_context(), start, nullptr,
                                  gfx::Size());
}

std::unique_ptr<content::ShellPlatformDelegate>
KosurfBrowserMainParts::CreateShellPlatformDelegate() {
  return std::make_unique<ReaderWindow>();
}

KosurfBrowserClient::KosurfBrowserClient() = default;
KosurfBrowserClient::~KosurfBrowserClient() = default;

std::unique_ptr<content::BrowserMainParts>
KosurfBrowserClient::CreateBrowserMainParts(bool is_integration_test) {
  auto parts = std::make_unique<KosurfBrowserMainParts>();
  set_browser_main_parts(parts.get());
  return parts;
}

}  // namespace kosurf
