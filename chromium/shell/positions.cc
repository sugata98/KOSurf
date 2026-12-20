// Copyright (C) 2026 Sugata Roy
// SPDX-License-Identifier: GPL-3.0-or-later

#include "kosurf/shell/positions.h"

#include <algorithm>
#include <utility>
#include <vector>

#include "base/command_line.h"
#include "base/files/file_util.h"
#include "base/json/json_reader.h"
#include "base/json/json_writer.h"
#include "base/logging.h"
#include "base/no_destructor.h"
#include "base/path_service.h"
#include "base/task/thread_pool.h"
#include "base/time/time.h"
#include "base/values.h"

namespace kosurf {

namespace {

constexpr char kFileName[] = "positions.json";
constexpr base::TimeDelta kWriteDelay = base::Seconds(2);
constexpr size_t kMaxFileBytes = 4 * 1024 * 1024;

}  // namespace

// static
scoped_refptr<base::SequencedTaskRunner> Positions::StorageRunner() {
  static const base::NoDestructor<scoped_refptr<base::SequencedTaskRunner>> runner(
      base::ThreadPool::CreateSequencedTaskRunner(
          {base::MayBlock(), base::TaskShutdownBehavior::BLOCK_SHUTDOWN}));
  return *runner;
}

// static
base::FilePath Positions::DataDir() {
  const auto* cmd = base::CommandLine::ForCurrentProcess();
  if (cmd->HasSwitch("kosurf-data"))
    return cmd->GetSwitchValuePath("kosurf-data");
  base::FilePath exe_dir;
  base::PathService::Get(base::DIR_EXE, &exe_dir);
  return exe_dir.Append("data");
}

// static
Positions& Positions::Get() {
  static base::NoDestructor<Positions> store(DataDir().Append(kFileName));
  return *store;
}

Positions::Positions(const base::FilePath& file) {
  if (file.empty())
    return;
  // Read once. The first caller is the start page, before the message loop
  // runs, like the library scan. The file is small.
  std::string json;
  if (base::ReadFileToStringWithMaxSize(file, &json, kMaxFileBytes))
    map_ = Parse(json);
  if (!base::CreateDirectory(file.DirName()))
    LOG(ERROR) << "KOSurf: cannot create " << file.DirName().value();
  writer_ = std::make_unique<base::ImportantFileWriter>(
      file,
      StorageRunner(), kWriteDelay);
}

Positions::~Positions() {
  Flush();
}

// static
std::string Positions::Key(const GURL& url) {
  return url.GetWithoutRef().spec();
}

std::optional<Positions::Position> Positions::Find(const GURL& url) const {
  auto it = map_.find(Key(url));
  if (it == map_.end())
    return std::nullopt;
  return it->second;
}

void Positions::Set(const GURL& url, const Position& position) {
  if (!url.is_valid() || !(url.SchemeIsHTTPOrHTTPS() || url.SchemeIsFile()))
    return;
  auto& slot = map_[Key(url)];
  if (slot == position)
    return;
  slot = position;
  if (map_.size() > kMaxPages) {
    // Drop the pages read longest ago.
    std::vector<std::pair<double, std::string>> by_time;
    for (const auto& [key, value] : map_)
      by_time.emplace_back(value.time, key);
    std::sort(by_time.begin(), by_time.end());
    const size_t extra = map_.size() - kMaxPages;
    for (size_t i = 0; i < extra; ++i)
      map_.erase(by_time[i].second);
  }
  if (writer_)
    writer_->ScheduleWrite(this);
}

std::map<std::string, double> Positions::ProgressByUrl() const {
  std::map<std::string, double> progress;
  for (const auto& [key, value] : map_)
    progress[key] = value.progress;
  return progress;
}

void Positions::Flush() {
  if (writer_ && writer_->HasPendingWrite())
    writer_->DoScheduledWrite();
}

std::pair<base::FilePath, std::string> Positions::Snapshot() {
  if (!writer_)
    return {};
  return {writer_->path(), Serialize(map_)};
}

std::optional<std::string> Positions::SerializeData() {
  return Serialize(map_);
}

// static
std::string Positions::Serialize(const std::map<std::string, Position>& map) {
  base::DictValue pages;
  for (const auto& [key, value] : map) {
    base::DictValue item;
    item.Set("top", value.top);
    if (!value.scroller.empty())
      item.Set("scroller", value.scroller);
    item.Set("progress", value.progress);
    item.Set("time", value.time);
    pages.Set(key, std::move(item));
  }
  base::DictValue root;
  root.Set("version", 1);
  root.Set("pages", std::move(pages));
  return base::WriteJsonWithOptions(root,
                                    base::JSONWriter::OPTIONS_PRETTY_PRINT)
      .value_or("{}");
}

// static
std::map<std::string, Positions::Position> Positions::Parse(
    const std::string& json) {
  std::map<std::string, Position> map;
  std::optional<base::DictValue> root =
      base::JSONReader::ReadDict(json, base::JSON_PARSE_RFC);
  if (!root)
    return map;
  const base::DictValue* pages = root->FindDict("pages");
  if (!pages)
    return map;
  for (const auto [key, value] : *pages) {
    if (!value.is_dict())
      continue;
    const base::DictValue& item = value.GetDict();
    Position p;
    p.top = std::max(0, item.FindInt("top").value_or(0));
    if (const std::string* s = item.FindString("scroller"))
      p.scroller = *s;
    p.progress =
        std::clamp(item.FindDouble("progress").value_or(0), 0.0, 1.0);
    p.time = item.FindDouble("time").value_or(0);
    map[key] = std::move(p);
  }
  return map;
}

}  // namespace kosurf
