#!/bin/sh
# SPDX-License-Identifier: GPL-3.0-or-later
# rustup target add armv7-unknown-linux-gnueabihf
set -eu
src=$(cd "$(dirname "$0")/.." && pwd)
exec rustc --edition=2021 --target armv7-unknown-linux-gnueabihf \
  --crate-type staticlib -C opt-level=s -C panic=abort "$src/wpe/browser.rs" \
  -o "${1:?output path for libbrowser.a}"
