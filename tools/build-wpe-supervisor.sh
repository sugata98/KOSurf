#!/bin/sh
# SPDX-License-Identifier: GPL-3.0-or-later
# rustup target add armv7-unknown-linux-musleabihf
set -eu
src=$(cd "$(dirname "$0")/.." && pwd)
exec rustc --edition=2021 --target armv7-unknown-linux-musleabihf \
  -C linker=rust-lld -C link-self-contained=yes -C target-feature=+crt-static \
  -C opt-level=s -C panic=abort -C strip=symbols "$src/wpe/supervisor.rs" \
  -o "${1:?output path for kosurf-supervisor}"
