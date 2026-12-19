// Copyright (C) 2026 Sugata Roy
// SPDX-License-Identifier: GPL-3.0-or-later

#include <string>

#include "base/files/file_util.h"
#include "base/files/scoped_temp_dir.h"
#include "base/strings/utf_string_conversions.h"
#include "kosurf/shell/library.h"
#include "kosurf/shell/page_keyboard.h"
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
      "&back=1&forward=0&loading=1&menu=0",
      Toolbar::EncodeState(state));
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
  const std::u16string keys = u"1234567890qwertyuiopasdfghjkl-zxcvbnm@,. ?";
  for (char16_t c : keys) {
    EXPECT_TRUE(PageKeyboard::StrokeFor(c)) << static_cast<int>(c);
  }
  EXPECT_FALSE(PageKeyboard::StrokeFor(u'\u00e9'));
}

}  // namespace
}  // namespace kosurf
