#!/bin/bash
# Static package inspection. Installation stays BLOCKED without a disposable VM.
# Implements: SSS030, SSS031, SSS032
set -euo pipefail
root=$(git rev-parse --show-toplevel)
cd "$root"
mapfile -t pkgs < <(find dist -maxdepth 1 -name 'rust-task-manager*.deb' -print)
if [ "${#pkgs[@]}" -ne 1 ]; then
  echo "expected exactly one deb, found ${#pkgs[@]}" >&2
  exit 1
fi
pkg=${pkgs[0]}
dpkg-deb --info "$pkg"
dpkg-deb --contents "$pkg"
if command -v lintian >/dev/null 2>&1; then
  lintian "$pkg" || true
fi
if command -v desktop-file-validate >/dev/null 2>&1; then
  desktop-file-validate assets/rust-task-manager.desktop
fi
echo "VM install, upgrade, remove and purge: BLOCKED on this host"
