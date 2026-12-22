#!/usr/bin/env bash
# Copyright (C) 2026 Sugata Roy
# SPDX-License-Identifier: GPL-3.0-or-later
#
# Builds KOSurf's WebKit engine for the Kobo, in an empty staging folder:
#
#   package-kobo-wpe.sh WPE_OUT FBINK_BUILD STAGE
#
# WPE_OUT is a folder made by make-wpe-root.sh. Run on Debian with
# gcc-arm-linux-gnueabihf, e2fsprogs, gzip and Rust (see docs/NATIVE-HOME.md).
# STAGE gets the files to copy
# to the root of the Kobo's storage:
#   .adds/kosurf-webkit/   kosurf.sh, kosurf-wpe-guard, kosurf-wpe-power, engine.img,
#                          profile-empty.img.gz, licences
#   .adds/koreader/plugins/kosurf.koplugin/
set -euo pipefail
src=$(cd "$(dirname "$0")/.." && pwd)
wpe=$(realpath "${1:?folder from make-wpe-root.sh}")
fb=$(realpath "${2:?FBInk folder with Release/static and libi2c-staged}")
stage=$(realpath -m "${3:?new staging folder}")
mkdir "$stage"
app="$stage/.adds/kosurf-webkit"
plugin="$stage/.adds/koreader/plugins/kosurf.koplugin"
mkdir -p "$app/licenses" "$plugin"
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT

# Link the Rust host, privilege guard and display driver. FBInk is external.
archives=${KOSURF_RUST_ARCHIVES:-$tmp/archives}
if [[ -z ${KOSURF_RUST_ARCHIVES:-} ]]; then
  "$src/tools/build-wpe-browser.sh" "$archives"
fi
"$src/tools/link-wpe-rust.sh" "$archives" "$wpe" "$fb" "$tmp"
install -m 755 "$tmp/kosurf-wpe-guard" "$app/kosurf-wpe-guard"
ink=$tmp/libkosurf-eink.so

if [[ -n ${KOSURF_POWER_BIN:-} ]]; then
  install -m 755 "$KOSURF_POWER_BIN" "$app/kosurf-wpe-power"
else
  "$src/tools/build-wpe-power.sh" "$app/kosurf-wpe-power"
fi

# Optional static supervisor. The Debian packager can use a host cross-build.
if [[ -n ${KOSURF_SUPERVISOR_BIN:-} ]]; then
  install -m 755 "$KOSURF_SUPERVISOR_BIN" "$app/kosurf-supervisor"
elif command -v rustc >/dev/null && compgen -G "$(rustc --print target-libdir --target armv7-unknown-linux-musleabihf)/libstd-*.rlib" >/dev/null; then
  "$src/tools/build-wpe-supervisor.sh" "$app/kosurf-supervisor"
else
  echo "ARM Rust target unavailable, packaging the shell launcher only" >&2
fi

# The engine image: the Debian tree plus KOSurf's own files in /opt/kosurf.
root="$tmp/root"
cp -a "$wpe/root" "$root"
opt="$root/opt/kosurf"
mkdir -p "$opt/articles"
install -m 755 "$tmp/kosurf-wpe" "$opt/kosurf-wpe"
install -m 644 "$ink" "$opt/libkosurf-eink.so"
install -m 644 "$src"/wpe/{start.html,demos.html,self-test.html,bench.html} "$opt/"
# A clean checkout has no private preview articles.
if [[ -f "$src/preview/articles/a.html" && -f "$src/preview/articles/b.html" ]]; then
  install -m 644 "$src"/preview/articles/{a,b}.html "$opt/articles/"
else
  install -m 644 "$src/wpe/sample.html" "$opt/articles/a.html"
  sed 's/class="standard"/class="reader"/' "$src/wpe/sample.html" >"$opt/articles/b.html"
  sed -i 's/Postgres to FoundationDB/Counting in binary/g' "$opt/demos.html"
fi
# --self-test's nested frames (Article mode applies under articles/ only).
install -d "$opt/articles/test"
install -m 644 "$src"/wpe/frame-test/{top,a,b}.html "$opt/articles/test/"
# Only the isolated article script needs JavaScript.
mkdir -p "$opt/ui"
install -m 644 "$src/chromium/shell/ui/article.js" "$opt/ui/"
: >"$root/etc/resolv.conf"
: >"$root/mnt/onboard/.kobo/version"
mkdir -p "$root/home/kosurf"
size=$(( $(du -sm "$root" | cut -f1) * 110 / 100 + 16 ))
mke2fs -q -t ext4 -m 0 -L kosurf-engine -d "$root" \
  -O ^has_journal,^metadata_csum,^metadata_csum_seed,^orphan_file,^64bit \
  "$app/engine.img" "${size}M"

sh "$src/tools/make-profile-image.sh" "$tmp/profile-empty.img" 256M
gzip -9c "$tmp/profile-empty.img" >"$app/profile-empty.img.gz"
install -m 755 "$src/wpe/kosurf.sh" "$app/kosurf.sh"
cp "$src"/{LICENSE,NOTICE.md} "$app/"
cp "$wpe/packages" "$app/licenses/debian-packages.txt"
cp "$wpe"/licenses/*.txt "$app/licenses/"
cp "$src"/koreader/kosurf.koplugin/*.lua "$plugin/"
echo "engine.img: ${size} MB; staged in $stage"
