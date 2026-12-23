#!/bin/bash
# Copyright (C) 2026 Sugata Roy
# SPDX-License-Identifier: GPL-3.0-or-later
#
# Builds WPE WebKit for KOSurf: Debian's 2.54.5 source, tuned for the Kobo
# Libra Colour's CPU (Cortex-A53, 32-bit, NEON) and without what KOSurf
# does not use (video, audio, WebRTC, speech, spell check, the accessibility
# bridge, the bubblewrap sandbox, the demo browser). Cross-compiled with
# clang against an unpacked armhf sysroot from the same Debian snapshot as
# the engine image (wpe/snapshot), with Debian's install paths, so the
# result drops into the image in place of Debian's build.
#
#   sudo-capable x86-64 Linux, about 25 GB free and as many cores as
#   possible (32 cores: about 40 minutes). Run as a user with sudo:
#     tools/build-webkit.sh
#   Result: /srv/sid/build/wpewebkit-kobo.tar.gz, for
#     tools/make-wpe-root.sh OUT wpewebkit-kobo.tar.gz
#
# Tuning it with a recording of real browsing takes two builds:
#     tools/build-webkit.sh record
#   gives wpewebkit-kobo-record.tar.gz. Make an engine root with it, and run
#   a WPE browser from that root on 32-bit Arm Linux, started directly with
#   LLVM_PROFILE_FILE=DIR/%c%m.profraw set. (Not with kosurf-wpe-guard, which
#   clears that setting.) Browse, merge the files with llvm-profdata from the
#   same LLVM version, and build again:
#     tools/build-webkit.sh kobo.profdata
set -eux
S=/srv/sid
MODE=${1:-plain}
case $MODE in
plain|record) ;;
*) test -s "$MODE"; sudo mkdir -p $S/build; sudo cp "$MODE" $S/build/kobo.profdata; MODE=tuned ;;
esac
# The same snapshot date as the engine image.
SNAP=$(tr -d '[:space:]' <"$(dirname "$0")/../wpe/snapshot")
M=http://snapshot.debian.org/archive/debian/$SNAP
# A Debian sid chroot with the source.
if [ ! -x $S/usr/bin/apt-get ]; then
  sudo apt-get -qq update
  sudo apt-get -qq install -y debootstrap debian-archive-keyring
  sudo debootstrap --variant=buildd --keyring=/usr/share/keyrings/debian-archive-keyring.gpg sid $S $M
fi
echo "deb [check-valid-until=no] $M sid main
deb-src [check-valid-until=no] $M sid main" | sudo tee $S/etc/apt/sources.list >/dev/null
for d in proc sys dev dev/pts; do mountpoint -q $S/$d || sudo mount --bind /$d $S/$d; done
[ -d $S/build/wpewebkit-2.54.5 ] ||
  sudo chroot $S sh -c 'apt-get -qq update && apt-get -qq install -y dpkg-dev && mkdir -p /build && cd /build && apt-get source -qq wpewebkit=2.54.5-1'
sudo tee $S/build/inner.sh >/dev/null <<'INNER'
set -eux
SNAP=$1 MODE=$2
DEBIAN_FRONTEND=noninteractive apt-get -y -q --no-install-recommends install \
  clang lld llvm cmake ninja-build gperf ruby unifdef python3 perl libwayland-bin \
  libglib2.0-dev-bin pkgconf
# 1. The armhf sysroot: headers and libraries, unpacked (not installed).
R=/sysroot
RT=$(clang -print-resource-dir)/lib/linux
# A sysroot from an earlier version of this script lacks the profile runtime.
if [ ! -f $R/usr/include/stdio.h ] || [ ! -f $R$RT/libclang_rt.profile-armhf.a ]; then
A=/build/apt; rm -rf $A; mkdir -p $A/lists/partial $A/cache/partial; touch $A/status
echo "deb [check-valid-until=no] http://snapshot.debian.org/archive/debian/$SNAP sid main" > $A/sources.list
O="-o Dir::Etc::sourcelist=$A/sources.list -o Dir::Etc::sourceparts=- -o Dir::State::Lists=$A/lists
 -o Dir::State::status=$A/status -o Dir::Cache::archives=$A/cache -o APT::Architecture=armhf
 -o APT::Architectures=armhf -o APT::Install-Recommends=false -o Debug::NoLocking=true"
apt-get $O -q update
P="libc6-dev libstdc++-14-dev libgcc-14-dev linux-libc-dev libicu-dev libharfbuzz-dev
 libfreetype-dev libfontconfig-dev libepoxy-dev libgbm-dev libdrm-dev libgcrypt20-dev
 libsoup-3.0-dev libsqlite3-dev libxml2-dev libxslt1-dev libtasn1-6-dev libwpe-1.0-dev
 libwpebackend-fdo-1.0-dev libwayland-dev libjpeg-dev libpng-dev libwebp-dev libavif-dev
 libjxl-dev liblcms2-dev libhyphen-dev libxkbcommon-dev libbrotli-dev zlib1g-dev
 libglib2.0-dev libegl-dev libgles-dev libwoff-dev libexpat1-dev libsystemd-dev libinput-dev
 libudev-dev libclang-rt-$(clang -dumpversion | cut -d. -f1)-dev"
apt-get $O -qq -y --download-only install $(for p in $P; do echo $p:armhf; done)
rm -rf $R; mkdir -p $R
for f in $A/cache/*.deb; do dpkg-deb -x $f $R; done
# Debian's merged /usr: the C library's linker script names /lib.
for d in bin sbin lib; do [ -e $R/$d ] || ln -s usr/$d $R/$d; done
fi
# Absolute library links in the sysroot must point inside it.
find $R -type l -lname '/*' ! -lname "$R/*" | while read l; do ln -sf "$R$(readlink "$l")" "$l"; done
# The profile runtime for armhf, where the host's clang looks for it.
mkdir -p $RT
cp $R$RT/libclang_rt.profile-armhf.a $RT/
# 2. Toolchain.
F="-mcpu=cortex-a53 -mfpu=crypto-neon-fp-armv8 -mfloat-abi=hard -mthumb"
cat > /build/kobo.cmake <<TC
set(CMAKE_SYSTEM_NAME Linux)
set(CMAKE_SYSTEM_PROCESSOR armv7l)
set(CMAKE_SYSROOT $R)
set(CMAKE_C_COMPILER clang)
set(CMAKE_CXX_COMPILER clang++)
set(CMAKE_C_COMPILER_TARGET arm-linux-gnueabihf)
set(CMAKE_CXX_COMPILER_TARGET arm-linux-gnueabihf)
set(CMAKE_C_FLAGS_INIT "$F")
set(CMAKE_CXX_FLAGS_INIT "$F")
set(CMAKE_EXE_LINKER_FLAGS_INIT "-fuse-ld=lld")
set(CMAKE_SHARED_LINKER_FLAGS_INIT "-fuse-ld=lld")
set(CMAKE_MODULE_LINKER_FLAGS_INIT "-fuse-ld=lld")
set(CMAKE_FIND_ROOT_PATH_MODE_PROGRAM NEVER)
set(CMAKE_FIND_ROOT_PATH_MODE_LIBRARY ONLY)
set(CMAKE_FIND_ROOT_PATH_MODE_INCLUDE ONLY)
set(CMAKE_FIND_ROOT_PATH_MODE_PACKAGE ONLY)
TC
export PKG_CONFIG_SYSROOT_DIR=$R
export PKG_CONFIG_LIBDIR=$R/usr/lib/arm-linux-gnueabihf/pkgconfig:$R/usr/share/pkgconfig
# 3. Configure: Debian's paths, without media, spell check, speech,
# accessibility bridge, sandbox helper or demo browser.
B=/build/out; rm -rf $B
OPT=-O2 NAME=wpewebkit-kobo; set --
case $MODE in
record)
  # Counters live in a mapped file, because WebKit's processes are killed
  # rather than left to exit. Value profiling makes that file unreadable on
  # 32-bit Arm, so it is off.
  OPT="-O2 -mllvm -runtime-counter-relocation -mllvm -disable-vp=true" NAME=wpewebkit-kobo-record
  set -- -DENABLE_LLVM_PROFILE_GENERATION=ON ;;
tuned)
  OPT=-O3
  set -- -DUSE_PGO_PROFILE=ON -DPGO_PROFILE_PATH=/build/kobo.profdata -DLTO_MODE=thin ;;
esac
cmake -S /build/wpewebkit-2.54.5 -B $B -G Ninja \
  -DCMAKE_TOOLCHAIN_FILE=/build/kobo.cmake -DPORT=WPE -DCMAKE_BUILD_TYPE=Release \
  -DCMAKE_INSTALL_PREFIX=/usr -DCMAKE_INSTALL_LIBDIR=lib/arm-linux-gnueabihf \
  -DCMAKE_INSTALL_LIBEXECDIR=lib/arm-linux-gnueabihf -DCMAKE_BUILD_WITH_INSTALL_RPATH=ON \
  -DCMAKE_C_FLAGS_RELEASE="$OPT -DNDEBUG -DG_DISABLE_CAST_CHECKS" \
  -DCMAKE_CXX_FLAGS_RELEASE="$OPT -DNDEBUG -DG_DISABLE_CAST_CHECKS" \
  -DENABLE_DOCUMENTATION=OFF -DENABLE_INTROSPECTION=OFF -DENABLE_BUBBLEWRAP_SANDBOX=OFF \
  -DENABLE_MINIBROWSER=OFF -DENABLE_WPE_QT_API=OFF -DENABLE_VIDEO=OFF -DENABLE_WEB_AUDIO=OFF \
  -DENABLE_MEDIA_STREAM=OFF -DENABLE_WEB_RTC=OFF -DENABLE_SPEECH_SYNTHESIS=OFF \
  -DENABLE_SPELLCHECK=OFF -DUSE_ATK=OFF -DUSE_GSTREAMER=OFF -DUSE_LIBBACKTRACE=OFF \
  -DENABLE_GAMEPAD=OFF -DENABLE_WPE_PLATFORM_DRM=OFF -DENABLE_WPE_PLATFORM_WAYLAND=OFF \
  -DENABLE_JOURNALD_LOG=OFF -DUSE_SYSTEM_SYSPROF_CAPTURE=NO -DENABLE_API_TESTS=OFF "$@"
ninja -C $B -j"$(nproc)"
rm -rf /build/install
# Not "ninja install", which compiles a third of WebKit again first.
DESTDIR=/build/install cmake --install $B
tar -C /build/install -czf /build/$NAME.tar.gz .
echo BUILD-OK
INNER
sudo chroot $S bash /build/inner.sh $SNAP $MODE
