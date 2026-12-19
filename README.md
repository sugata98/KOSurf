# kosurf

A modern web browser for Kobo e-readers, built on Chromium and tuned for E Ink.

kosurf runs Chromium's rendering engine directly on the Kobo's framebuffer and
drives the E Ink panel itself, so pages with real JavaScript, CSS animation and
colour (on Kaleido panels such as the Kobo Libra Colour) work on the device.
It launches from KOReader.

> **Status:** early development. The components are being written; there is
> no release yet.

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
| `koreader/kosurf.koplugin` | KOReader plugin that starts kosurf |
| `tools` | Build scripts |
| `docs` | Design notes |

## Licence

Copyright © 2026 Sugata Roy.

kosurf is free software under the GNU General Public License v3.0; see
[`LICENSE`](LICENSE). It is built on Chromium (BSD licence) and links FBInk
(GPL v3); see [`NOTICE.md`](NOTICE.md).
