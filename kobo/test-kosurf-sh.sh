#!/bin/sh
# Copyright (C) 2026 Sugata Roy
# SPDX-License-Identifier: GPL-3.0-or-later
#
# Runs kosurf.sh against a stand-in KOSurf that records its arguments.
#   sh kobo/test-kosurf-sh.sh
set -u
here=$(cd "$(dirname "$0")" && pwd)
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
cp "$here/kosurf.sh" "$work/"
cat > "$work/kosurf" <<'FAKE'
#!/bin/sh
for a in "$@"; do printf '%s\n' "$a"; done > "$KOSURF_TEST_ARGS"
printf 'rot=%s eink=%s\n' "$KOSURF_ROTATION" "$KOSURF_EINK_LIB" >> "$KOSURF_TEST_ARGS"
[ -n "${KOSURF_TEST_NOTE:-}" ] && printf '%s' "$KOSURF_TEST_NOTE" > data/handoff
echo "a log line"
exit "${KOSURF_TEST_EXIT:-0}"
FAKE
# Exercise argument quoting as a normal user. The real supervisor and
# ownership changes are covered in Linux by tools/test-guard.sh.
cp "$work/kosurf" "$work/kosurf-guard"
mkdir "$work/test-bin"
printf '#!/bin/sh\nexit 0\n' > "$work/test-bin/chown"
chmod +x "$work/test-bin/chown" "$work/kosurf" "$work/kosurf-guard"
export PATH="$work/test-bin:$PATH"
export KOSURF_TEST_ARGS="$work/args" KOSURF_LIBRARY="$work/lib"
fail=0
expect() { if [ "$1" != "$2" ]; then echo "FAIL $3: got [$1] want [$2]"; fail=1; fi; }

# A hostile address arrives as one argument, untouched.
mkdir -p "$work/data"; echo stale > "$work/data/handoff"
url='https://x.y/$(touch pwned);`id`'"'"'q'
KOSURF_ROTATION=90 sh "$work/kosurf.sh" "$url"; expect "$?" 0 "exit"
expect "$(tail -n 2 "$work/args" | head -n 1)" "$url" "url argument"
expect "$(tail -n 3 "$work/args" | head -n 1)" "--" "separator"
expect "$(grep -c pwned "$work/args")" 1 "no expansion"
[ -e "$work/pwned" ] && { echo "FAIL command ran"; fail=1; }
expect "$(tail -n 1 "$work/args")" "rot=90 eink=$work/libkosurf-eink.so" "environment"
expect "$(grep '^--kosurf-rotation=' "$work/args" )" "--kosurf-rotation=90" "rotation flag"
[ -e "$work/data/handoff" ] && { echo "FAIL stale note kept"; fail=1; }
expect "$(tail -n 1 "$work/data/kosurf.log")" "a log line" "log"
expect "$(head -n 1 "$work/data/kosurf.log")" "profile: this session only" "profile note"

# No address: the library; a bad rotation falls back to 0; the old log is kept.
KOSURF_ROTATION=45 KOSURF_TEST_NOTE="reason=exit" KOSURF_TEST_EXIT=3 sh "$work/kosurf.sh"
expect "$?" 3 "exit code passed on"
expect "$(tail -n 2 "$work/args" | head -n 1)" "--" "no url argument"
expect "$(grep '^--kosurf-rotation=' "$work/args" )" "--kosurf-rotation=0" "rotation fallback"
expect "$(cat "$work/data/handoff")" "reason=exit" "note left for launcher"
[ -f "$work/data/kosurf.old.log" ] || { echo "FAIL old log"; fail=1; }

# No developer switch: no debugging, and a "relaunch" file is ignored.
expect "$(grep -c remote-debugging "$work/args")" 0 "no debugging by default"
touch "$work/relaunch"; : > "$work/runs"
printf '#!/bin/sh\necho run >> "%s/runs"\n' "$work" > "$work/kosurf-guard"
sh "$work/kosurf.sh"; expect "$(wc -l < "$work/runs" | tr -d ' ')" 1 "relaunch ignored"

# Developer switch: debugging on, its flags added, and "relaunch" made
# during a run starts KOSurf once more.
printf -- '--foo=1 --bar\n' > "$work/devtools"; rm -f "$work/relaunch"; : > "$work/runs"
cat > "$work/kosurf-guard" <<FAKE
#!/bin/sh
echo "\$*" >> "$work/runs"
[ "\$(wc -l < "$work/runs")" -lt 2 ] && touch "$work/relaunch"
exit 0
FAKE
sh "$work/kosurf.sh"; expect "$?" 0 "devtools exit"
expect "$(wc -l < "$work/runs" | tr -d ' ')" 2 "relaunched once"
expect "$(grep -c -- '--remote-debugging-port=9222 --foo=1 --bar ' "$work/runs")" 2 "devtools flags"
# A staged build replaces the program before it starts.
printf '#!/bin/sh\necho staged >> "%s/runs"\n' "$work" > "$work/kosurf.new"
chmod +x "$work/kosurf.new"; : > "$work/runs"
sh "$work/kosurf.sh"; [ -e "$work/kosurf.new" ] && { echo "FAIL staged build left"; fail=1; }
expect "$(head -n 1 "$work/kosurf")" "#!/bin/sh" "staged build installed"
expect "$(grep -c staged "$work/kosurf")" 1 "staged build is the new one"
: > "$work/runs"
[ -e "$work/relaunch" ] && { echo "FAIL relaunch left"; fail=1; }
# Debugging can be closed while the developer mode stays on.
printf -- '--foo=1 --no-remote-debugging\n' > "$work/devtools"; : > "$work/runs"
printf '#!/bin/sh\necho "$*" >> "%s/runs"\n' "$work" > "$work/kosurf-guard"
sh "$work/kosurf.sh"
expect "$(grep -c remote-debugging "$work/runs")" 0 "debugging closed"
expect "$(grep -c -- '--foo=1' "$work/runs")" 1 "other flags kept"
rm "$work/devtools"

# The second core wakes while KOSurf runs and goes back afterwards.
echo 0 > "$work/cpu1"
printf '#!/bin/sh\ncat "%s/cpu1" >> "%s/runs"\n' "$work" "$work" > "$work/kosurf-guard"
: > "$work/runs"; KOSURF_CPU1="$work/cpu1" sh "$work/kosurf.sh"
expect "$(cat "$work/runs")" 1 "core awake during the run"
expect "$(cat "$work/cpu1")" 0 "core back to sleep after"

# WebGL is on only when every file it needs is present.
printf '#!/bin/sh\necho "$*" >> "%s/runs"\n' "$work" > "$work/kosurf-guard"
: > "$work/runs"; sh "$work/kosurf.sh"
expect "$(grep -c -- '--disable-gpu --disable-software-rasterizer' "$work/runs")" 1 "no WebGL without its files"
expect "$(grep -c -- '--use-gl' "$work/runs")" 0 "no GL flags without its files"
touch "$work/libEGL.so" "$work/libGLESv2.so" "$work/libvulkan.so.1" \
      "$work/libvk_swiftshader.so" "$work/vk_swiftshader_icd.json"
: > "$work/runs"; sh "$work/kosurf.sh"
expect "$(grep -c -- '--use-gl=angle --use-angle=swiftshader' "$work/runs")" 1 "WebGL with its files"
expect "$(grep -c -- '--disable-gpu ' "$work/runs")" 0 "GPU process on for WebGL"
rm "$work/libvulkan.so.1"
: > "$work/runs"; sh "$work/kosurf.sh"
expect "$(grep -c -- '--use-gl' "$work/runs")" 0 "one missing file turns WebGL off"

# Missing program.
rm "$work/kosurf"; sh "$work/kosurf.sh" 2>/dev/null; expect "$?" 127 "missing"

[ "$fail" = 0 ] && echo "kosurf.sh: all checks passed"
exit "$fail"
