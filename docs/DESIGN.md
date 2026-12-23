# KOSurf design

## Provenance rule

KOSurf is written from scratch. Code in this repository is written against
Chromium's own interfaces (the Ozone platform API, `content/shell`, `//ui/views`),
FBInk's public header, the Linux framebuffer and evdev interfaces, and
KOReader's plugin API. Code from other e-reader browser projects is not copied,
translated or used as a template. When a reference is needed, use Chromium's
in-tree platforms (`ui/ozone/platform/headless`, `ui/ozone/platform/drm`),
FBInk's documentation and KOReader's documentation.

## Target

- Device: Kobo Libra Colour first (MediaTek, Kaleido 3 colour E Ink,
  1264×1680, 32-bit armhf userspace); other Kobos second.
- Chromium: a pinned stable release, built as `content_shell`-based browser for
  `target_cpu = "arm"`, `arm_float_abi = "hard"`, software compositing only.
- No GPU: the screen is drawn in software, and WebGL is drawn by SwiftShader
  on the CPU, off screen. JavaScript keeps its JIT compiler (and so WebAssembly), which bot checks such as Cloudflare's may need.

## Components and build order

1. **`chromium/ozone` — framebuffer Ozone platform** (`ozone_platform_kfb`)
   - `OzonePlatform` subclass registered through a GN arg.
   - `SurfaceFactoryOzone` returning a software `SurfaceOzoneCanvas` that
     copies damaged rectangles into `/dev/fb0` (handles 16/32 bpp and stride).
   - `PlatformWindow` that is always full-screen, with logical rotation
     (0/90/180/270): the canvas is sized to the rotated viewport and the copy
     to the framebuffer rotates pixels.
   - Input: evdev reader for the touch panel (multitouch protocol B) and the
     page-turn / power keys, with coordinates mapped through the same rotation.
   - Hands each flushed rectangle to the E Ink library with a hint
     (text, image, animation) so the refresh mode can be chosen.
2. **`eink` — refresh library** (`libkosurf-eink.so`, GPL v3, links FBInk)
   - Small C API: init, refresh(rect, hint), full_clean(), suspend(), resume().
   - Policy: fast partial updates while content moves; after input goes quiet,
     one clean update of the touched area; a full black/white flash after N
     partial updates or on demand. Colour-aware waveform choice on Kaleido.
3. **`chromium/shell` — reader shell**
   - Built on Chromium's `content_shell` without changing it. Small
     subclasses of its startup classes put KOSurf's own window in place of
     content_shell's. `apply-chromium.sh` copies `chromium/shell` to
     `src/kosurf/shell`. Because `content_shell_lib` is test-only in GN,
     the `kosurf` executable is marked test-only too; this changes nothing
     at run time.
   - The window fills the panel and holds two web views: the toolbar, a
     local HTML page in `chromium/shell/ui`, and the page being read. The
     toolbar sends commands by setting its document title to
     `kosurf:<n>:<command>[:<argument>]`, where `<n>` changes with every
     request. The shell sends the page title, address and
     loading state to the toolbar in its URL fragment. Everything KOSurf
     draws itself is HTML and CSS, so it follows Interface design exactly.
   - One toolbar with navigation, address, reading controls and a More menu
     for everything else. See Interface design below.
   - Full screen: the toolbar is hidden, and a tap at the top restores it.
   - Physical page buttons scroll by one viewport minus an overlap.
   - Library page listing local HTML files under `/mnt/onboard/kosurf/`
     (or `--kosurf-library`), newest first. With no URL on the command line,
     KOSurf opens here.
   - Reading position is saved per page (URL without its fragment) in
     `positions.json` in KOSurf's data folder (`--kosurf-data`, by default
     `data/` next to the executable), written atomically two seconds after
     a change; the 1,000 most recently read pages are kept. A page is
     measured, in an isolated script world, after a page turn or a touch
     scroll once things are quiet for 1.5 s, when you leave it, when the
     menu opens and before KOSurf closes. What is kept is the element that
     scrolls (the page, or the box under the middle of the screen, as many
     generated pages scroll inside a box), how far it is scrolled, and the
     share of the page seen so far. On reopening, KOSurf scrolls back as far
     as the page allows and keeps going for about three seconds while the
     page builds itself, stopping as soon as you scroll. The share seen
     feeds the library's progress.
   - The Kobo's keyboard belongs to Nickel and is not offered to other
     programs, and Chromium's own is ChromeOS-only, so KOSurf draws its own
     (`ui/keyboard.js`, one component in two layouts). The address field
     uses it inside the toolbar page. For web pages, `PageKeyboard` watches
     the input method: when a text field on the page takes focus, a second
     small page (`ui/keyboard.html`) appears along the bottom and the page
     shrinks above it, with the field scrolled into view. Each key becomes a
     real key press sent through the input method, so pages see keydown,
     input and keyup as from a hardware keyboard. Tapping a key never moves
     focus from the field, because in this shell focus moves only when
     KOSurf moves it.
4. **`chromium/patches`** — only what the Kobo kernel needs (for example
   allocator behaviour on kernels lacking some `madvise` flags). Each patch is a
   minimal, documented change to a Chromium file.
5. **`kobo` — launcher and packaging**
   - Launch script: stop/pause the reader UI, set environment, start the
     browser, restore on exit.
   - Sleep/wake: on power-key press, save state and hand control back so the
     device can suspend; on wake, reopen at the saved position.
   - Package: one zip that unpacks onto the Kobo's storage, containing the
     browser, its resources, `libkosurf-eink.so`, licences and notices.
6. **`koreader/kosurf.koplugin`** — Tools › kosurf: Library, Continue on
   (the last site read) and Open an address, with KOReader's own keyboard.
   Web addresses wait for Wi-Fi through KOReader's network manager; an
   option turns Wi-Fi off again when KOSurf closes. The plugin closes the
   input devices KOReader has grabbed (not its internal event source), runs
   `kobo/kosurf.sh` with KOReader's rotation and waits, then reopens them
   (restarting KOReader if it cannot) and redraws in full. KOSurf's power
   button and Close KOSurf leave `data/handoff` (`reason=sleep|exit`,
   `url=`); on sleep the plugin suspends the Kobo the usual way and reopens
   KOSurf on the same page on waking. Details in `kobo/README.md`. Refresh
   preferences are still set through `KOSURF_EINK_*` in the environment;
   a settings screen is to come.

## Interface design

Applies to everything KOSurf draws itself: the toolbar, address field, library,
settings and messages. Pages from the web are shown as their authors made them.
The principles come from Apple's Human Interface Guidelines and studio
practice, adapted for a reflective, slow-refreshing panel. Citations name the
HIG page and heading; anything not cited is our own judgment.

### What the screen is for

KOSurf is for reading pages, not browsing the web. The chrome is a margin
around the page, like the margin of a book: present when you reach for it,
silent otherwise (`toolbars.md › Best practices`: hide toolbars for a
distraction-free experience, with a reliable way back).

### Ink rules (the panel's physics)

- **Every pixel that changes costs a refresh.** Chrome never redraws unless
  its state changes. No spinners, blinking carets, or progress that moves
  smoothly.
- **Two inks, one grey.** Text and icons are pure black `#000000` on white
  `#FFFFFF`. The one grey, `#555555`, is for secondary text (7.5:1 on white).
  Dividers use `#AAAAAA`. All three sit exactly on the panel's 16 grey
  levels (multiples of `0x11`), so they never dither.
- **No colour in chrome.** The Kaleido colour layer is 150 ppi and muted, so
  colour belongs to content. The chrome stays monochrome
  (`toolbars.md › Best practices`: prefer the monochrome look over colourful
  content). Meaning is never carried by colour alone (`accessibility.md › Vision`).
  One exception, in the library only: the bookmark ribbon on "Continue
  reading" is a deep red, `#B4141E`. It is a large solid shape, so
  the 150 ppi colour layer renders it cleanly, and its luma is close to
  `#444444`, so a greyscale panel shows it as a solid dark grey that means
  the same thing.
- **No fills, shadows, blur or gradients.** They ghost and dither on E Ink.
  Shape comes from type, spacing and 2 px black rules.
- **Pressed means inverted.** A touched control turns solid black with white
  text at once, using the fast two-level waveform. That change is the
  feedback, and it is the one deliberate motion in the design.
- **Progress is stepped.** Loading shows a determinate bar in eight
  segments, filled one at a time, and the page title in words. It never
  shows an indeterminate animation.
- **Clean up after yourself.** When the chrome hides or a menu closes, the
  area it covered gets one clean refresh, so no ghost is left behind.

### Sizes (300 ppi)

Apple's point is about 1/163 inch. Converted to the Libra Colour's pixels:

| Item | Apple guidance | KOSurf |
| --- | --- | --- |
| Control, default | 44 x 44 pt (`accessibility.md › Mobility`) | 96 x 96 px (8 mm) |
| Control, minimum | 28 x 28 pt | 64 x 64 px |
| Gap between controls | (judgment) | 16 px or more |
| Body text in chrome | 17 pt default (`typography.md › Ensuring legibility`) | 34 px |
| Smallest text | 11 pt minimum | 24 px |
| Weights | avoid light and thin weights (same section) | Regular and Bold only |

### Type

Atkinson Hyperlegible (SIL OFL) for the interface, chosen for its open shapes
and distinct letterforms, which survive the panel's colour layer and the way
it softens greys. Hierarchy comes from size and weight, never colour.
Sentence case everywhere.

The library's titles are content, so they are set in a book face: Literata
(SIL OFL, designed for long reading on screens), semibold, falling back to
Charis SIL, Noto Serif and Georgia. Both fonts still have to be packaged
with KOSurf, since the Kobo has none of them outside Nickel.

The one place letters are spaced capitals is a small set of labels in the
library (the masthead, "Continue reading" and the section names), the way a
book sets its running heads. Nothing that can be tapped uses them.

### Layout

```
portrait                          landscape
+--------------------------------+   +--------------------------------------+
| ← → ↻ [ address ] ▤ ⛶ books … |   | ← → ↻ [    address    ] ▤ ⛶ books …  |
|--------------------------------|   |--------------------------------------|
|                                |   |                                      |
|          the page              |   |              the page                |
|                                |   |                                      |
+--------------------------------+   +--------------------------------------+
```

- The 112 px toolbar has seven 96 px targets flanking the address. Back,
  Forward and Reload (Stop while loading) sit on the left. Article mode,
  Full screen, Library and More sit on the right. At widths up to 900 px,
  Full screen and Library remain available in More; Article mode stays.
  Tap the address to edit it directly.
- Article mode (▤) is lit, a white tile with an ink icon, while it is on,
  so its state shows without opening anything. It is dimmed on KOSurf's own
  pages, where it does not apply.
- The fixed strip uses #111 with white icons. The rounded field uses #333
  with the host in white and the path in #CCC. The path truncates first.
  Saved articles show their title. No loading animation runs on the panel.
- The menu covers the page, so nothing behind it needs a refresh. It holds the
  page title, an "Open an address" field, then Reload page
  (Stop loading while loading), Library, Full screen, Screen orientation,
  Block ads and trackers, Clear ghosting and, set apart below, Close KOSurf.
  Closing the menu triggers a clean refresh so no ghost of it stays.
- Block ads and trackers shows On or Off at the right of its row. Tapping it
  switches, closes the menu and reloads the page. With eight rows in
  landscape, the rows sit slightly closer together so that all of them fit.
- Screen orientation shows the current choice and opens a popover under its
  row: Auto-rotate (turns with the Kobo), Portrait, Landscape, with a check
  on the current one. The popover is drawn in ink only: a 3 px border, a hard
  8 px offset shadow and a pointer at the row's value, no blur. Choosing
  closes the menu and turns the page. The choice is kept in
  `data/orientation`. KOSurf reads the tilt sensor itself (EV_MSC/MSC_RAW,
  values 0x17-0x1a, which Chromium's evdev code ignores) and waits 400 ms
  for it to settle, as each turn costs a full flash. Portrait and Landscape
  still follow the device upside down, so text stays upright, but never
  switch between the two. Until the sensor reports, KOSurf keeps the
  rotation KOReader passed at launch.
- Tapping "Open an address" brings up KOSurf's keyboard in place of the
  menu list: ten columns across the panel (keys about 110 px wide and 96 px
  tall), digits, letters, `-`, `/`, `.`, ".com", Space, Delete, and a black
  Open key, the one filled control on the screen. Shift lasts one letter.
  The #+= key switches between letters and punctuation on both keyboards.
  Hide puts the keyboard away. A key never takes focus from the field.
- On a web page, the keyboard appears along the bottom whenever a text field
  has focus and goes away when focus leaves it (after a quarter of a second,
  so moving between fields does not flash it). Its last row is Hide, `@`,
  `,`, `.`, #+=, Space, `?` and a black Enter. Hide takes focus off the field, so
  tapping the field brings the keyboard back. The menu covers it, full
  screen puts it away, and a clean refresh follows so no ghost of the keys
  stays.
- Loading replaces Reload with Stop. The icon changes once
  when loading starts and one when it ends, never an animation.
- Full screen hides the toolbar. A tap in the top 15% of the page brings it
  back, and this is shown once, the first time.
- The page buttons turn the page by one screen minus 10%, so a line of
  context stays visible.
- The layout follows the logical size after rotation, with the same
  functions in both orientations.

### Article mode

Two copies of one Claude article were tested on the Kobo. A is the
original; B is the same article rebuilt by hand for the panel. B read
better, and these are the differences that made it so:

| | A, original | B, for the Kobo |
|---|---|---|
| Ground | navy (#0B1433), light text, tinted panels | white paper, ink (#101618) |
| Body type | 16.5 px sans: tiny at 300 ppi | serif, 32 px on the Kobo, 1.52 leading |
| Measure | up to 1240 px, multi-column | one column, 36 em |
| Headings | 800 weight display face | bold sans over a 2 px rule |
| Cards, buttons | filled, rounded, coloured | outlined; a 0.22 em teal rule on the left |
| Motion | 5 CSS loops and a timer, always running | still until asked: Play, Back, Next, "2 / 8" |
| Diagrams | drawn light-on-dark | drawn dark-on-light |
| Navigation | sticky row of chips | plain links in the flow |

Article mode does the same to any page, in place, so the page's own
scripts, fields and buttons keep working (`ui/article.js`, run in KOSurf's
isolated world when the page's text is in, and again when it has loaded):

- It finds the article, the deepest element holding 70% of the reading
  text, and hides what is beside it: navigation, sidebars, footers, fixed
  banners. A page that is all article (an artifact) keeps its whole body.
- It sets B's type, measure, rules, cards and buttons, and type the page set
  smaller (bylines, captions) stays 0.85 em.
- A diagram (a drawing, or a painted panel that is mostly picture) keeps its
  own drawing. One drawn on a dark ground is inverted, with photos inverted
  back, which turns it light as in B.
- Transitions are off. One-off entrances are shown finished. Loops hold
  still, and their diagram gets Play, Back and Next, eight still frames at
  0.9 s each, so the panel refreshes only when you ask.
- Turning it off removes everything it added and resumes the motion, and
  both ways keep you on the line you were reading.

The setting is kept in `data/article-mode` and applies to every web page and
saved page until it is turned off.

### Signature

The library is the one place where KOSurf has a voice, and it speaks as a
book does: a contents page, with the page you are reading set apart above it.

- **Continue reading.** The newest page you have started and not finished,
  its title in Literata at 64 px, with an 8 px progress bar (black on the
  `#AAAAAA` track) and the share read ("42% read"). A red bookmark ribbon
  hangs from the masthead rule over it: the only colour KOSurf draws. One tap
  carries on where you stopped.
- **Contents.** Every other page, title in Literata at 40 px, then dot leaders
  running to the right edge, where a book prints the page number. Here that
  place says how far you have read: "New", "8%", or "Done" in grey. The dots
  are 4 px squares, so every pixel is black or white.
- **Sections that say something true.** Pages are grouped by when they were
  saved: Last 7 days, followed by month and year. Each row also gives the day it was
  saved.
- **A colophon** at the foot says which folder the pages come from.
- **Nothing saved yet** is set like a chapter opening: "Nothing on the shelf
  yet", then where to copy pages.

Everything else stays quiet (`design-principles.md › Simplicity`: include
just what's necessary).

### Words

Labels say what happens, and an action keeps its name all the way through:
"Save page" leads to "Saved". Errors say what went wrong and what to do next,
without apologising, for example: "This page didn't load. Check Wi-Fi, then
tap Reload." An empty library suggests the next step: "Nothing saved yet", then where
to copy saved pages so they appear.

## Licence

GPL v3, Copyright Sugata Roy. Chromium's licence and third-party notices are
generated at package time and shipped in every release.
