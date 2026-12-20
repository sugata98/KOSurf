// Copyright (C) 2026 Sugata Roy
// SPDX-License-Identifier: GPL-3.0-or-later
//
// content_shell's browser client, with KOSurf's window and start page.

#ifndef KOSURF_SHELL_KOSURF_BROWSER_CLIENT_H_
#define KOSURF_SHELL_KOSURF_BROWSER_CLIENT_H_

#include <memory>
#include <string>

#include "content/shell/browser/shell_browser_main_parts.h"
#include "content/shell/browser/shell_content_browser_client.h"

namespace kosurf {

class KosurfBrowserMainParts : public content::ShellBrowserMainParts {
 public:
  KosurfBrowserMainParts();
  KosurfBrowserMainParts(const KosurfBrowserMainParts&) = delete;
  KosurfBrowserMainParts& operator=(const KosurfBrowserMainParts&) = delete;
  ~KosurfBrowserMainParts() override;

 protected:
  // content::ShellBrowserMainParts:
  void InitializeMessageLoopContext() override;
  std::unique_ptr<content::ShellPlatformDelegate> CreateShellPlatformDelegate()
      override;
};

class KosurfBrowserClient : public content::ShellContentBrowserClient {
 public:
  KosurfBrowserClient();
  KosurfBrowserClient(const KosurfBrowserClient&) = delete;
  KosurfBrowserClient& operator=(const KosurfBrowserClient&) = delete;
  ~KosurfBrowserClient() override;

  // content::ContentBrowserClient:
  std::unique_ptr<content::BrowserMainParts> CreateBrowserMainParts(
      bool is_integration_test) override;
  std::string GetUserAgent() override;
  blink::UserAgentMetadata GetUserAgentMetadata() override;
};

}  // namespace kosurf

#endif  // KOSURF_SHELL_KOSURF_BROWSER_CLIENT_H_
