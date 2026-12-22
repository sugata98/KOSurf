#!/bin/sh
# SPDX-License-Identifier: GPL-3.0-or-later
# Link the three ARM Rust archives against the packaged runtime and FBInk.
set -eu
dir=${1:?Rust archive folder}
wpe=${2:?WPE build folder}
fb=${3:?FBInk build folder}
out=${4:?output folder}
mkdir -p "$out"
cc=arm-linux-gnueabihf-gcc
lib=$wpe/root/usr/lib/arm-linux-gnueabihf
"$cc" -s -Wl,--gc-sections "$dir/libhost.a" -o "$out/kosurf-wpe" -L"$lib" \
  -l:libWPEWebKit-2.0.so.1 -l:libWPEBackend-fdo-1.0.so.1 -l:libwpe-1.0.so.1 \
  -l:libwayland-server.so.0 -l:libgobject-2.0.so.0 -l:libglib-2.0.so.0 \
  -l:libgio-2.0.so.0 -l:libfreetype.so.6 -ldl -lpthread -lm \
  -Wl,-rpath-link="$lib" -Wl,--allow-shlib-undefined
"$cc" -s -static -Wl,--gc-sections "$dir/libguard.a" -o "$out/kosurf-wpe-guard" -ldl -lpthread -lm
echo '{ global: kosurf_eink_*; local: *; };' >"$dir/eink.exports"
"$cc" -s -shared -Wl,-soname,libkosurf-eink.so -Wl,--no-undefined -Wl,--gc-sections \
 -Wl,--version-script="$dir/eink.exports" -Wl,-u,kosurf_eink_open -o "$out/libkosurf-eink.so" \
 "$dir/libink.a" "$fb/Release/static/libfbink.a" "$fb/libi2c-staged/lib/libi2c.a" -ldl -lpthread -lm
