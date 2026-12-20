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

mkdir -p "${DATA}" "${DATA}/profile" "${DATA}/tmp" "${LIBRARY}"
rm -f "${DATA}/handoff"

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
export TMPDIR="${DATA}/tmp"
export HOME="${DATA}"
# Fonts KOSurf ships with, for its own pages and for the web.
[ -d "${KOSURF_DIR}/fonts" ] && export FONTCONFIG_PATH="${KOSURF_DIR}/fonts"

cd "${KOSURF_DIR}" || exit 1

# Scope the ARM runtime to Chromium and its children only.
ulimit -c 0
LD_LIBRARY_PATH="${KOSURF_DIR}/lib" ./kosurf \
  --ozone-platform=kosurf --no-zygote --no-sandbox \
  --disable-gpu --in-process-gpu --disable-gpu-compositing \
  --disable-software-rasterizer --disable-dev-shm-usage \
  --enable-low-end-device-mode --renderer-process-limit=2 \
  --disable-smooth-scrolling --disable-background-networking \
  --disable-component-update --mute-audio --js-flags=--jitless \
  --enable-features=NetworkServiceInProcess2 --enable-logging=stderr \
  --disk-cache-size=16777216 --user-data-dir="${DATA}/profile" \
  --kosurf-data="${DATA}" --kosurf-library="${LIBRARY}" \
  --kosurf-rotation="${ROTATION}" -- "$@" >"${DATA}/kosurf.log" 2>&1
status=$?

# Make sure positions and the handoff note are on the storage before the
# device sleeps or someone plugs in USB.
sync
exit "${status}"
