# kosurf design

## Provenance rule

kosurf is written from scratch. Code in this repository is written against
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
- Runs with `--jitless` and `--disable-gpu`.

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
   - Top bar: back, forward, reload, address/library, page up/down,
     full-screen toggle, rotate, menu, exit. Large touch targets.
   - Full-screen: bar hidden; a corner tap restores it.
   - Physical page buttons scroll by one viewport minus an overlap.
   - Library page listing local HTML files under `/mnt/onboard/kosurf/`.
   - Reading position saved per URL and restored on reopen.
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
6. **`koreader/kosurf.koplugin`** — menu entry to launch kosurf, open the
   library or a URL, and set refresh preferences.

## Licence

GPL v3, Copyright Sugata Roy. Chromium's licence and third-party notices are
generated at package time and shipped in every release.
