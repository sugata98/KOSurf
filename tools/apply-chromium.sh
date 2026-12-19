#!/usr/bin/env bash
# Copyright (C) 2026 Sugata Roy
# SPDX-License-Identifier: GPL-3.0-or-later
#
# Installs kosurf's Chromium components into a Chromium checkout.
#
#   tools/apply-chromium.sh /path/to/chromium/src
#
# The Ozone platform and the reader shell are added as new directories; the
# platform is registered through the ozone_extra_path GN arg and pulls in the
# shell, so no Chromium file is modified by this step.
# Re-running replaces the previous copy.
set -euo pipefail

src=${1:?usage: apply-chromium.sh <chromium/src>}
here=$(cd "$(dirname "$0")/.." && pwd)

[ -f "$src/ui/ozone/BUILD.gn" ] || { echo "not a Chromium checkout: $src" >&2; exit 1; }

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

cat <<'EOF'
kosurf: add these to args.gn:
  ozone_extra_path = "//ui/ozone/platform/kosurf/ozone_extra.gni"
  ozone_auto_platforms = false
  ozone_platform = "kosurf"
then build:  autoninja -C out/<dir> kosurf
EOF
