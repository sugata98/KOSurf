# KOSurf

A browser for reading interactive articles on Kobo. Open a website, pin a bookmark to Home or turn the reader sideways for a wider diagram. KOSurf runs on the device and launches from KOReader.

## [⬇ Download KOSurf WebKit for Kobo Libra Colour · 154 MiB ZIP](https://github.com/sugata98/KOSurf/releases/download/webkit-v0.1.0-beta.3/KOSurf-WebKit-0.1.0-beta.3-Libra-Colour.zip)

**v0.1.0 Beta 3** · [Installation steps](#install-kosurf-webkit) · [Release notes and known issues](https://github.com/sugata98/KOSurf/releases/tag/webkit-v0.1.0-beta.3) · [SHA-256 checksum](https://github.com/sugata98/KOSurf/releases/download/webkit-v0.1.0-beta.3/SHA256SUMS.txt)

The ZIP includes the KOReader plugin, WebKit engine and runtime libraries. This beta targets the **Kobo Libra Colour**. Other models are untested.

| Home | Bookmarks | Article Mode |
|:---:|:---:|:---:|
| [![Home with pinned sites and recent pages](docs/screenshots/home.png)](docs/screenshots/home.png) | [![Pin and unpin saved pages](docs/screenshots/bookmarks.png)](docs/screenshots/bookmarks.png) | [![Article Mode with a database diagram](docs/screenshots/reading.png)](docs/screenshots/reading.png) |

<details>
<summary>See the keyboard, rotation menu and landscape view</summary>

| Address keyboard | Orientation |
|:---:|:---:|
| ![Native address keyboard](docs/screenshots/keyboard.png) | ![Auto-rotate, portrait and landscape controls](docs/screenshots/orientation.png) |

![Reading in landscape on a Kobo Libra Colour](docs/screenshots/landscape.png)

</details>

Captured from the framebuffer of a Kobo Libra Colour with a separate demo profile, sample bookmarks and a local article. The physical panel has different colour and refresh characteristics.

## Install KOSurf WebKit

The download is one KOReader plugin folder with everything inside.

1. **Check your Kobo.** You need KOReader installed and at least **1 GiB free**.
2. **Connect over USB.** Close KOSurf, exit KOReader, plug in the Kobo and tap **Connect**.
3. **Unzip the [download](https://github.com/sugata98/KOSurf/releases/download/webkit-v0.1.0-beta.3/KOSurf-WebKit-0.1.0-beta.3-Libra-Colour.zip)** and copy the `kosurf.koplugin` folder into `.adds/koreader/plugins` on the Kobo. The `.adds` folder is hidden. In Finder, press **Command + Shift + .** to show it.
4. **Safely eject and unplug the Kobo.** Start KOReader and choose **Tools → KOSurf → Library**. The first launch creates a 256 MiB profile. Open **Bookmarks → Offline demos** to test without Wi-Fi.

**Updating:** replace the `kosurf.koplugin` folder with the new one. Your sign-ins, bookmarks and history stay in `.adds/kosurf-webkit/data`. Coming from Beta 1 or Beta 2, you can then free about 500 MB by deleting everything in `.adds/kosurf-webkit` **except the `data` folder**.

**Already using KOSurf Chromium?** Library still opens Chromium’s saved pages when both engines are installed. In **Tools → KOSurf**, enable **Use the WebKit engine**, then choose **Open an address**. Each engine keeps its own profile.

**Experimental on stock Kobo firmware.** WebKit’s usual per-process sandbox is unavailable. Use trusted content and avoid sensitive sign-ins.

## WebKit edition

This branch uses WPE WebKit for web content. Rust draws the toolbar, menus, keyboards and home page. It also handles input decoding, framebuffer updates, saved pages, cache policy, power events and WebKit restarts. Rust also covers the compositor, browser host, privilege guard and display policy. It links to WebKit, FreeType and FBInk through their native APIs. Article Mode uses JavaScript in an isolated world.

### Pin a site to Home

1. Open a site and choose **⋯ → Add bookmark**.
2. Tap the books icon, open **Bookmarks** and tap **Pin**. Return to **Home** to open it in one tap.

See [native controls and build instructions](docs/NATIVE-HOME.md) and [WebKit artifact compatibility](docs/WEBKIT-ARTIFACTS.md). The source package includes a binary-counting demo. Local builds can use their own preview articles.

### New in Beta 3

- **One-folder install.** The engine now sits inside the plugin folder.
- **Faster pages.** WebKit is tuned with a recording of real browsing. A React test page takes 3.06 s instead of 3.82 s.
- **Back from memory.** Recent pages usually reopen without loading again. A local test page takes 0.53 s instead of 0.90 s.
- **Ad and tracker blocking.** On by default. Turn it off with **⋯ → Block ads and trackers**.

Times were measured on a Kobo Libra Colour.

### WebKit benchmarks on Kobo Libra Colour

The toolbar appeared **19% sooner** and the offline demo list opened **14% sooner** in median on-device timings. KOSurf draws Home first, then starts WebKit during idle time. It warms a local page without fetching your pinned sites.

| On-device measurement | Before | After |
|---|---:|---:|
| Library tap to first toolbar pixels | 1,291 ms | 1,046 ms |
| Offline demos tap to page change | 407 ms | 349 ms |
| Home memory after warmup, across browser processes (PSS) | 209 MiB | 209 MiB |
| Voluntary context switches on the main thread in 5 idle seconds | 51 | 0 |

These medians compare `6049abd` with `a0fcebe` using a separate test profile. We sampled the framebuffer every 20 ms across five original launches, three optimized launches and three offline page opens per build. The page tests allowed WebKit to warm up. Opening a link immediately can still incur startup time. The timings exclude physical E Ink settling and network latency. The idle count measures scheduling activity and cannot predict battery life.

<details>
<summary>Keyboard, drawing and history benchmarks</summary>

| Workload on the Kobo | Before | After |
|---|---:|---:|
| 10,000 key lookups | 211.91 ms | 3.56 ms |
| 50 address edits, drawing only | 267.01 ms | 26.06 ms |
| 30 rapid history visits, time on the calling thread | 104.62 ms | 1.23 ms |
| Same visits including the final save | 104.64 ms | 5.71 ms |

Each row shows the median of three paired runs. These are batch timings. Drawing excludes font rasterization and physical panel refresh. The history test reopened the saved file and verified all 30 entries.

KOSurf caches keyboard layouts, redraws only the address field during ordinary typing and batches history writes in the background. Bookmarks, pins and deletions still save synchronously. The display scheduler wakes for pending frames and ghosting cleanup.

The comparison preceded a [fix for single-pixel refreshes](https://github.com/sugata98/KOSurf/commit/8c1b9a5). A separate launch check with an existing signed-in profile took 1,371 ms after that fix. It recorded no refresh errors.

</details>

## Chromium edition

The repository also includes the original Chromium implementation. The following notes and build commands describe that edition.

**Experimental build for Kobo Libra Colour.** The launcher runs Chromium
without its process sandbox. Use trusted local files and avoid signing in
to accounts. Keep a backup before updating.

## Reading on the Kobo

Open **Tools → KOSurf → Library** in KOReader. Use the rotation icon beside
the three dots to choose **Auto-rotate**, **Portrait** or **Landscape**.
The screen refreshes once the rotated page has settled.

**Article Mode** enlarges type and stacks prose and diagrams into a
reading column. It samples supported CSS, Web Animations and SVG timelines
in eight steps. Play runs twice, then holds the last step. Back and Next
let you inspect individual steps. KOSurf also checks for
late JavaScript Web Animations and samples visible canvas drawings for
5.6 seconds. Changing canvases get an eight-frame replay. Static or
unreadable canvases stay live. Sampling is limited to four million
pixels per page. The underlying scripts still run and the preview may
miss later changes. Toggle Article Mode off for live interaction.

Article Mode leaves recognized login and verification screens alone.
On claude.ai it only attempts public artifact paths. This cannot guarantee
Google or Cloudflare compatibility. Export a trusted standalone HTML
artifact from your signed-in browser and copy it to the Kobo's
`kosurf/` folder for local reading. Cross-origin frames, arbitrary
DOM timers and WebGL scenes may need the original browser.

The launcher waits 1.6 seconds after a large repaint before requesting a
full refresh. The automatic page threshold is 75% of the screen. Use
Clear ghosting when needed. The address and page keyboards share a fixed
bottom layout with staggered letters and a three-key spacebar.

Unplug before sleep. While charging on MediaTek Kobos, pressing power in
KOSurf returns to KOReader and skips the sleep request. Use Continue to
reopen the page. On battery, waking normally returns to the page.

## Goals

- Read rich HTML articles (for example Claude artifacts) on a Kobo, with
  layout and animation intact.
- Feel like an e-reader: full-screen reading, physical page buttons,
  portrait and landscape, clean sleep and wake.
- Keep E Ink ghosting under control without flashing on every frame.

## Layout

| Directory | Contents |
|---|---|
| `wpe/` | Native Rust controls, WPE host, launcher and helpers |
| `chromium/ozone` | Ozone platform that draws to the Linux framebuffer and reads Kobo touch and button input |
| `chromium/shell` | The reader shell: toolbar, library, reading progress, full-screen mode |
| `chromium/patches` | Small changes to Chromium needed on Kobo kernels |
| `eink` | E Ink refresh library (uses FBInk) |
| `kobo` | On-device launcher scripts and packaging |
| `koreader/kosurf.koplugin` | KOReader plugin that starts KOSurf |
| `tools` | Build scripts |
| `docs` | Design notes |

## Licence

Copyright © 2026 Sugata Roy.

KOSurf is free software under the GNU General Public License v3.0; see
[`LICENSE`](LICENSE). It is built on Chromium (BSD licence) and links FBInk
(GPL v3); see [`NOTICE.md`](NOTICE.md).

## Building for the Kobo Libra Colour

Use an x86-64 Linux host with depot_tools and a Chromium checkout at
`0cefb18236a23db1ebb6b2bc040fbbaf8cbe759e` (158.0.8127.88). Install the
Linux build dependencies and the armhf sysroot and run Chromium's hooks
first. From the KOSurf repository, set `src` to the absolute path of
Chromium's src directory. Use a fresh output directory for the initial build.

```bash
bash tools/apply-chromium.sh "$src"
mkdir -p "$src/out/kosurf"
cp tools/kobo.gn "$src/out/kosurf/args.gn"
(
  cd "$src" || exit 1
  gn gen out/kosurf &&
    autoninja -C out/kosurf kosurf/shell:kosurf kosurf/shell:kosurf_shell_unittests ozone_unittests
)
bash tools/test-arm.sh "$src/out/kosurf"
bash eink/build.sh "$src" "$src/out/kosurf-eink"
busybox sh kobo/test-kosurf-sh.sh
(cd koreader/kosurf.koplugin && luajit spec/kosurf_launcher_spec.lua)
```

The ARM tests use qemu-user-static, libc6-armhf-cross and libexpat1:armhf.
Set `ARM_LIBDIR` to the folder containing the ARM runtime libexpat.so.1
if installed outside `/usr/lib/arm-linux-gnueabihf`. They check the
reader logic and input transforms. Physical refresh, colour, suspend and
button behaviour still need a device test. The build disables PipeWire
screen sharing because its portal code requires GLib. The browser runs
without Chromium's sandbox. Use trusted local test pages and avoid signing
in to accounts. See the [device layout](kobo/README.md) before packaging.
