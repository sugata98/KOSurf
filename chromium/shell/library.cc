// Copyright (C) 2026 Sugata Roy
// SPDX-License-Identifier: GPL-3.0-or-later

#include "kosurf/shell/library.h"

#include <algorithm>
#include <map>

#include "base/base_paths.h"
#include "base/command_line.h"
#include "base/files/file_enumerator.h"
#include "base/files/file_util.h"
#include "base/json/json_writer.h"
#include "base/logging.h"
#include "base/path_service.h"
#include "base/strings/string_util.h"
#include "base/values.h"
#include "kosurf/shell/positions.h"
#include "net/base/filename_util.h"

namespace kosurf {

namespace {

constexpr char kDefaultFolder[] = "/mnt/onboard/kosurf";
constexpr size_t kHeadBytes = 64 * 1024;

std::string Unescape(std::string s) {
  static const struct {
    const char* from;
    const char* to;
  } kEntities[] = {{"&amp;", "&"},  {"&lt;", "<"},   {"&gt;", ">"},
                   {"&quot;", "\""}, {"&#39;", "'"}, {"&nbsp;", " "}};
  for (const auto& e : kEntities)
    base::ReplaceSubstringsAfterOffset(&s, 0, e.from, e.to);
  return s;
}

}  // namespace

// static
base::FilePath Library::UiDir() {
  base::FilePath exe_dir;
  base::PathService::Get(base::DIR_EXE, &exe_dir);
  return exe_dir.Append("ui");
}

// static
base::FilePath Library::Folder() {
  const auto* cmd = base::CommandLine::ForCurrentProcess();
  if (cmd->HasSwitch("kosurf-library"))
    return cmd->GetSwitchValuePath("kosurf-library");
  return base::FilePath(kDefaultFolder);
}

// static
std::string Library::TitleFromHtml(const std::string& head) {
  const std::string lower = base::ToLowerASCII(head);
  size_t open = lower.find("<title");
  if (open == std::string::npos)
    return std::string();
  open = lower.find('>', open);
  if (open == std::string::npos)
    return std::string();
  size_t close = lower.find("</title", open);
  if (close == std::string::npos)
    return std::string();
  std::string title = head.substr(open + 1, close - open - 1);
  title = Unescape(std::string(
      base::CollapseWhitespaceASCII(title, /*trim_sequences_with_line_breaks=*/false)));
  return std::string(base::TrimWhitespaceASCII(title, base::TRIM_ALL));
}

// static
std::vector<Library::Entry> Library::Scan(const base::FilePath& folder) {
  std::vector<Entry> entries;
  base::FileEnumerator files(folder, /*recursive=*/true,
                             base::FileEnumerator::FILES);
  for (base::FilePath path = files.Next(); !path.empty(); path = files.Next()) {
    const std::string ext = base::ToLowerASCII(path.Extension());
    if (ext != ".html" && ext != ".htm")
      continue;
    Entry entry;
    entry.path = path;
    auto info = files.GetInfo();
    entry.size = info.GetSize();
    entry.modified = info.GetLastModifiedTime().InSecondsFSinceUnixEpoch();
    std::string head;
    base::ReadFileToStringWithMaxSize(path, &head, kHeadBytes);
    entry.title = TitleFromHtml(head);
    if (entry.title.empty())
      entry.title = path.BaseName().RemoveFinalExtension().value();
    entries.push_back(std::move(entry));
  }
  // Newest first: the page you saved last is the one you want.
  std::sort(entries.begin(), entries.end(),
            [](const Entry& a, const Entry& b) {
              return a.modified > b.modified;
            });
  return entries;
}

// static
std::string Library::ToScript(const std::vector<Entry>& entries) {
  base::ListValue list;
  for (const auto& e : entries) {
    base::DictValue item;
    item.Set("title", e.title);
    item.Set("url", net::FilePathToFileURL(e.path).spec());
    item.Set("size", static_cast<double>(e.size));
    item.Set("modified", e.modified);
    if (e.progress >= 0)
      item.Set("progress", e.progress);
    list.Append(std::move(item));
  }
  std::string json = base::WriteJson(list).value_or("[]");
  return "window.KOSURF_LIBRARY = " + json + ";\n";
}

// static
GURL Library::Refresh() {
  const base::FilePath folder = Folder();
  std::vector<Entry> entries = Scan(folder);
  const std::map<std::string, double> progress =
      Positions::Get().ProgressByUrl();
  for (Entry& entry : entries) {
    auto it = progress.find(net::FilePathToFileURL(entry.path).spec());
    if (it != progress.end())
      entry.progress = it->second;
  }
  std::string script = ToScript(entries);
  script += "window.KOSURF_LIBRARY_FOLDER = " +
            base::WriteJson(base::Value(folder.value())).value_or("\"\"") +
            ";\n";
  const base::FilePath ui = UiDir();
  if (!base::WriteFile(ui.Append("library-data.js"), script))
    LOG(ERROR) << "KOSurf: cannot write the library list in " << ui.value();
  return net::FilePathToFileURL(ui.Append("library.html"));
}

}  // namespace kosurf
