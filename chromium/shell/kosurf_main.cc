// Copyright (C) 2026 Sugata Roy
// SPDX-License-Identifier: GPL-3.0-or-later

#include "content/public/app/content_main.h"
#include "kosurf/shell/kosurf_main_delegate.h"

int main(int argc, const char** argv) {
  kosurf::KosurfMainDelegate delegate;
  content::ContentMainParams params(&delegate);
  params.argc = argc;
  params.argv = argv;
  return content::ContentMain(std::move(params));
}
