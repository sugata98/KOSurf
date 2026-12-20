# KOSurf

A modern web browser for Kobo e-readers, built on Chromium and tuned for E Ink.

KOSurf runs Chromium's rendering engine directly on the Kobo's framebuffer and
drives the E Ink panel itself, so pages with real JavaScript, CSS animation and
colour (on Kaleido panels such as the Kobo Libra Colour) work on the device.
It launches from KOReader.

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
