#!/usr/bin/env bash
# SPDX-License-Identifier: GPL-3.0-or-later
# Run the Kobo-specific suites on a Linux build host with qemu-user-static
# and libc6-armhf-cross installed. Pass the Chromium output directory.
set -euo pipefail
cd "${1:?usage: test-arm.sh /path/to/chromium/src/out/kosurf}"
run_suite() (
  local binary=$1 filter=$2 summary
  summary=$(mktemp)
  trap 'rm -f "$summary"' EXIT
  timeout 180 qemu-arm-static -L "${ARM_SYSROOT:-/usr/arm-linux-gnueabihf}" \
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
