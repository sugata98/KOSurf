#!/bin/sh
# Copyright (C) 2026 Sugata Roy
# SPDX-License-Identifier: GPL-3.0-or-later
#
# Makes the empty image that holds KOSurf's saved profile on the Kobo:
#   sh tools/make-profile-image.sh data/profile.img [size, default 256M]
# ext4 with only features the Kobo's 4.9 kernel mounts, owned by the
# browser's user (64723). kosurf.sh mounts it for each session.
set -eu
out=$1
size=${2:-256M}
test ! -e "$out" || { echo "$out exists; not overwriting a profile" >&2; exit 1; }
mke2fs -q -t ext4 -m 0 -L kosurf-profile \
  -O ^metadata_csum,^metadata_csum_seed,^orphan_file,^64bit \
  -E root_owner=64723:64723 "$out" "$size"
