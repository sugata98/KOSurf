#!/bin/sh
# Copyright (C) 2026 Sugata Roy
# SPDX-License-Identifier: GPL-3.0-or-later
#
# Starts KOSurf on a Kobo and waits for it to close. Run by the KOReader
# plugin, which has already let go of the screen and the buttons.
#
#   kosurf.sh [address]
#
# With no address KOSurf opens the library. When KOSurf closes because the
# power button was pressed it leaves data/handoff behind (reason=sleep, and
# url= the page you were on) for the launcher to act on.
#
# Settings come from the environment, so the launcher can pass them:
#   KOSURF_ROTATION   0, 90, 180 or 270 (degrees clockwise)
#   KOSURF_LIBRARY    folder of saved pages (default /mnt/onboard/kosurf)
#   KOSURF_EINK_*     refresh settings, read by libkosurf-eink (docs/DESIGN.md)

KOSURF_DIR="${KOSURF_DIR:-$(cd "$(dirname "$0")" && pwd)}"
DATA="${KOSURF_DIR}/data"
LIBRARY="${KOSURF_LIBRARY:-/mnt/onboard/kosurf}"
ROTATION="${KOSURF_ROTATION:-0}"

case "${ROTATION}" in
  0|90|180|270) ;;
  *) ROTATION=0 ;;
esac

if [ ! -x "${KOSURF_DIR}/kosurf" ]; then
  echo "KOSurf: ${KOSURF_DIR}/kosurf is missing" >&2
  exit 127
fi

mkdir -p "${DATA}" "${LIBRARY}"
rm -f "${DATA}/handoff"

# Platform facts only. These are hints, not proof that a renderer is isolated.
platform_report() {
  printf 'kernel=%s\narch=%s\nuid=%s\nutc=%s\n' "$(uname -r)" "$(uname -m)" "$(id -u)" "$(date -u +%Y-%m-%dT%H:%M:%SZ)"
  for ns in user pid net mnt; do
    if [ -L "/proc/self/ns/$ns" ]; then state=present; else state=unknown; fi
    printf 'namespace_%s=%s\n' "$ns" "$state"
  done
  for path in /proc/sys/user/max_user_namespaces /proc/sys/kernel/unprivileged_userns_clone /proc/sys/kernel/seccomp/actions_avail; do
    if [ -r "$path" ]; then printf '%s=%s\n' "${path##*/}" "$(cat "$path")"; fi
  done
  grep -E '^(Seccomp|NoNewPrivs):' /proc/self/status
  if [ -r /proc/config.gz ] && command -v zcat >/dev/null; then
    zcat /proc/config.gz | grep -E '^(# )?CONFIG_(NAMESPACES|USER_NS|PID_NS|NET_NS|SECCOMP|SECCOMP_FILTER)(=| is not set)'
  fi
}
if [ ! -f "$DATA/platform-v1.txt" ]; then
  (umask 077; platform_report >"$DATA/platform-v1.txt" 2>/dev/null)
fi

# Keep the last run's log for when something goes wrong.
[ -f "${DATA}/kosurf.log" ] && mv -f "${DATA}/kosurf.log" "${DATA}/kosurf.old.log"

export KOSURF_EINK_LIB="${KOSURF_DIR}/libkosurf-eink.so"
# Use greyscale partials for motion, then a colour flash on Kaleido.
export KOSURF_EINK_FLASH_AREA="${KOSURF_EINK_FLASH_AREA:-75}"
export KOSURF_EINK_FAST="${KOSURF_EINK_FAST:-GL16}"
export KOSURF_EINK_QUALITY="${KOSURF_EINK_QUALITY:-GC16}"
export KOSURF_EINK_SETTLE_MS="${KOSURF_EINK_SETTLE_MS:-1600}"
export KOSURF_EINK_FULL_EVERY="${KOSURF_EINK_FULL_EVERY:-5}"
unset LD_PRELOAD LD_LIBRARY_PATH
export FONTCONFIG_FILE="${KOSURF_DIR}/fonts/fonts.conf"
# A private session folder on the stock Linux temporary filesystem.
SESSION=$(mktemp -d /tmp/kosurf.XXXXXX) || exit 125
export HOME="$SESSION/browser"
export TMPDIR="$HOME/tmp"
PROFILE="$HOME/profile"
mounted() { grep -qs " $1 " /proc/mounts; }
cleanup() {
  if mounted "$PROFILE"; then
    sync
    umount "$PROFILE" 2>/dev/null || umount -l "$PROFILE" 2>/dev/null
  fi
  # Never delete through a profile that is still mounted.
  mounted "$PROFILE" || rm -rf "$SESSION"
  # Give the second CPU core back to the system's power saving.
  if [ -n "$CPU1_WAS" ]; then echo "$CPU1_WAS" >"$CPU1" 2>/dev/null; fi
}
CPU1=${KOSURF_CPU1:-/sys/devices/system/cpu/cpu1/online}
CPU1_WAS=
trap cleanup EXIT
# The Kobo keeps its second core asleep to save power. Web pages, and bot
# checks such as Cloudflare's above all, need both: with one core they run
# out of time. Wake it while KOSurf runs.
if [ -w "$CPU1" ]; then
  CPU1_WAS=$(cat "$CPU1" 2>/dev/null)
  echo 1 >"$CPU1" 2>/dev/null
fi
mkdir -p "$TMPDIR" "$PROFILE" || exit 125
for f in orientation article-mode positions.json; do
  if [ -f "$DATA/$f" ]; then cp "$DATA/$f" "$HOME/$f" || exit 125; fi
done
chmod 711 "$SESSION" && chmod 700 "$HOME" &&
  chown -R 64723:64723 "$HOME" || exit 125

# The saved profile (cookies, sign-ins, site data) lives in a Linux-format
# image on the Kobo's storage, because that storage is FAT and cannot keep
# files private to one user. It is mounted only for this session, owned by
# the browser's own user. Without it the profile lasts one session.
PROFILE_IMAGE="${DATA}/profile.img"
if [ ! -e "$PROFILE_IMAGE" ] && [ -f "${KOSURF_DIR}/profile-empty.img.gz" ]; then
  # First run: unpack the empty image (256 MB) that the package ships.
  gunzip -c "${KOSURF_DIR}/profile-empty.img.gz" >"${PROFILE_IMAGE}.new" &&
    mv "${PROFILE_IMAGE}.new" "$PROFILE_IMAGE" || rm -f "${PROFILE_IMAGE}.new"
fi
if [ -f "$PROFILE_IMAGE" ] &&
   mount -t ext4 -o loop,nosuid,nodev,noexec,noatime \
     "$PROFILE_IMAGE" "$PROFILE" 2>"$SESSION/mount.err" &&
   chown 64723:64723 "$PROFILE" && chmod 700 "$PROFILE"; then
  echo "profile: saved" >"${DATA}/kosurf.log"
else
  if mounted "$PROFILE"; then umount "$PROFILE" 2>/dev/null; fi
  { echo "profile: this session only"
    [ -f "$PROFILE_IMAGE" ] || echo "profile: no ${PROFILE_IMAGE##*/}"
    cat "$SESSION/mount.err" 2>/dev/null; } >"${DATA}/kosurf.log"
  mounted "$PROFILE" && exit 125
  chown 64723:64723 "$PROFILE" || exit 125
fi
# Fonts KOSurf ships with, for its own pages and for the web.
[ -d "${KOSURF_DIR}/fonts" ] && export FONTCONFIG_PATH="${KOSURF_DIR}/fonts"

cd "${KOSURF_DIR}" || exit 1

# Developer switch: with a file named "devtools" next to this script,
# Chromium's remote debugging listens on the Kobo itself (127.0.0.1 only),
# for use through an SSH tunnel, and any Chromium flags written in that
# file are added (see "--no-remote-debugging" below). A file named "relaunch" there, made before KOSurf is
# closed, starts it again, so a change can be tried without touching the
# Kobo. Delete "devtools" to turn all of this off.
devtools() { [ -f "${KOSURF_DIR}/devtools" ]; }

# The Kobo can leave its loopback interface down, and then nothing on it can
# reach 127.0.0.1: not the debugging port, not pages served from the device.
ifconfig lo 127.0.0.1 up 2>/dev/null || true

# The screen is always drawn in software. Pages get WebGL, drawn on the CPU
# by SwiftShader, which many sites and Cloudflare's bot check expect. It is
# turned on only when every file it needs is here: a missing one makes
# Chromium's graphics setup fail, and that takes the whole browser down.
GPU="--disable-gpu --disable-software-rasterizer"
webgl=yes
for f in libEGL.so libGLESv2.so libvulkan.so.1 libvk_swiftshader.so \
         vk_swiftshader_icd.json; do
  [ -f "${KOSURF_DIR}/$f" ] || webgl=
done
if [ -n "$webgl" ]; then
  GPU="--use-gl=angle --use-angle=swiftshader --enable-unsafe-swiftshader"
fi
# Scope the ARM runtime to Chromium and its children only.
ulimit -c 0
while :; do
  rm -f "${KOSURF_DIR}/relaunch"
  # A new build staged as kosurf.new goes in now, while KOSurf is closed.
  if devtools && [ -f "${KOSURF_DIR}/kosurf.new" ]; then
    mv -f "${KOSURF_DIR}/kosurf.new" "${KOSURF_DIR}/kosurf" && sync
    echo "kosurf.sh: installed kosurf.new" >>"${DATA}/kosurf.log"
  fi
  # "--no-remote-debugging" in the devtools file keeps the rest of the
  # developer mode but closes the debugging port, which sites can notice.
  DEVTOOLS=
  if devtools; then
    DEVTOOLS=$(cat "${KOSURF_DIR}/devtools")
    case " $DEVTOOLS " in
      *" --no-remote-debugging "*)
        DEVTOOLS=$(echo " $DEVTOOLS " | sed 's/ --no-remote-debugging / /g') ;;
      *) DEVTOOLS="--remote-debugging-port=9222 $DEVTOOLS" ;;
    esac
  fi
  # shellcheck disable=SC2086 # GPU and DEVTOOLS hold several flags.
  LD_LIBRARY_PATH="${KOSURF_DIR}/lib" ./kosurf-guard \
    --ozone-platform=kosurf --no-zygote --no-sandbox \
    --in-process-gpu --disable-gpu-compositing ${GPU} \
    --disable-dev-shm-usage \
    --enable-low-end-device-mode --renderer-process-limit=2 \
    --disable-smooth-scrolling --disable-background-networking \
    --disable-component-update --mute-audio \
    --enable-features=NetworkServiceInProcess2 --enable-logging=stderr \
    --disk-cache-size=16777216 --user-data-dir="${PROFILE}" ${DEVTOOLS} \
    --kosurf-data="${HOME}" --kosurf-library="${LIBRARY}" \
    --kosurf-rotation="${ROTATION}" -- "$@" >>"${DATA}/kosurf.log" 2>&1
  status=$?
  devtools && [ -f "${KOSURF_DIR}/relaunch" ] || break
  # Start again from the script as it is now on disk, so a changed launcher
  # takes effect too. Close this session first: the profile must never be
  # mounted twice.
  echo "kosurf.sh: relaunching" >>"${DATA}/kosurf.log"
  rm -f "${KOSURF_DIR}/relaunch"
  sync
  cleanup
  trap - EXIT
  exec sh "$0" "$@"
done

# Make sure positions and the handoff note are on the storage before the
# device sleeps or someone plugs in USB.
sync
exit "${status}"
