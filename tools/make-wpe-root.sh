#!/usr/bin/env bash
# Copyright (C) 2026 Sugata Roy
# SPDX-License-Identifier: GPL-3.0-or-later
#
# Assemble the Debian armhf file tree that KOSurf's WebKit engine runs in,
# and a sysroot with the headers to build kosurf-wpe against it.
#
#   make-wpe-root.sh OUT [webkit.tar.gz]
#
# With webkit.tar.gz (from tools/build-webkit.sh), its WebKit replaces
# Debian's: same version and paths, built for the Kobo's CPU.
#
# Packages come from the dated Debian snapshot in wpe/snapshot, so the same
# date always gives the same versions. Run on Debian (any architecture) with
# apt, dpkg, libglib2.0-bin, shared-mime-info and binutils-arm-linux-gnueabihf
# (for arm-linux-gnueabihf-strip) installed. Writes:
#   OUT/root      the runtime tree (packaged by package-kobo-wpe.sh)
#   OUT/sysroot   headers and libraries for the cross compiler
#   OUT/packages  the exact package versions, for the licence notice
set -euo pipefail
src=$(cd "$(dirname "$0")/.." && pwd)
out=$(realpath -m "${1:?output folder}")
tuned=${2:+$(realpath "$2")}
stamp=$(tr -d '[:space:]' <"$src/wpe/snapshot")
[ ! -e "$out" ] || { echo "$out exists; give a new folder" >&2; exit 1; }
mkdir -p "$out"/{apt/lists/partial,apt/cache/partial,debs,dev-debs,root,sysroot}
touch "$out/apt/status"
# Plain HTTP: apt checks the archive's signatures with debian-archive-keyring.
echo "deb [check-valid-until=no] http://snapshot.debian.org/archive/debian/$stamp sid main" \
  >"$out/apt/sources.list"
apt_opts=(
  -o Dir::Etc::sourcelist="$out/apt/sources.list" -o Dir::Etc::sourceparts=-
  -o Dir::State::Lists="$out/apt/lists" -o Dir::State::status="$out/apt/status"
  -o Dir::Cache::archives="$out/apt/cache" -o APT::Architecture=armhf
  -o APT::Architectures=armhf -o Acquire::Languages=none
  -o APT::Install-Recommends=false -o Debug::NoLocking=true
)
list() { grep -v '^#' "$1" | sed '/^\s*$/d' | sed 's/$/:armhf/'; }

apt-get "${apt_opts[@]}" -q -o APT::Update::Error-Mode=any update
# Resolve against an empty system, so every dependency is fetched.
apt-get "${apt_opts[@]}" -qq -y --download-only install $(list "$src/wpe/packages.txt")
mv "$out"/apt/cache/*.deb "$out/debs/"
apt-get "${apt_opts[@]}" -qq -y --download-only install \
  $(list "$src/wpe/packages.txt") $(list "$src/wpe/dev-packages.txt")
mv "$out"/apt/cache/*.deb "$out/dev-debs/"

for f in "$out"/debs/*.deb; do
  dpkg-deb -x "$f" "$out/root"
  dpkg-deb -f "$f" Package Version Architecture | paste -sd' ' >>"$out/packages"
done
for f in "$out"/dev-debs/*.deb; do dpkg-deb -x "$f" "$out/sysroot"; done
sort -o "$out/packages" "$out/packages"
if [ -n "$tuned" ]; then
  for d in "$out/root" "$out/sysroot"; do
    rm -rf "$d"/usr/lib/arm-linux-gnueabihf/libWPEWebKit-2.0.so* \
      "$d"/usr/lib/arm-linux-gnueabihf/wpe-webkit-2.0
  done
  rm -rf "$out/sysroot/usr/include/wpe-webkit-2.0"
  tar -xzf "$tuned" -C "$out/sysroot" ./usr
  tar -xzf "$tuned" -C "$out/root" ./usr/lib
  # Symbols stay in the sysroot copy for debugging; the image gets none.
  find "$out/root/usr/lib/arm-linux-gnueabihf" -maxdepth 2 \( -name 'libWPEWebKit-2.0.so.*' \
    -o -name 'WPE*Process' -o -name 'libWPEInjectedBundle.so' \) -type f \
    -exec arm-linux-gnueabihf-strip --strip-unneeded {} +
  echo "libwpewebkit-2.0-1 (KOSurf build for Cortex-A53, from $(basename "$tuned"))" >>"$out/packages"
fi

r="$out/root"
# Debian's merged /usr: the loader and libraries are found through these.
for d in bin sbin lib; do [ -e "$r/$d" ] || ln -s "usr/$d" "$r/$d"; done
# Caches that Debian's install scripts would normally build.
glib-compile-schemas "$r/usr/share/glib-2.0/schemas"
update-mime-database "$r/usr/share/mime" >/dev/null
mkdir -p "$r/etc/ssl/certs"
cat "$r"/usr/share/ca-certificates/mozilla/*.crt >"$r/etc/ssl/certs/ca-certificates.crt"
# The browser's identity inside the image: KOSurf's user, and AID_INET,
# the Android group that Kobo kernels require for internet sockets.
printf 'root:x:0:0::/root:/bin/false\nkosurf:x:64723:64723::/home/kosurf:/bin/false\n' >"$r/etc/passwd"
printf 'root:x:0:\nkosurf:x:64723:\ninet:x:3003:kosurf\n' >"$r/etc/group"
printf 'hosts: files dns\n' >"$r/etc/nsswitch.conf"
printf '127.0.0.1 localhost\n::1 localhost\n' >"$r/etc/hosts"
: >"$r/etc/resolv.conf"   # the launcher copies the Kobo's in
mkdir -p "$r"/{dev,proc,sys,tmp,home/kosurf,mnt/onboard/.kobo,opt/kosurf}
chmod 1777 "$r/tmp"
# Licences travel with the image; manuals and translations do not.
mkdir -p "$out/licenses"
for f in "$r"/usr/share/doc/*/copyright; do
  cp -L "$f" "$out/licenses/$(basename "$(dirname "$f")").txt"
done
rm -rf "$r"/usr/share/{doc,man,info,locale,lintian,bash-completion,bug} \
  "$r"/usr/lib/systemd "$r"/usr/lib/arm-linux-gnueabihf/systemd \
  "$r"/usr/bin/systemd* "$r"/usr/bin/journalctl "$r"/usr/bin/busctl \
  "$r"/usr/include "$r"/var/lib/dpkg "$r"/var/cache "$r"/var/log
echo "root: $(du -sh "$r" | cut -f1), $(wc -l <"$out/packages") packages from snapshot $stamp"
