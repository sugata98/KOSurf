#!/bin/sh
# Copyright (C) 2026 Sugata Roy
# SPDX-License-Identifier: GPL-3.0-or-later
#
# Starts KOSurf's WebKit engine on a Kobo and waits for it to close. Run as
# root by the KOReader plugin, which has already let go of the screen and
# the buttons. Installed in the plugin's folder, kosurf.koplugin/webkit.
#
#   kosurf.sh [address]
#
# The engine is a read-only ext4 image (engine.img) holding WebKit, its
# libraries and kosurf-wpe. It is mounted for the session with private
# device nodes, a private /tmp and the saved profile (data/profile.img), and
# kosurf-wpe-guard runs the browser inside it as KOSurf's own user.
#
# Settings come from the environment (see host.rs):
#   KOSURF_DATA, KOSURF_ROTATION, KOSURF_TOUCH, KOSURF_EINK_*

DIR="${KOSURF_DIR:-$(cd "$(dirname "$0")" && pwd)}"
case "$DIR" in
  /*) ;;
  *) DIR=$(cd "$DIR" && pwd) || exit 125 ;;
esac
# The plugin keeps the data outside its folder, so updating never touches it.
DATA="${KOSURF_DATA:-$DIR/data}"
R=/tmp/kosurf-webkit
LOG="$DATA/kosurf.log"
# Exit statuses for the KOReader plugin: 125 when KOSurf refuses to start
# (the guard or this script), 3 when it gives up switching to or from the
# artifact view after browsing had started.
SWITCH_FAILED=3
ID=64723

mkdir -p "$DATA" || exit 125
rm -f "$DATA/handoff"
[ -f "$LOG" ] && mv -f "$LOG" "$DATA/kosurf.old.log"
for f in engine.img kosurf-wpe-guard kosurf-wpe-power; do
  [ -f "$DIR/$f" ] || { echo "KOSurf: $DIR/$f is missing" >"$LOG"; exit 127; }
done

case "${KOSURF_ROTATION:-0}" in 0|90|180|270) ;; *) KOSURF_ROTATION=0 ;; esac
export KOSURF_ROTATION
# Greyscale partials for motion, then a colour flash on Kaleido.
export KOSURF_EINK_FLASH_AREA="${KOSURF_EINK_FLASH_AREA:-75}"
export KOSURF_EINK_FAST="${KOSURF_EINK_FAST:-GL16}"
export KOSURF_EINK_QUALITY="${KOSURF_EINK_QUALITY:-GC16}"
export KOSURF_EINK_SETTLE_MS="${KOSURF_EINK_SETTLE_MS:-1600}"
export KOSURF_EINK_FULL_EVERY="${KOSURF_EINK_FULL_EVERY:-5}"

mounted() { grep -qs " $1 " /proc/mounts; }
browser_pids() { # everything running from the engine image
  for p in /proc/[0-9]*; do
    [ "$(readlink "$p/root" 2>/dev/null)" = "$R" ] && echo "${p#/proc/}"
  done
}
CPU1=/sys/devices/system/cpu/cpu1/online
CPU1_WAS=
WATCH=
RUNNER=
SUPERVISOR="$DIR/kosurf-supervisor"
# Select once, before launch. Never retry a failed session with a second guard.
if [ "${KOSURF_SUPERVISOR:-auto}" = shell ] || [ ! -x "$SUPERVISOR" ]; then
  SUPERVISOR=
fi
cleanup() {
  [ -n "$WATCH" ] && kill "$WATCH" 2>/dev/null
  if [ -n "$SUPERVISOR" ]; then
    if ! "$SUPERVISOR" cleanup "$R" >>"$LOG" 2>&1; then
      # Leave mounts intact if a worker might still be using the profile.
      if [ -n "$CPU1_WAS" ]; then echo "$CPU1_WAS" >"$CPU1" 2>/dev/null; fi
      return 125
    fi
  else
    pids=$(browser_pids); [ -n "$pids" ] && kill -9 $pids 2>/dev/null
  fi
  sync
  for m in $R/home/kosurf $R/etc/resolv.conf $R/mnt/onboard/.kobo/version \
           $R/dev/shm $R/dev $R/proc $R/sys $R/tmp $R; do
    mounted "$m" && { umount "$m" 2>/dev/null || umount -l "$m"; }
  done
  if [ -n "$CPU1_WAS" ]; then echo "$CPU1_WAS" >"$CPU1" 2>/dev/null; fi
}
interrupt() {
  trap '' INT TERM
  if [ -n "$RUNNER" ]; then
    kill -TERM "$RUNNER" 2>/dev/null
    wait "$RUNNER"
  fi
  exit "$1"
}
trap 'interrupt 130' INT
trap 'interrupt 143' TERM
cleanup || exit 125  # a session that ended badly may have left mounts behind
trap cleanup EXIT

{
  mkdir -p $R &&
  mount -o loop,ro,nosuid,nodev,noatime "$DIR/engine.img" $R &&
  mount -t tmpfs -o size=64m,mode=1777,nosuid,nodev kosurf-tmp $R/tmp &&
  mount -t tmpfs -o size=64k,mode=755,nosuid kosurf-dev $R/dev &&
  mkdir -p $R/dev/input $R/dev/shm &&
  mount -t tmpfs -o size=96m,mode=1777,nosuid,nodev kosurf-shm $R/dev/shm &&
  mount -t proc -o nosuid,nodev,noexec proc $R/proc &&
  mount -t sysfs -o ro,nosuid,nodev,noexec sysfs $R/sys &&
  mount -o bind,ro /etc/resolv.conf $R/etc/resolv.conf &&
  # FBInk reads the device model from here.
  mount -o bind,ro /mnt/onboard/.kobo/version $R/mnt/onboard/.kobo/version
} 2>>"$LOG" || { echo "KOSurf: could not set up the engine" >>"$LOG"; exit 125; }

# Private device nodes, owned by the browser's user: the null devices, the
# screen, the touch panel and the buttons. The system's own nodes are not
# changed.
mknod -m 666 $R/dev/null c 1 3
mknod -m 666 $R/dev/zero c 1 5
mknod -m 666 $R/dev/urandom c 1 9
mknod -m 666 $R/dev/random c 1 8
node() { # node <sysfs dev file> <path>
  mm=$(cat "$1") && mknod -m 600 "$2" c "${mm%%:*}" "${mm##*:}" && chown $ID:$ID "$2"
}
node /sys/class/graphics/fb0/dev $R/dev/fb0 || exit 125
PWR=
for e in /sys/class/input/event*; do
  case "$(cat "$e/device/name")" in
    *[Tt]ouch*|gpio-keys) node "$e/dev" "$R/dev/input/${e##*/}" ;;
    *pwrkey*) PWR=/dev/input/${e##*/} ;;  # the launcher's, not the browser's
  esac
done

# The saved profile (cookies, sign-ins, site data) lives in a Linux-format
# image, because the Kobo's storage is FAT and cannot keep files private to
# one user. Without it the profile lasts one session.
PROFILE_IMAGE="$DATA/profile.img"
unset KOSURF_TEMPORARY
if [ ! -e "$PROFILE_IMAGE" ] && [ -f "$DIR/profile-empty.img.gz" ]; then
  gunzip -c "$DIR/profile-empty.img.gz" >"$PROFILE_IMAGE.new" &&
    mv "$PROFILE_IMAGE.new" "$PROFILE_IMAGE" || rm -f "$PROFILE_IMAGE.new"
fi
if [ -f "$PROFILE_IMAGE" ] &&
   mount -t ext4 -o loop,nosuid,nodev,noexec,noatime "$PROFILE_IMAGE" $R/home/kosurf 2>>"$LOG"; then
  echo "profile: saved" >>"$LOG"
else
  mount -t tmpfs -o size=64m,mode=700,nosuid,nodev,noexec kosurf-home $R/home/kosurf || exit 125
  echo "profile: this session only" >>"$LOG"
  export KOSURF_TEMPORARY=1  # so it doesn't claim to save bookmarks
fi
chown $ID:$ID $R/home/kosurf && chmod 700 $R/home/kosurf || exit 125
rm -f $R/home/kosurf/handoff

# Web pages, and bot checks such as Cloudflare's above all, need both cores.
if [ -w "$CPU1" ]; then
  CPU1_WAS=$(cat "$CPU1" 2>/dev/null)
  echo 1 >"$CPU1" 2>/dev/null
fi
# The Kobo can leave its loopback interface down.
ifconfig lo 127.0.0.1 up 2>/dev/null || true

# The power button puts the Kobo to sleep with KOSurf open, and wakes it on
# the same page. Suspending needs root, so it is done here, beside the
# browser; Wi-Fi goes off and on with KOReader's own scripts.
if [ -n "$PWR" ]; then
  "$DIR/kosurf-wpe-power" "$R" "$PWR" "${KOREADER_DIR:-/mnt/onboard/.adds/koreader}" >>"$LOG" 2>&1 &
  WATCH=$!
fi

echo "kosurf.sh: start $(date -u +%Y-%m-%dT%H:%M:%SZ), free $(awk '/MemAvailable/{print $2}' /proc/meminfo) kB" >>"$LOG"
if [ -n "$SUPERVISOR" ]; then
  "$SUPERVISOR" run "$DIR/kosurf-wpe-guard" "$R" "$@" >>"$LOG" 2>&1 &
  RUNNER=$!
  wait "$RUNNER"
  status=$?
  RUNNER=
else
  switches=0
  while :; do
    started=$(date +%s)
    "$DIR/kosurf-wpe-guard" "$R" "$@" >>"$LOG" 2>&1
    status=$?
    [ "$status" -eq 42 ] || break

    # Allow ordinary browsing between switches, but stop rapid redirect loops.
    elapsed=$(($(date +%s) - started))
    [ "$elapsed" -ge 10 ] && switches=0
    switches=$((switches + 1))
    if [ "$switches" -gt 4 ]; then
      echo "kosurf.sh: too many rapid browser switches" >>"$LOG"
      status=$SWITCH_FAILED
      break
    fi

    # The old WebKit processes must leave before the next guard opens the profile.
    pids=$(browser_pids)
    if [ -n "$pids" ]; then
      kill $pids 2>/dev/null
      sleep 1
      pids=$(browser_pids)
      if [ -n "$pids" ]; then
        kill -9 $pids 2>/dev/null
        sleep 1
      fi
    fi
    if [ -n "$(browser_pids)" ]; then
      echo "kosurf.sh: old browser processes still running" >>"$LOG"
      status=$SWITCH_FAILED
      break
    fi

    echo "kosurf.sh: switching browser mode" >>"$LOG"
    set -- --resume
  done
fi
echo "kosurf.sh: exit $status" >>"$LOG"

# The note for the KOReader plugin, from a session that ended normally. The
# browser's user owns the folder it is in, so the guard copies it: opened
# once without following links, checked and read from that one descriptor.
if [ "$status" -eq 0 ]; then
  "$DIR/kosurf-wpe-guard" --copy-handoff "$R/home/kosurf/handoff" "$DATA/handoff" >>"$LOG" 2>&1
fi
trap - EXIT
trap '' INT TERM
cleanup || status=125
sync
exit "$status"
