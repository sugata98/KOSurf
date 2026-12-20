#!/bin/sh
# SPDX-License-Identifier: GPL-3.0-or-later
# Run on the Kobo while a saved profile is open. No URLs or data are printed.
set -eu
profile=${1:?usage: check-profile-locks.sh profile-directory kosurf.log}
log=${2:?supply the current log}
test -d "$profile" && test -r "$log" || exit 2
errors=$(grep -c 'LockFile::' "$log" || :)
echo "Database lock errors: $errors"
test "$errors" -eq 0 || exit 1
found=0
for db in PersistentOriginTrials shared_proto_db/metadata; do
  if test -s "$profile/$db/CURRENT" && test -f "$profile/$db/LOCK"; then
    echo "$db has a LevelDB manifest pointer and lock file"
    found=$((found+1))
  fi
done
if test "$found" -eq 0; then
  echo "No initialized database found. Locking remains unverified."
  exit 2
fi
