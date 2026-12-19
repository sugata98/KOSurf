// Copyright (C) 2026 Sugata Roy
// SPDX-License-Identifier: GPL-3.0-or-later
//
// Starts content_shell with KOSurf's browser client and the switches an
// E Ink reader needs.

#ifndef KOSURF_SHELL_KOSURF_MAIN_DELEGATE_H_
#define KOSURF_SHELL_KOSURF_MAIN_DELEGATE_H_

#include <optional>

#include "content/shell/app/shell_main_delegate.h"

namespace kosurf {

class KosurfMainDelegate : public content::ShellMainDelegate {
 public:
  KosurfMainDelegate();
  KosurfMainDelegate(const KosurfMainDelegate&) = delete;
  KosurfMainDelegate& operator=(const KosurfMainDelegate&) = delete;
  ~KosurfMainDelegate() override;

  // content::ContentMainDelegate:
  std::optional<int> BasicStartupComplete() override;
  content::ContentBrowserClient* CreateContentBrowserClient() override;
};

}  // namespace kosurf

#endif  // KOSURF_SHELL_KOSURF_MAIN_DELEGATE_H_
