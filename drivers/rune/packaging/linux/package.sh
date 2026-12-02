#!/usr/bin/env bash
# SPDX-License-Identifier: AGPL-3.0-or-later

# Builds the Rune desktop app's Linux installers from the release binary:
# a .deb wherever dpkg-deb exists, and an AppImage when appimagetool is
# given (APPIMAGETOOL=...) or on PATH. Output: packaging/dist/linux/.
#
# The binary and sherpa-onnx's shared libraries stay in one directory, which
# the driver's build.rs rpath ($ORIGIN) expects. The .deb therefore installs
# them under /usr/lib/onspot-rune and links /usr/bin/onspot-rune to the binary.

set -euo pipefail

readonly APP_ID="app.onspot.desktop"

here="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
packaging="$(dirname "$here")"
workspace="$(cd "$here/../.." && pwd)"

cd "$workspace"
target="${CARGO_TARGET_DIR:-$workspace/target}"
case "$target" in
	/*) ;;
	*) target="$workspace/$target" ;;
esac

driver="$workspace/driver"
version="$(sed -n 's/^version = "\(.*\)"/\1/p' "$driver/Cargo.toml" | head -1)"
[ -n "$version" ] || { echo "error: no version in driver/Cargo.toml" >&2; exit 1; }

out="$packaging/dist/linux"
rm -rf "$out"
mkdir -p "$out"

binary="$target/release/onspot-rune"
if [ ! -x "$binary" ]; then
	cargo build --release --locked -p onspot-rune-driver
fi
[ -x "$binary" ] || { echo "error: $binary was not built" >&2; exit 1; }

shopt -s nullglob
libraries=("$target"/release/libsherpa-onnx-*.so* "$target"/release/libonnxruntime.so*)
if [ "${#libraries[@]}" -eq 0 ]; then
	# A warm Cargo cache can skip the build script that copies these beside
	# the binary; the downloaded prebuilt folder still holds them.
	libraries=("$target"/sherpa-onnx-prebuilt/*/lib/libsherpa-onnx-*.so*
		"$target"/sherpa-onnx-prebuilt/*/lib/libonnxruntime.so*)
fi
shopt -u nullglob
if [ "${#libraries[@]}" -eq 0 ]; then
	echo "error: sherpa-onnx's shared libraries are not beside $binary" >&2
	exit 1
fi

case "$(uname -m)" in
	x86_64) deb_arch=amd64; appimage_arch=x86_64 ;;
	aarch64|arm64) deb_arch=arm64; appimage_arch=aarch64 ;;
	*) echo "error: unsupported architecture $(uname -m)" >&2; exit 2 ;;
esac

install_icons() {
	local root="$1" source="$workspace/../mobile/tauri/icons"
	local pair size file
	for pair in "32 32x32" "64 64x64" "128 128x128" "256 128x128@2x"; do
		size="${pair%% *}"
		file="$source/${pair#* }.png"
		[ -f "$file" ] || continue
		install -Dm644 "$file" "$root/usr/share/icons/hicolor/${size}x${size}/apps/$APP_ID.png"
	done
}

stage_deb() {
	local root="$out/deb"
	rm -rf "$root"
	install -Dm755 "$binary" "$root/usr/lib/onspot-rune/onspot-rune"
	local library
	for library in "${libraries[@]}"; do
		install -Dm644 "$library" "$root/usr/lib/onspot-rune/$(basename "$library")"
	done
	mkdir -p "$root/usr/bin"
	ln -s ../lib/onspot-rune/onspot-rune "$root/usr/bin/onspot-rune"
	install -Dm644 "$packaging/app.onspot.desktop.desktop" \
		"$root/usr/share/applications/$APP_ID.desktop"
	install_icons "$root"
	install -Dm644 "$workspace/../../LICENSE" "$root/usr/share/doc/onspot-rune/LICENSE"
	mkdir -p "$root/DEBIAN"
	cat >"$root/DEBIAN/control" <<-CONTROL
		Package: onspot-rune
		Version: $version
		Section: education
		Priority: optional
		Architecture: $deb_arch
		Depends: libc6 (>= 2.35), libgcc-s1, libstdc++6, libasound2, libxkbcommon0, libxkbcommon-x11-0, libx11-6, libxcb1
		Suggests: libvulkan1, mesa-vulkan-drivers
		Maintainer: onspot contributors <onspot@users.noreply.github.com>
		Homepage: https://github.com/khizardevelops/onspot
		Description: Practise speaking a language and hear your sentences corrected
		 onspot records a take, corrects what you said, and reads the correction back
		 in the language you are studying. This build uses the Rune desktop driver.
	CONTROL
	dpkg-deb --build --root-owner-group "$root" \
		"$out/onspot-rune_${version}_${deb_arch}.deb"
	rm -rf "$root"
}

stage_appimage() {
	local appdir="$out/AppDir"
	rm -rf "$appdir"
	install -Dm755 "$binary" "$appdir/usr/bin/onspot-rune"
	local library
	for library in "${libraries[@]}"; do
		install -Dm644 "$library" "$appdir/usr/bin/$(basename "$library")"
	done
	install -Dm644 "$packaging/app.onspot.desktop.desktop" \
		"$appdir/usr/share/applications/$APP_ID.desktop"
	cp "$packaging/app.onspot.desktop.desktop" "$appdir/$APP_ID.desktop"
	install -Dm644 "$workspace/../mobile/tauri/icons/128x128@2x.png" "$appdir/$APP_ID.png"
	install -Dm644 "$workspace/../mobile/tauri/icons/128x128@2x.png" \
		"$appdir/usr/share/icons/hicolor/256x256/apps/$APP_ID.png"
	install -Dm644 "$workspace/../../LICENSE" "$appdir/LICENSE"
	cat >"$appdir/AppRun" <<-'APPRUN'
		#!/bin/sh
		HERE="$(dirname "$(readlink -f "$0")")"
		exec "$HERE/usr/bin/onspot-rune" "$@"
	APPRUN
	chmod +x "$appdir/AppRun"
	APPIMAGE_EXTRACT_AND_RUN=1 ARCH="$appimage_arch" \
		"$APPIMAGETOOL" --no-appstream "$appdir" \
		"$out/onspot-rune_${version}_${appimage_arch}.AppImage"
	rm -rf "$appdir"
}

if command -v dpkg-deb >/dev/null; then
	stage_deb
else
	echo "dpkg-deb is missing; skipping the .deb" >&2
fi

if [ -z "${APPIMAGETOOL:-}" ] && command -v appimagetool >/dev/null; then
	APPIMAGETOOL="$(command -v appimagetool)"
fi
if [ -n "${APPIMAGETOOL:-}" ]; then
	stage_appimage
else
	echo "appimagetool is missing; skipping the AppImage" >&2
fi

ls -lh "$out"
