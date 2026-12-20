#!/bin/sh
# SPDX-License-Identifier: GPL-3.0-or-later
# Run in a disposable ARM Linux test container with setuid/setgid capability.
set -eu
src=$(cd "$(dirname "$0")/.." && pwd)
test "$(id -u)" = 0
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
cc -O2 -Wall -Wextra -Werror "$src/kobo/guard.c" -o "$work/guard"
"$work/guard" --self-test 2>"$work/result"
grep -F 'uid=64723 gid=64723 groups=3003 nnp=1 filter=verified' "$work/result"
# Redirect the device allowlist into a scratch directory for this test.
mkdir "$work/session"
cd "$work/session"
chmod 711 "$work"
export KOSURF_DIR=$PWD KOSURF_LIBRARY=$PWD/library
chmod 755 .
mkdir -p dev/input ui data
touch dev/fb0 dev/input/event0 dev/input/event1 dev/input/event2 dev/input/event3
chmod 660 dev/fb0;chmod 640 dev/input/*
sed -e 's@"/dev/@"./dev/@g' -e 's/S_ISCHR/S_ISREG/g' "$src/kobo/guard.c" > test.c
gcc -O2 -Wall -Werror test.c -o kosurf-guard
cat >kosurf <<'FAKE'
#!/bin/sh
test "$(id -u)" = 64723 || exit 1
echo reason=exit > "$HOME/handoff"
echo auto > "$HOME/orientation"
ln -s /etc/passwd "$HOME/positions.json"
FAKE
chmod +x kosurf
sh "$src/kobo/kosurf.sh"
cat data/kosurf.log
grep -qx 'profile: this session only' data/kosurf.log
grep -q 'guard: internet socket ok' data/kosurf.log
test "$(cat data/handoff)" = reason=exit
test "$(cat data/orientation)" = auto
test ! -f data/positions.json
test -z "$(find dev ! -gid 0)"
test "$(stat -c %a dev/input/event0)" = 640
chmod 600 dev/input/event2
rc=0
sh "$src/kobo/kosurf.sh" || rc=$?
test $rc = 125
test -z "$(find dev ! -gid 0)"
test "$(stat -c %a dev/input/event0)" = 640
chmod 640 dev/input/event2

# Saved profile: needs loop mounts, so only in a privileged container.
if losetup -f >/dev/null 2>&1; then
  cat >kosurf <<'FAKE'
#!/bin/sh
for a; do case $a in --user-data-dir=*) dir=${a#*=};; esac; done
test "$(stat -c %u:%a "$dir")" = 64723:700 || exit 3
grep -q " $dir ext4 " /proc/mounts || exit 4
if [ -f "$dir/cookie" ]; then echo again >> "$dir/cookie"; else echo first > "$dir/cookie"; fi
echo reason=exit > "$HOME/handoff"
FAKE
  chmod +x kosurf
  sh "$src/tools/make-profile-image.sh" profile-empty.img 32M
  gzip -9 profile-empty.img
  sh "$src/kobo/kosurf.sh"
  grep -qx 'profile: saved' data/kosurf.log
  test -f data/profile.img
  sh "$src/kobo/kosurf.sh"
  test -z "$(grep ' /tmp/kosurf' /proc/mounts)"
  test -z "$(find /tmp -maxdepth 1 -type d -name 'kosurf.??????')"
  mkdir check && mount -o loop,ro data/profile.img check
  test "$(cat check/cookie)" = "$(printf 'first\nagain')"
  umount check
  echo "saved profile: PASS"
else
  echo "saved profile: SKIP (needs a privileged container)"
fi
echo PASS
