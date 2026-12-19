# Third-party software

kosurf's own source code is Copyright © 2026 Sugata Roy and licensed under the
GNU General Public License v3.0 (see `LICENSE`).

kosurf is built with, and its release packages contain, the following
third-party software. Each remains under its own licence.

## Chromium

The browser engine is built from the Chromium source code
(<https://www.chromium.org/>), Copyright The Chromium Authors, under a
BSD-style licence. Chromium bundles further third-party components under their
own licences. Every kosurf release package ships Chromium's licence and its
complete third-party notices (generated from the Chromium checkout at build
time) in `kosurf/licenses/`.

Files under `chromium/` in this repository are new code written for kosurf
that compiles into Chromium, or small patches to Chromium files. Changes to
Chromium files remain subject to Chromium's licence for the original parts.

## FBInk

The E Ink refresh library links FBInk (<https://github.com/NiLuJe/FBInk>),
Copyright NiLuJe, under the GNU General Public License v3.0 or later.

## Atkinson Hyperlegible

The regular and bold interface fonts are Copyright 2020 Braille Institute
of America, Inc. They come from the [Google Fonts repository](https://github.com/google/fonts/tree/main/ofl/atkinsonhyperlegible)
under the SIL Open Font License 1.1. The licence travels with the fonts
in `kobo/fonts/OFL.txt`.
