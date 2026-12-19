#!/usr/bin/env bash
# SPDX-License-Identifier: GPL-3.0-or-later
# Run the Kobo-specific suites on a Linux build host with qemu-user-static,
# libc6-armhf-cross and libexpat1:armhf. Pass the Chromium output directory.
set -euo pipefail
cd "${1:?usage: test-arm.sh /path/to/chromium/src/out/kosurf}"
root=${ARM_SYSROOT:-/usr/arm-linux-gnueabihf}
libs="$root/lib:${ARM_LIBDIR:-/usr/lib/arm-linux-gnueabihf}"
run_suite() (
  local binary=$1 filter=$2 summary
  summary=$(mktemp)
  trap 'rm -f "$summary"' EXIT
  timeout 180 qemu-arm-static -L "$root" -E "LD_LIBRARY_PATH=$libs" \
    "./$binary" --single-process-tests --gtest_filter="$filter" \
    --gtest_output="json:$summary"
  python3 - "$summary" <<'PY'
import json, sys
with open(sys.argv[1]) as f:
    results = json.load(f)
if results["tests"] <= results.get("disabled", 0) + results.get("skipped", 0):
    sys.exit("No active kosurf tests ran")
PY
)
run_suite ozone_unittests 'Kosurf*.*'
run_suite kosurf_shell_unittests 'Kosurf*.*'
