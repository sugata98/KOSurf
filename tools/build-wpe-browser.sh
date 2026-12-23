#!/bin/sh
# SPDX-License-Identifier: GPL-3.0-or-later
# Build native ARMv7 archives. WebKit's ABI is the Debian armhf ABI.
set -eu
src=$(cd "$(dirname "$0")/.." && pwd)
out=${1:?output directory for ARM archives}
mkdir -p "$out"
out=$(cd "$out" && pwd)
cd "$src"
for target in host guard ink; do
  rustc --edition=2021 --target armv7-unknown-linux-gnueabihf \
    --crate-type staticlib --remap-path-prefix="$src"=kosurf \
    -C panic=abort -C opt-level=3 -C codegen-units=1 -C lto=thin \
    -C target-cpu=cortex-a53 --cfg kosurf_neon \
    "wpe/$target.rs" -o "$out/lib$target.a"
done
