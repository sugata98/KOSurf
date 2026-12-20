// Copyright (C) 2026 Sugata Roy
// SPDX-License-Identifier: GPL-3.0-or-later
//
// Where you stopped reading, per page. Kept in positions.json in KOSurf's
// data folder (--kosurf-data, by default data/ next to the executable),
// written atomically a moment after it changes.

#ifndef KOSURF_SHELL_POSITIONS_H_
#define KOSURF_SHELL_POSITIONS_H_

#include <map>
#include <memory>
#include <optional>
#include <string>
#include <utility>

#include "base/files/file_path.h"
#include "base/files/important_file_writer.h"
#include "base/task/sequenced_task_runner.h"
#include "url/gurl.h"

namespace kosurf {

class Positions : public base::ImportantFileWriter::DataSerializer {
 public:
  struct Position {
    // Pixels scrolled in the element that scrolls the page.
    int top = 0;
    // That element, as child indexes from <body> ("3/0/1"); empty for the
    // page itself. Pages that scroll inside a box need this.
    std::string scroller;
    // Share of the page seen so far, 0 to 1: the bottom of the screen
    // divided by the length of the page.
    double progress = 0;
    // When this was recorded, seconds since the epoch.
    double time = 0;

    bool operator==(const Position&) const = default;
  };

  // KOSurf's writable folder: --kosurf-data, by default data/ next to the
  // executable.
  static base::FilePath DataDir();
  // Queue preferences and the final handoff behind previous disk writes.
  static scoped_refptr<base::SequencedTaskRunner> StorageRunner();

  // The store KOSurf uses. Created on first use, which reads the file.
  static Positions& Get();

  // A store kept in `file`; with an empty path, nothing is read or written.
  explicit Positions(const base::FilePath& file);
  Positions(const Positions&) = delete;
  Positions& operator=(const Positions&) = delete;
  ~Positions() override;

  std::optional<Position> Find(const GURL& url) const;
  void Set(const GURL& url, const Position& position);

  // Progress of every page, keyed by URL without its fragment.
  std::map<std::string, double> ProgressByUrl() const;

  // Writes any pending change now, as before quitting.
  void Flush();

  // The file and its contents as they stand, for writing synchronously on a
  // blocking thread just before KOSurf leaves. Empty path if not kept.
  std::pair<base::FilePath, std::string> Snapshot();

  // The file format. Exposed for tests.
  static std::string Serialize(const std::map<std::string, Position>& map);
  static std::map<std::string, Position> Parse(const std::string& json);
  static std::string Key(const GURL& url);

  // Most pages kept; the least recently read are dropped first.
  static constexpr size_t kMaxPages = 1000;

 private:
  // base::ImportantFileWriter::DataSerializer:
  std::optional<std::string> SerializeData() override;

  std::map<std::string, Position> map_;
  std::unique_ptr<base::ImportantFileWriter> writer_;
};

}  // namespace kosurf

#endif  // KOSURF_SHELL_POSITIONS_H_
