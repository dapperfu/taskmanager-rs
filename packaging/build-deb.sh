#!/bin/bash
# Stage a binary Debian package. Does not install it.
# Implements: SSS030, SSS031
set -euo pipefail
root=$(git rev-parse --show-toplevel)
cd "$root"
eval "$(bash packaging/version.sh)"
cargo build --locked --release
target_dir=$(cargo metadata --format-version 1 --no-deps | python3 -c 'import json,sys; print(json.load(sys.stdin)["target_directory"])')
stage=$(mktemp -d)
trap 'rm -rf "$stage"' EXIT
mkdir -p "$stage/DEBIAN" \
  "$stage/usr/bin" \
  "$stage/usr/share/applications" \
  "$stage/usr/share/icons/hicolor/scalable/apps" \
  "$stage/usr/share/doc/rust-task-manager"
install -m 0755 "$target_dir/release/rust-task-manager" "$stage/usr/bin/rust-task-manager"
install -m 0644 assets/rust-task-manager.desktop "$stage/usr/share/applications/rust-task-manager.desktop"
install -m 0644 assets/rust-task-manager.svg "$stage/usr/share/icons/hicolor/scalable/apps/rust-task-manager.svg"
install -m 0644 packaging/copyright "$stage/usr/share/doc/rust-task-manager/copyright"
install -m 0644 README.md "$stage/usr/share/doc/rust-task-manager/README.md"
gzip -c -n README.md > "$stage/usr/share/doc/rust-task-manager/changelog.gz"
arch=$(dpkg --print-architecture)
depends="libc6"
if command -v dpkg-shlibdeps >/dev/null 2>&1; then
  depends=$(dpkg-shlibdeps -O "$stage/usr/bin/rust-task-manager" | sed 's/^shlibs:Depends=//')
fi
cat > "$stage/DEBIAN/control" <<EOF
Package: rust-task-manager
Version: ${VERSION}
Architecture: ${arch}
Maintainer: dapperfu <dapperfu@localhost>
Section: utils
Priority: optional
Depends: ${depends}
Description: Monitor processes and system resources
 Native egui process and resource monitor.
 It does not require a Rust toolchain at run time.
EOF
mkdir -p dist
out="dist/${FILE}"
rm -f "$out"
dpkg-deb --root-owner-group --build "$stage" "$out"
sha256sum "$out" > "${out}.sha256"
printf 'commit %s\nversion %s\ndirty %s\n' "$COMMIT" "$VERSION" "$DIRTY" > "dist/build-meta.txt"
echo "built $out"
