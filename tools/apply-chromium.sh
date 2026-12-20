#!/usr/bin/env bash
# Copyright (C) 2026 Sugata Roy
# SPDX-License-Identifier: GPL-3.0-or-later
#
# Installs KOSurf's Chromium components into a Chromium checkout.
#
#   tools/apply-chromium.sh /path/to/chromium/src
#
# The Ozone platform and the reader shell are added as new directories; the
# platform is registered through the ozone_extra_path GN arg and pulls in the
# shell. The ARM file lock patch updates base/files/file_posix.cc.
# Re-running replaces the previous copy.
set -euo pipefail

src=${1:?usage: apply-chromium.sh <chromium/src>}
here=$(cd "$(dirname "$0")/.." && pwd)

[ -f "$src/ui/ozone/BUILD.gn" ] || { echo "not a Chromium checkout: $src" >&2; exit 1; }

patch="$here/chromium/patches/arm-file-lock.patch"
if git -C "$src" apply --check --reverse "$patch" 2>/dev/null; then
  echo "kosurf: ARM file lock patch already applied"
else
  git -C "$src" apply --check "$patch"
  git -C "$src" apply "$patch"
fi

dest="$src/ui/ozone/platform/kosurf"
rm -rf "$dest"
mkdir -p "$dest"
cp "$here"/chromium/ozone/kosurf/* "$dest"/
echo "kosurf: installed Ozone platform in ui/ozone/platform/kosurf"

shell="$src/kosurf/shell"
rm -rf "$shell"
mkdir -p "$shell"
cp -R "$here"/chromium/shell/. "$shell"/
echo "kosurf: installed the reader shell in kosurf/shell"

echo "For a new output directory, use $here/tools/kobo.gn as args.gn."
echo "Build with autoninja -C out/kosurf kosurf/shell:kosurf"
