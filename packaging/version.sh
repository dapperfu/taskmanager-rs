#!/bin/bash
# Git provenance for the Debian filename and Version field.
# Implements: SSS030, SSS031
set -euo pipefail
root=$(git rev-parse --show-toplevel)
cd "$root"
name=rust-task-manager
commit=$(git rev-parse HEAD)
short=$(git rev-parse --short=12 HEAD)
date=$(git show -s --format=%cd --date=format-local:%Y%m%d HEAD)
export TZ=UTC
date=$(TZ=UTC git show -s --format=%cd --date=format:%Y%m%d HEAD)
dirty=0
if ! git diff --quiet || ! git diff --cached --quiet || [ -n "$(git ls-files --others --exclude-standard)" ]; then
  dirty=1
fi
tag=""
if [ "$dirty" -eq 0 ]; then
  tags=$(git tag --points-at HEAD)
  count=$(printf '%s\n' "$tags" | sed '/^$/d' | wc -l)
  if [ "$count" -gt 1 ]; then
    echo "multiple tags point at HEAD" >&2
    exit 1
  fi
  if [ "$count" -eq 1 ]; then
    tag=$(printf '%s\n' "$tags" | sed '/^$/d')
  fi
fi
file="$name"
if [ -n "$tag" ]; then
  file="${file}-${tag}"
fi
file="${file}~git${date}.${short}"
debver="0.1.0~git${date}.${short}"
if [ -n "$tag" ]; then
  debver=${tag#v}
fi
if [ "$dirty" -eq 1 ]; then
  file="${file}.dirty"
  debver="${debver}.dirty"
fi
file="${file}.deb"
printf 'FILE=%s\nVERSION=%s\nCOMMIT=%s\nDIRTY=%s\nTAG=%s\n' "$file" "$debver" "$commit" "$dirty" "$tag"
