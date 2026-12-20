// Copyright (C) 2026 Sugata Roy
// SPDX-License-Identifier: GPL-3.0-or-later

#include <map>
#include <string>

#include "base/files/file_util.h"
#include "base/files/scoped_temp_dir.h"
#include "base/strings/string_number_conversions.h"
#include "base/strings/utf_string_conversions.h"
#include "base/values.h"
#include "url/gurl.h"
#include "kosurf/shell/article_mode.h"
#include "kosurf/shell/library.h"
#include "kosurf/shell/page_keyboard.h"
#include "kosurf/shell/positions.h"
#include "kosurf/shell/reading.h"
#include "kosurf/shell/toolbar.h"
#include "testing/gtest/include/gtest/gtest.h"
#include "ui/events/event_constants.h"
#include "ui/events/keycodes/keyboard_codes.h"

namespace kosurf {
namespace {

TEST(KosurfLibrary, TitleFromHtml) {
  EXPECT_EQ("Hello & goodbye",
            Library::TitleFromHtml("<html><head><TITLE lang=en>\n  Hello "
                                   "&amp;\n goodbye </title></head>"));
  EXPECT_EQ("", Library::TitleFromHtml("<html><body>No title</body>"));
  EXPECT_EQ("", Library::TitleFromHtml("<title>unfinished"));
}

TEST(KosurfLibrary, ScanFindsPagesNewestFirst) {
  base::ScopedTempDir dir;
  ASSERT_TRUE(dir.CreateUniqueTempDir());
  const base::FilePath old_page = dir.GetPath().Append("old.html");
  const base::FilePath new_page = dir.GetPath().Append("sub").Append("New.HTM");
  ASSERT_TRUE(base::WriteFile(old_page, "<title>Old one</title>"));
  ASSERT_TRUE(base::CreateDirectory(new_page.DirName()));
  ASSERT_TRUE(base::WriteFile(new_page, "no title here"));
  ASSERT_TRUE(base::WriteFile(dir.GetPath().Append("notes.txt"), "skip"));
  const base::Time now = base::Time::Now();
  ASSERT_TRUE(base::TouchFile(old_page, now - base::Days(2),
                              now - base::Days(2)));
  ASSERT_TRUE(base::TouchFile(new_page, now, now));

  const auto entries = Library::Scan(dir.GetPath());
  ASSERT_EQ(2u, entries.size());
  EXPECT_EQ("New", entries[0].title);  // Falls back to the file name.
  EXPECT_EQ("Old one", entries[1].title);

  const std::string script = Library::ToScript(entries);
  EXPECT_TRUE(script.starts_with("window.KOSURF_LIBRARY = ["));
  EXPECT_NE(std::string::npos, script.find("\"title\":\"Old one\""));
  EXPECT_NE(std::string::npos, script.find("file://"));
}

TEST(KosurfArticleMode, CallFor) {
  EXPECT_EQ("\n;window.kosurfArticle(true);", ArticleMode::CallFor(true));
  EXPECT_EQ("\n;window.kosurfArticle(false);", ArticleMode::CallFor(false));
}

TEST(KosurfToolbar, ParseCommand) {
  std::string seq, cmd, arg;
  EXPECT_TRUE(Toolbar::ParseCommand(u"kosurf:7:back", &seq, &cmd, &arg));
  EXPECT_EQ("7", seq);
  EXPECT_EQ("back", cmd);
  EXPECT_EQ("", arg);

  EXPECT_TRUE(Toolbar::ParseCommand(
      u"kosurf:8:go:https%3A%2F%2Fclaude.ai%2Fa%3Ab", &seq, &cmd, &arg));
  EXPECT_EQ("go", cmd);
  EXPECT_EQ("https://claude.ai/a:b", arg);

  // A space survives: titles lose trailing spaces, so it arrives encoded.
  EXPECT_TRUE(Toolbar::ParseCommand(u"kosurf:9:key:%20", &seq, &cmd, &arg));
  EXPECT_EQ("key", cmd);
  EXPECT_EQ(" ", arg);

  EXPECT_FALSE(Toolbar::ParseCommand(u"kosurf", &seq, &cmd, &arg));
  EXPECT_FALSE(Toolbar::ParseCommand(u"kosurf::back", &seq, &cmd, &arg));
  EXPECT_FALSE(Toolbar::ParseCommand(u"kosurf:9:", &seq, &cmd, &arg));
  EXPECT_FALSE(Toolbar::ParseCommand(u"Some page title", &seq, &cmd, &arg));
}

TEST(KosurfToolbar, EncodeState) {
  Toolbar::State state;
  state.title = u"A & B";
  state.url = GURL("https://example.com/?q=1");
  state.can_go_back = true;
  state.loading = true;
  EXPECT_EQ(
      "title=A%20%26%20B&url=https%3A%2F%2Fexample.com%2F%3Fq%3D1"
      "&back=1&forward=0&loading=1&menu=0&orientation=auto&article=na",
      Toolbar::EncodeState(state));
  state.picker_open = true;
  state.menu_open = true;
  state.orientation = "landscape";
  const std::string encoded = Toolbar::EncodeState(state);
  EXPECT_NE(std::string::npos, encoded.find("&picker=1"));
  EXPECT_NE(std::string::npos, encoded.find("&orientation=landscape"));
}

TEST(KosurfPageKeyboard, StrokeFor) {
  auto a = PageKeyboard::StrokeFor('a');
  ASSERT_TRUE(a);
  EXPECT_EQ(ui::VKEY_A, a->code);
  EXPECT_EQ(0, a->flags);
  EXPECT_EQ(ui::DomKey::FromCharacter('a'), a->key);

  auto big_q = PageKeyboard::StrokeFor('Q');
  ASSERT_TRUE(big_q);
  EXPECT_EQ(ui::VKEY_Q, big_q->code);
  EXPECT_EQ(ui::EF_SHIFT_DOWN, big_q->flags);

  auto at = PageKeyboard::StrokeFor('@');
  ASSERT_TRUE(at);
  EXPECT_EQ(ui::VKEY_2, at->code);
  EXPECT_EQ(ui::EF_SHIFT_DOWN, at->flags);

  // Every key on ui/keyboard.html has a stroke.
  const std::u16string keys = u"1234567890qwertyuiopasdfghjkl-zxcvbnm@,. ?"
      u":/?#&=%_+@!$*()[];~',.<>|^\"";
  for (char16_t c : keys) {
    EXPECT_TRUE(PageKeyboard::StrokeFor(c)) << static_cast<int>(c);
  }
  EXPECT_FALSE(PageKeyboard::StrokeFor(u'\u00e9'));
}

TEST(KosurfPositions, FileRoundTrip) {
  std::map<std::string, Positions::Position> map;
  map["https://example.com/a"] = {1200, "", 0.42, 1000.5};
  map["file:///mnt/onboard/kosurf/b.html"] = {300, "2/0/1", 1.0, 2000};
  EXPECT_EQ(map, Positions::Parse(Positions::Serialize(map)));

  // Damaged or foreign files give an empty store, not a crash.
  EXPECT_TRUE(Positions::Parse("").empty());
  EXPECT_TRUE(Positions::Parse("[1, 2]").empty());
  auto odd = Positions::Parse(
      R"({"pages": {"x": {"top": -5, "progress": 7}, "y": 3}})");
  ASSERT_EQ(1u, odd.size());
  EXPECT_EQ(0, odd["x"].top);
  EXPECT_EQ(1.0, odd["x"].progress);
}

TEST(KosurfPositions, KeysIgnoreFragments) {
  Positions store{base::FilePath()};  // Kept in memory only.
  store.Set(GURL("https://example.com/page#part-2"), {10, "", 0.5, 1});
  auto found = store.Find(GURL("https://example.com/page"));
  ASSERT_TRUE(found);
  EXPECT_EQ(10, found->top);
  EXPECT_EQ(0.5, store.ProgressByUrl()["https://example.com/page"]);
  // Only web pages and files are kept.
  store.Set(GURL("about:blank"), {1, "", 0, 1});
  EXPECT_FALSE(store.Find(GURL("about:blank")));
}

TEST(KosurfPositions, DropsThePagesReadLongestAgo) {
  Positions store{base::FilePath()};
  for (size_t i = 0; i <= Positions::kMaxPages; ++i) {
    store.Set(GURL("https://example.com/" + base::NumberToString(i)),
              {1, "", 0.1, static_cast<double>(i + 1)});
  }
  EXPECT_EQ(Positions::kMaxPages, store.ProgressByUrl().size());
  EXPECT_FALSE(store.Find(GURL("https://example.com/0")));
  EXPECT_TRUE(store.Find(GURL("https://example.com/1")));
}

TEST(KosurfReading, FromMeasurement) {
  base::DictValue m;
  m.Set("top", 1000);
  m.Set("client", 1000);
  m.Set("height", 4000);
  m.Set("scroller", "3/1");
  auto p = Reading::FromMeasurement(base::Value(m.Clone()), 77);
  ASSERT_TRUE(p);
  EXPECT_EQ(1000, p->top);
  EXPECT_EQ("3/1", p->scroller);
  EXPECT_DOUBLE_EQ(0.5, p->progress);  // Seen down to 2000 of 4000.
  EXPECT_EQ(77, p->time);

  // A page that fits on one screen has been seen whole.
  m.Set("top", 0);
  m.Set("height", 800);
  EXPECT_EQ(1.0, Reading::FromMeasurement(base::Value(m.Clone()), 1)->progress);

  EXPECT_FALSE(Reading::FromMeasurement(base::Value(), 1));
  EXPECT_FALSE(Reading::FromMeasurement(base::Value(base::DictValue()), 1));
}

TEST(KosurfReading, WhatIsTracked) {
  EXPECT_TRUE(Reading::ShouldTrack(GURL("https://claude.ai/public/a")));
  EXPECT_TRUE(Reading::ShouldTrack(GURL("file:///mnt/onboard/kosurf/a.html")));
  EXPECT_FALSE(Reading::ShouldTrack(GURL("about:blank")));
  EXPECT_FALSE(Reading::ShouldTrack(GURL("data:text/html,hi")));
}

TEST(KosurfReading, RestoreScriptCarriesThePosition) {
  const std::string script =
      Reading::RestoreScript({2400, "1/\"x", 0.3, 1});
  EXPECT_TRUE(script.ends_with("(2400, \"1/\\\"x\")"));
}

}  // namespace
}  // namespace kosurf
