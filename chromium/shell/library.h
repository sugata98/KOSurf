// Copyright (C) 2026 Sugata Roy
// SPDX-License-Identifier: GPL-3.0-or-later
//
// The library: saved pages (HTML files) in one folder, by default
// /mnt/onboard/kosurf, or --kosurf-library=<dir>. Refresh() lists them into
// ui/library-data.js, which ui/library.html shows.

#ifndef KOSURF_SHELL_LIBRARY_H_
#define KOSURF_SHELL_LIBRARY_H_

#include <string>
#include <vector>

#include "base/files/file_path.h"
#include "url/gurl.h"

namespace kosurf {

class Library {
 public:
  struct Entry {
    base::FilePath path;
    std::string title;
    int64_t size = 0;
    double modified = 0;  // Seconds since the epoch.
    double progress = -1;  // Share read, 0 to 1; -1 if never opened.
  };

  // Folder holding the pages KOSurf draws itself (toolbar, library).
  static base::FilePath UiDir();
  static base::FilePath Folder();

  // Scans the folder, adds how far each page has been read (Positions),
  // rewrites library-data.js and returns the library page's URL. Blocking file access: call before the message loop runs or
  // from a task that may block.
  static GURL Refresh();

  // Exposed for tests.
  static std::vector<Entry> Scan(const base::FilePath& folder);
  static std::string TitleFromHtml(const std::string& head);
  static std::string ToScript(const std::vector<Entry>& entries);
};

}  // namespace kosurf

#endif  // KOSURF_SHELL_LIBRARY_H_
