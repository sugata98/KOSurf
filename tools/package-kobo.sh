#!/usr/bin/env bash
# SPDX-License-Identifier: GPL-3.0-or-later
# Build a private test installation in an empty staging folder.
# Run on Debian 12 with binutils, patchelf, dpkg and ARM hard-float packages.
set -euo pipefail
src=$(cd "$(dirname "$0")/.." && pwd)
out=$(realpath "${1:?Chromium output folder}")
ink=$(realpath "${2:?libkosurf-eink.so}")
debs=$(realpath "${3:?folder of Debian armhf runtime packages}")
stage=$(realpath -m "${4:?new staging folder}")
mkdir "$stage"
app="$stage/.adds/kosurf"
plugin="$stage/.adds/koreader/plugins/kosurf.koplugin"
mkdir -p "$app"/{lib,licenses,fonts,ui} "$plugin" "$stage/kosurf"
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
for f in "$debs"/*.deb; do
  case "$(dpkg-deb -f "$f" Architecture)" in armhf|all) ;; *) exit 1;; esac
  dpkg-deb -x "$f" "$tmp"
  basename "$f" >> "$app/licenses/debian-packages.txt"
done
for f in "$tmp"/usr/share/doc/*/copyright; do
  cp -L "$f" "$app/licenses/$(basename "$(dirname "$f")").txt"
done
for f in "$tmp"/{,usr/}lib/arm-linux-gnueabihf/*.so*; do
  name=$(basename "$f")
  case "$name" in
    libnss_compat*|libnss_hesiod*|libthread_db*|libmemusage*|libpcprofile*) continue;;
  esac
  soname=$(readelf -d "$f" | sed -n 's/.*(SONAME).*\[\(.*\)\].*/\1/p')
  if [[ "$name" == "$soname" || "$name" == *softokn* || "$name" == *freebl* || "$name" == libnssckbi* ]]; then
    cp -L "$f" "$app/lib/$name"
  fi
done
cp "$tmp"/usr/lib/arm-linux-gnueabihf/*.chk "$app/lib/"
cp "$tmp"/usr/share/fonts/truetype/dejavu/DejaVu{Sans,Serif,SansMono}{,-Bold}.ttf "$app/fonts/"
cp "$src/kobo/fonts.conf" "$app/fonts/"
cp "$src"/{LICENSE,NOTICE.md,kobo/kosurf.sh} "$app/"
cp "$src"/koreader/kosurf.koplugin/*.lua "$plugin/"
cp "$out"/{kosurf,content_shell.pak,icudtl.dat,snapshot_blob.bin,v8_context_snapshot.bin} "$app/"
# ANGLE and SwiftShader, loaded from next to kosurf when a page uses WebGL.
cp "$out"/{libEGL.so,libGLESv2.so,libvulkan.so.1,libvk_swiftshader.so,vk_swiftshader_icd.json} "$app/"
cp "$out"/ui/{*.html,*.css,article.js,bridge.js,keyboard.js,library.js,toolbar.js,en-US.pak} "$app/ui/"
cp -R "$src/kobo/fonts" "$app/ui/fonts"
cp "$ink" "$app/libkosurf-eink.so"
arm-linux-gnueabihf-gcc -O2 -Wall -Wextra -Werror -static -s \
  "$src/kobo/guard.c" -o "$app/kosurf-guard"
sh "$src/tools/make-profile-image.sh" "$app/profile-empty.img"
gzip -9 "$app/profile-empty.img"
cd "$app"
chmod +x kosurf kosurf.sh lib/ld-linux-armhf.so.3
patchelf --set-interpreter /mnt/onboard/.adds/kosurf/lib/ld-linux-armhf.so.3 kosurf
for f in kosurf libkosurf-eink.so libEGL.so libGLESv2.so libvulkan.so.1 libvk_swiftshader.so lib/*.so*; do
  readelf -d "$f" | sed -n 's/.*(NEEDED).*\[\(.*\)\].*/\1/p'
done | sort -u | while read -r name; do
  test -f "lib/$name" || { echo "Missing $name" >&2; exit 1; }
done
