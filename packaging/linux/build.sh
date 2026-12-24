#!/usr/bin/env bash
# Builds the .deb and the .tar.gz from a release binary.
# Usage: bash packaging/linux/build.sh path/to/fio [output-folder]
set -euo pipefail

binary=$(realpath "$1")
root=$(cd "$(dirname "$0")/../.." && pwd)
here="$root/packaging/linux"
mkdir -p "${2:-$root/dist}"
out=$(cd "${2:-$root/dist}" && pwd)
version=$(sed -n 's/^version = "\(.*\)"$/\1/p' "$root/ui/Cargo.toml" | head -n 1)
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT

python3 "$root/tools/third_party_licenses.py" \
  --target x86_64-unknown-linux-gnu --output "$work/THIRD_PARTY_LICENSES.txt"

# Named fio-tutor throughout: Debian's `fio` is an unrelated disk benchmark.
# `install -m` sets the modes, which a Windows checkout does not keep.
deb="$work/deb"
install -Dm755 "$binary" "$deb/usr/bin/fio-tutor"
install -Dm644 "$here/fio-tutor.desktop" "$deb/usr/share/applications/fio-tutor.desktop"
install -Dm644 "$here/fio-tutor.svg" "$deb/usr/share/icons/hicolor/scalable/apps/fio-tutor.svg"
install -Dm644 "$root/LICENSE" "$deb/usr/share/doc/fio-tutor/copyright"
install -Dm644 "$work/THIRD_PARTY_LICENSES.txt" "$deb/usr/share/doc/fio-tutor/THIRD_PARTY_LICENSES.txt"
# Most libraries are loaded at run time, so the list is kept by hand.
mkdir -p "$deb/DEBIAN"
cat > "$deb/DEBIAN/control" <<EOF
Package: fio-tutor
Version: $version
Architecture: amd64
Maintainer: Arthur Galvao <Arthur-galvao@users.noreply.github.com>
Installed-Size: $(du -sk "$deb/usr" | cut -f1)
Depends: libc6 (>= 2.35), libgcc-s1, libvulkan1, mesa-vulkan-drivers, libwayland-client0, libx11-6, libxcb1, libxkbcommon0, libxkbcommon-x11-0, libfontconfig1, libfreetype6, ca-certificates, curl | wget, xdg-utils
Section: education
Priority: optional
Homepage: https://github.com/Arthur-galvao/fio-tutor
Description: Fio, a calm learning companion
 Auxiliar de estudo calmo, para qualquer assunto, um passo por vez.
EOF
chmod 755 "$deb" "$deb/DEBIAN"
dpkg-deb --root-owner-group --build "$deb" "$out/fio-tutor_${version}_amd64.deb"

tar="$work/fio-tutor"
install -Dm755 "$binary" "$tar/fio-tutor"
install -Dm644 "$here/fio-tutor.svg" "$tar/fio-tutor.svg"
install -Dm644 "$here/LEIA-ME.txt" "$tar/LEIA-ME.txt"
install -Dm644 "$root/LICENSE" "$tar/LICENSE"
install -Dm644 "$work/THIRD_PARTY_LICENSES.txt" "$tar/THIRD_PARTY_LICENSES.txt"
tar -C "$work" --owner=0 --group=0 -czf "$out/fio-tutor-linux-x86_64.tar.gz" fio-tutor
