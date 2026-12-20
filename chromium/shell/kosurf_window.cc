// Copyright (C) 2026 Sugata Roy
// SPDX-License-Identifier: GPL-3.0-or-later

#include "kosurf/shell/kosurf_window.h"

#include <algorithm>

#include "base/command_line.h"
#include "base/files/file_util.h"
#include "base/strings/string_split.h"
#include "base/task/sequenced_task_runner.h"
#include "base/strings/string_util.h"
#include "base/files/important_file_writer.h"
#include "base/functional/bind.h"
#include "base/functional/callback_helpers.h"
#include "base/process/process.h"
#include "base/logging.h"
#include "base/task/thread_pool.h"
#include "base/strings/utf_string_conversions.h"
#include "content/public/browser/browser_context.h"
#include "content/public/browser/navigation_controller.h"
#include "content/public/browser/storage_partition.h"
#include "content/public/browser/render_frame_host.h"
#include "content/public/browser/web_contents.h"
#include "content/public/browser/web_contents_observer.h"
#include "content/public/common/isolated_world_ids.h"
#include "content/shell/browser/shell.h"
#include "content/shell/browser/shell_platform_data_aura.h"
#include "kosurf/shell/article_mode.h"
#include "kosurf/shell/library.h"
#include "kosurf/shell/positions.h"
#include "services/network/public/mojom/cookie_manager.mojom.h"
#include "ui/aura/window.h"
#include "ui/aura/window_tree_host.h"
#include "ui/events/event.h"
#include "ui/events/event_utils.h"
#include "ui/ozone/platform/kosurf/kosurf_display.h"
#include "ui/ozone/platform/kosurf/orientation.h"

namespace kosurf {

namespace {

// Scrolls the element a reader would expect: the scrollable box under the
// middle of the screen, or the page itself. Leaves 10% of the old screen
// visible so the eye can find its place.
constexpr char kTurnPage[] = R"JS((function(d) {
  var page = document.scrollingElement || document.body;
  function scrolls(el) {
    if (!el || el.scrollHeight <= el.clientHeight + 1) return false;
    if (el === page) return true;
    var y = getComputedStyle(el).overflowY;
    return y === 'auto' || y === 'scroll';
  }
  var el = document.elementFromPoint(innerWidth / 2, innerHeight / 2);
  while (el && !scrolls(el)) el = el.parentElement;
  el = el || page;
  var h = (el === page ? innerHeight : el.clientHeight) * 0.9;
  el.scrollBy({top: d * h, behavior: 'instant'});
}))JS";

}  // namespace

// Focusing the page in SetContents comes before its first page exists, so
// it does not take, and without focus a tapped field gets the caret but the
// page keyboard is never told. So focus the page each time a new one is
// shown. Nothing else in KOSurf takes focus.
class PageFocus : public content::WebContentsObserver {
 public:
  using content::WebContentsObserver::Observe;
  void PrimaryPageChanged(content::Page& page) override {
    if (web_contents())
      web_contents()->Focus();
  }
};

ReaderWindow::ReaderWindow() = default;

ReaderWindow::~ReaderWindow() {
  page_focus_.reset();
  reading_.reset();
  article_.reset();
  page_keyboard_.reset();
  page_keys_.reset();
  toolbar_.reset();
  if (platform_)
    platform_->host()->window()->RemoveObserver(this);
  if (container_)
    container_->RemoveObserver(this);
  container_.reset();
  platform_.reset();
}

void ReaderWindow::Initialize(const gfx::Size& default_window_size) {
  // The ozone window always fills the panel, whatever size is asked for.
  platform_ = std::make_unique<content::ShellPlatformDataAura>(LogicalSize());
  aura::Window* root = platform_->host()->window();

  container_ = std::make_unique<aura::Window>(nullptr);
  container_->Init(ui::LAYER_NOT_DRAWN);
  container_->set_owned_by_parent(false);
  container_->AddObserver(this);
  root->AddChild(container_.get());
  container_->SetBounds(gfx::Rect(root->bounds().size()));
  container_->Show();
  // content_shell's layout sizes the page area only once, so follow the
  // root ourselves when the screen turns between portrait and landscape.
  root->AddObserver(this);

  page_keys_ = std::make_unique<PageKeys>(root, this);
  reading_ = std::make_unique<Reading>();
  article_ = std::make_unique<ArticleMode>(base::BindOnce(
      &ReaderWindow::UpdateToolbar, weak_factory_.GetWeakPtr()));

  // Orientation: the choice made last time (Auto-rotate by default), then
  // follow the tilt sensor. Read once at startup, like the positions file.
  std::string saved;
  if (base::ReadFileToStringWithMaxSize(
          Positions::DataDir().Append("orientation"), &saved, 64)) {
    if (auto mode = OrientationModeFromString(
            base::TrimWhitespaceASCII(saved, base::TRIM_ALL))) {
      SetOrientationMode(*mode);
    }
  }
  StartOrientationSensor();
  platform_->ShowWindow();
}

void ReaderWindow::CreatePlatformWindow(content::Shell* shell,
                                        const gfx::Size& initial_size) {
  shells_.push_back(shell);
}

void ReaderWindow::CleanUp(content::Shell* shell) {
  std::erase(shells_, shell);
  reading_->Track(active_contents());
  article_->Track(active_contents());
  if (content::WebContents* contents = active_contents()) {
    aura::Window* view = contents->GetNativeView();
    view->Show();
    Layout();
  }
  UpdateToolbar();
}

void ReaderWindow::SetContents(content::Shell* shell) {
  // Bring this shell to the front.
  std::erase(shells_, shell);
  shells_.push_back(shell);

  if (!toolbar_) {
    StartCommandScript();
    toolbar_ = std::make_unique<Toolbar>(
        shell->web_contents()->GetBrowserContext(), this);
    container_->AddChild(toolbar_->native_view());
    toolbar_->native_view()->Show();
    page_keyboard_ = std::make_unique<PageKeyboard>(
        platform_->host(), shell->web_contents()->GetBrowserContext(), this);
    container_->AddChild(page_keyboard_->native_view());
    page_keyboard_->native_view()->Hide();
  }

  for (content::Shell* other : shells_) {
    if (other != shell && other->web_contents())
      other->web_contents()->GetNativeView()->Hide();
  }
  aura::Window* view = shell->web_contents()->GetNativeView();
  if (view->parent() != container_.get())
    container_->AddChild(view);
  // Keep the toolbar above the page so its menu can cover it.
  container_->StackChildAtTop(toolbar_->native_view());
  view->Show();
  shell->web_contents()->Focus();
  if (!page_focus_)
    page_focus_ = std::make_unique<PageFocus>();
  page_focus_->Observe(shell->web_contents());
  reading_->Track(shell->web_contents());
  article_->Track(shell->web_contents());
  Layout();
  UpdateToolbar();
}

void ReaderWindow::ResizeWebContent(content::Shell* shell,
                                    const gfx::Size& content_size) {
  // Sizes follow the panel and the toolbar; requests are ignored.
}

void ReaderWindow::EnableUIControl(content::Shell* shell,
                                   UIControl control,
                                   bool is_enabled) {
  UpdateToolbar();
}

void ReaderWindow::SetAddressBarURL(content::Shell* shell, const GURL& url) {
  UpdateToolbar();
}

void ReaderWindow::SetIsLoading(content::Shell* shell, bool loading) {
  UpdateToolbar();
}

void ReaderWindow::SetTitle(content::Shell* shell,
                            const std::u16string& title) {
  UpdateToolbar();
}

void ReaderWindow::MainFrameCreated(content::Shell* shell,
                                    content::RenderFrameHost* main_frame) {}

std::unique_ptr<content::JavaScriptDialogManager>
ReaderWindow::CreateJavaScriptDialogManager(content::Shell* shell) {
  return nullptr;  // content_shell's own manager is used.
}

bool ReaderWindow::DestroyShell(content::Shell* shell) {
  return false;  // Let the shell destroy itself.
}

gfx::NativeWindow ReaderWindow::GetNativeWindow(content::Shell* shell) {
  return platform_->host()->window();
}

content::WebContents* ReaderWindow::active_contents() const {
  for (auto it = shells_.rbegin(); it != shells_.rend(); ++it) {
    if ((*it)->web_contents())
      return (*it)->web_contents();
  }
  return nullptr;
}

void ReaderWindow::Layout() {
  if (!container_)
    return;
  const gfx::Rect area(container_->bounds().size());
  int top = 0;
  if (toolbar_) {
    aura::Window* bar = toolbar_->native_view();
    if (menu_open_) {
      if (picker_open_)
        top = std::min(kToolbarHeight, area.height());
      bar->SetBounds(area);
      bar->Show();
    } else if (fullscreen_) {
      bar->Hide();
    } else {
      top = std::min(kToolbarHeight, area.height());
      bar->SetBounds(gfx::Rect(0, 0, area.width(), top));
      bar->Show();
    }
  }
  // The page keyboard sits along the bottom while a field on the page has
  // focus; the page shrinks to make room. The menu covers it.
  int bottom = area.height();
  if (page_keyboard_) {
    aura::Window* keys = page_keyboard_->native_view();
    if (page_keyboard_->visible() && (!menu_open_ || picker_open_)) {
      const int height = std::min(PageKeyboard::kHeight, area.height() - top);
      bottom = area.height() - height;
      keys->SetBounds(gfx::Rect(0, bottom, area.width(), height));
      keys->Show();
    } else {
      keys->Hide();
    }
  }
  if (content::WebContents* contents = active_contents()) {
    contents->GetNativeView()->SetBounds(
        gfx::Rect(0, top, area.width(), bottom - top));
  }
}

void ReaderWindow::OnPageKeyboardVisibilityChanged(bool visible) {
  Layout();
  if (!visible)
    RequestCleanRefresh(/*full=*/false);  // Leave no ghost of the keys.
}

content::WebContents* ReaderWindow::PageForKeyboard() {
  return active_contents();
}

void ReaderWindow::UpdateToolbar() {
  if (!toolbar_)
    return;
  Toolbar::State state;
  state.menu_open = menu_open_;
  state.picker_open = picker_open_;
  state.orientation = std::string(ToString(CurrentOrientationMode()));
  if (content::WebContents* contents = active_contents()) {
    state.title = contents->GetTitle();
    state.url = contents->GetVisibleURL();
    state.article = article_->StateFor(state.url);
    state.can_go_back = contents->GetController().CanGoBack();
    state.can_go_forward = contents->GetController().CanGoForward();
    state.loading = contents->IsLoading();
  }
  toolbar_->SetState(state);
}

void ReaderWindow::SetMenuOpen(bool open, bool picker) {
  if (menu_open_ == open && picker_open_ == picker)
    return;
  picker_open_ = picker;
  menu_open_ = open;
  if (open && !picker)
    reading_->SaveNow();  // You may be about to go elsewhere.
  Layout();
  UpdateToolbar();
  if (!open)
    RequestCleanRefresh(/*full=*/false);  // Leave no ghost of the menu.
}

void ReaderWindow::SetFullscreen(bool fullscreen) {
  // Full screen is for reading; it never hides a keyboard in use.
  if (fullscreen && page_keyboard_ && page_keyboard_->visible())
    page_keyboard_->Dismiss();
  if (fullscreen_ == fullscreen)
    return;
  fullscreen_ = fullscreen;
  menu_open_ = false;
  picker_open_ = false;
  Layout();
  UpdateToolbar();
}

bool ReaderWindow::IsFullscreen() const {
  return fullscreen_;
}

void ReaderWindow::ExitFullscreen() {
  SetFullscreen(false);
}

void ReaderWindow::TurnPage(int direction) {
  content::WebContents* contents = active_contents();
  if (!contents || menu_open_)
    return;
  const std::string script =
      std::string(kTurnPage) + (direction > 0 ? "(1)" : "(-1)");
  contents->GetPrimaryMainFrame()->ExecuteJavaScriptInIsolatedWorld(
      base::UTF8ToUTF16(script), base::NullCallback(),
      content::ISOLATED_WORLD_ID_CONTENT_END);
  reading_->SaveSoon();
}

void ReaderWindow::OnPageScrolled() {
  reading_->SaveSoon();
}

void ReaderWindow::OnPowerKey() {
  if (handing_back_)
    return;
  handing_back_ = true;
  content::WebContents* page = active_contents();
  const GURL url = page ? page->GetLastCommittedURL() : GURL();
  // Note where you stopped, then let the launcher put the device to sleep
  // and bring you back here on waking.
  reading_->SaveNow(base::BindOnce(&ReaderWindow::HandBack,
                                   weak_factory_.GetWeakPtr(), "sleep", url));
}

void ReaderWindow::HandBack(const std::string& reason, const GURL& url) {
  std::string note = "reason=" + reason + "\n";
  if (Reading::ShouldTrack(url))
    note += "url=" + url.spec() + "\n";
  // Write the note and every reading position to storage, then leave.
  auto [positions_file, positions] = Positions::Get().Snapshot();
  Positions::StorageRunner()->PostTaskAndReply(
      FROM_HERE,
      base::BindOnce(
          [](const std::string& note, const base::FilePath& positions_file,
             const std::string& positions) {
            const base::FilePath dir = Positions::DataDir();
            base::CreateDirectory(dir);
            if (!positions_file.empty() &&
                !base::ImportantFileWriter::WriteFileAtomically(
                    positions_file, positions)) {
              LOG(ERROR) << "KOSurf: cannot write reading positions";
            }
            if (!base::ImportantFileWriter::WriteFileAtomically(
                    dir.Append("handoff"), note)) {
              LOG(ERROR) << "KOSurf: cannot write the handoff note";
            }
          },
          note, positions_file, positions),
      base::BindOnce(&ReaderWindow::Leave, weak_factory_.GetWeakPtr()));
}

// Leaves without Chromium's full teardown, the way Chrome's own fast
// shutdown does: everything KOSurf keeps is already written, cookies are
// flushed first, and page processes end when the browser goes. The full
// teardown is slow on the Kobo and could stop on a compositor check
// (FrameSinkManagerImpl's sink_map_.empty()) after a long session.
void ReaderWindow::Leave() {
  auto [done, on_timeout] = base::SplitOnceCallback(base::BindOnce([] {
    LOG(INFO) << "KOSurf: closing";
    fflush(nullptr);
    base::Process::TerminateCurrentProcessImmediately(0);
  }));
  // Don't let a stuck cookie store keep the screen from KOReader.
  base::SequencedTaskRunner::GetCurrentDefault()->PostDelayedTask(
      FROM_HERE, std::move(on_timeout), base::Seconds(2));
  content::WebContents* page = active_contents();
  if (!page) {
    std::move(done).Run();
    return;
  }
  page->GetBrowserContext()
      ->GetDefaultStoragePartition()
      ->GetCookieManagerForBrowserProcess()
      ->FlushCookieStore(std::move(done));
}

// --kosurf-test-commands=menu:open,orientation:landscape,exit runs toolbar
// commands three seconds apart, for testing on a computer without touch.
void ReaderWindow::StartCommandScript() {
  const std::string script =
      base::CommandLine::ForCurrentProcess()->GetSwitchValueASCII(
          "kosurf-test-commands");
  if (script.empty())
    return;
  base::TimeDelta delay;
  for (std::string_view step : base::SplitStringPiece(
           script, ",", base::TRIM_WHITESPACE, base::SPLIT_WANT_NONEMPTY)) {
    delay += base::Seconds(3);
    const size_t colon = step.find(':');
    std::string command(step.substr(0, colon));
    std::string argument(colon == std::string_view::npos
                             ? std::string_view()
                             : step.substr(colon + 1));
    base::SequencedTaskRunner::GetCurrentDefault()->PostDelayedTask(
        FROM_HERE,
        base::BindOnce(
            [](base::WeakPtr<ReaderWindow> window, const std::string& command,
               const std::string& argument) {
              if (!window)
                return;
              LOG(INFO) << "KOSurf: test command " << command << " "
                        << argument;
              if (command == "tap-field") {
                window->TapFirstField();
                return;
              }
              window->OnToolbarCommand(command, argument);
            },
            weak_factory_.GetWeakPtr(), command, argument),
        delay);
  }
}

// Test script only: taps the first text field on the page as a finger
// would, so the page keyboard can be checked without a touchscreen.
void ReaderWindow::TapFirstField() {
  content::Shell* shell = shells_.empty() ? nullptr : shells_.back().get();
  if (!shell)
    return;
  shell->web_contents()->GetPrimaryMainFrame()->ExecuteJavaScriptInIsolatedWorld(
      u"(function() {"
      u"  var f = document.querySelector('input[type=email], input[type=text],"
      u"      input:not([type]), textarea');"
      u"  if (!f) return null;"
      u"  f.scrollIntoView({block: 'center'});"
      u"  var r = f.getBoundingClientRect();"
      u"  return [r.left + r.width / 2, r.top + r.height / 2];"
      u"})()",
      base::BindOnce(&ReaderWindow::TapAt, weak_factory_.GetWeakPtr()),
      content::ISOLATED_WORLD_ID_CONTENT_END);
}

void ReaderWindow::TapAt(base::Value point) {
  content::Shell* shell = shells_.empty() ? nullptr : shells_.back().get();
  const base::ListValue* xy = point.GetIfList();
  if (!shell || !xy || xy->size() != 2) {
    LOG(INFO) << "KOSurf: test tap found no field";
    return;
  }
  gfx::Point at = shell->web_contents()->GetNativeView()
                      ->GetBoundsInRootWindow().origin();
  at.Offset((*xy)[0].GetDouble(), (*xy)[1].GetDouble());
  aura::WindowTreeHost* host = platform_->host();
  const gfx::Point pixels =
      gfx::ScaleToRoundedPoint(at, host->device_scale_factor());
  LOG(INFO) << "KOSurf: test tap at " << pixels.ToString();
  const ui::PointerDetails finger(ui::EventPointerType::kTouch, 0);
  ui::TouchEvent press(ui::EventType::kTouchPressed, pixels,
                       ui::EventTimeForNow(), finger);
  (void)host->GetEventSource()->SendEventToSink(&press);
  ui::TouchEvent release(ui::EventType::kTouchReleased, pixels,
                         ui::EventTimeForNow() + base::Milliseconds(80),
                         finger);
  (void)host->GetEventSource()->SendEventToSink(&release);
}

void ReaderWindow::OnToolbarCommand(const std::string& command,
                                    const std::string& argument) {
  content::Shell* shell = shells_.empty() ? nullptr : shells_.back().get();
  if (handing_back_)
    return;
  if (command == "menu") {
    SetMenuOpen(argument != "close", argument == "orientation");
    return;
  }
  // Every other command also closes the menu.
  SetMenuOpen(false);
  if (!shell)
    return;
  if (command == "back") {
    shell->GoBackOrForward(-1);
  } else if (command == "forward") {
    shell->GoBackOrForward(1);
  } else if (command == "reload") {
    shell->Reload();
  } else if (command == "stop") {
    shell->Stop();
  } else if (command == "go") {
    GURL url(argument);
    if (url.is_valid())
      shell->LoadURL(url);
  } else if (command == "library") {
    shell->LoadURL(Library::Refresh());
  } else if (command == "fullscreen") {
    SetFullscreen(true);
  } else if (command == "orientation") {
    if (auto mode = OrientationModeFromString(argument)) {
      SetOrientationMode(*mode);
      const std::string name(ToString(*mode));
      UpdateToolbar();
      Positions::StorageRunner()->PostTask(
          FROM_HERE,
          base::BindOnce(
              [](const std::string& name) {
                const base::FilePath dir = Positions::DataDir();
                base::CreateDirectory(dir);
                base::ImportantFileWriter::WriteFileAtomically(
                    dir.Append("orientation"), name);
              },
              name));
    }
  } else if (command == "article") {
    article_->SetEnabled(argument == "on");
    UpdateToolbar();
  } else if (command == "clean") {
    RequestCleanRefresh(/*full=*/true);
  } else if (command == "exit") {
    // Note where you stopped, tell the launcher which page you were on (for
    // "Continue reading"), then close.
    if (handing_back_)
      return;
    handing_back_ = true;
    content::WebContents* page = active_contents();
    reading_->SaveNow(base::BindOnce(
        &ReaderWindow::HandBack, weak_factory_.GetWeakPtr(), "exit",
        page ? page->GetLastCommittedURL() : GURL()));
  }
}

void ReaderWindow::OnWindowBoundsChanged(aura::Window* window,
                                         const gfx::Rect& old_bounds,
                                         const gfx::Rect& new_bounds,
                                         ui::PropertyChangeReason reason) {
  if (platform_ && window == platform_->host()->window()) {
    container_->SetBounds(gfx::Rect(new_bounds.size()));
    return;  // The container's own change runs Layout().
  }
  if (window == container_.get())
    Layout();
}

}  // namespace kosurf
