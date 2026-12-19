#!/usr/bin/env bash
# Copyright (C) 2026 Sugata Roy
# SPDX-License-Identifier: GPL-3.0-or-later
#
# Builds libkosurf-eink.so for the Kobo (armv7, hard float) and runs the
# refresh-policy tests on the build machine.
#
#   eink/build.sh <chromium/src> [out-dir]
#
# Uses the clang and the Debian armhf sysroot that come with a Chromium
# checkout, so the library is built for the same C library as the browser.
set -euo pipefail

src=${1:?usage: build.sh <chromium/src> [out-dir]}
here=$(cd "$(dirname "$0")" && pwd)
out=$(mkdir -p "${2:-$here/out}" && cd "${2:-$here/out}" && pwd)

# FBInk at a fixed commit: the newest release predates the Libra Colour.
FBINK_URL=https://github.com/NiLuJe/FBInk.git
FBINK_COMMIT=bab62e96716ef978dab52048eb4d1c79a8eecfa7

llvm="$src/third_party/llvm-build/Release+Asserts/bin"
sysroot="$src/build/linux/debian_bullseye_armhf-sysroot"
[ -x "$llvm/clang" ] || { echo "no clang in $llvm" >&2; exit 1; }
[ -d "$sysroot" ] || { echo "no armhf sysroot at $sysroot" >&2; exit 1; }

target="--target=arm-linux-gnueabihf --sysroot=$sysroot -march=armv7-a -mfpu=neon -mfloat-abi=hard -mthumb"
cc="$llvm/clang $target"

# 1. Policy tests, natively.
"$llvm/clang" -std=c11 -Wall -Wextra -Werror -O1 \
  -o "$out/policy_test" "$here/tests/policy_test.c" "$here/src/policy.c"
"$out/policy_test"

# 2. FBInk, as a position-independent static library for Kobo.
fb="$out/fbink"
if [ ! -d "$fb/.git" ]; then
  git clone -q "$FBINK_URL" "$fb"
fi
git -C "$fb" fetch -q origin "$FBINK_COMMIT" 2>/dev/null || true
git -C "$fb" checkout -q "$FBINK_COMMIT"
git -C "$fb" submodule update -q --init --depth 1 i2c-tools font8x8 libunibreak
make -C "$fb" -s clean >/dev/null 2>&1 || true
make -C "$fb" -s staticlib KOBO=true MINIMAL=true PIC=true \
  CC="$cc" AR="$llvm/llvm-ar" RANLIB="$llvm/llvm-ar s" STRIP="$llvm/llvm-strip"
fblib=$(find "$fb/Release" -name 'libfbink.a' | head -1)
[ -f "$fblib" ] || { echo "FBInk did not build" >&2; exit 1; }

# 3. The library itself.
$cc -std=gnu11 -O2 -fPIC -fvisibility=hidden -Wall -Wextra -Werror \
  -DFBINK_FOR_KOBO -I"$here/include" -I"$fb" \
  -shared -Wl,-soname,libkosurf-eink.so -Wl,--no-undefined -fuse-ld=lld \
  -o "$out/libkosurf-eink.so" \
  "$here/src/kosurf_eink.c" "$here/src/policy.c" \
  "$fblib" "$fb/libi2c-staged/lib/libi2c.a" -lm
"$llvm/llvm-strip" --strip-unneeded "$out/libkosurf-eink.so"

echo "built $out/libkosurf-eink.so"
"$llvm/llvm-readelf" --dyn-syms "$out/libkosurf-eink.so" | grep -o 'kosurf_eink_[a-z_]*' | sort
