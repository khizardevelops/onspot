#!/usr/bin/env bash
# SPDX-License-Identifier: AGPL-3.0-or-later

# Builds the Rune desktop app's macOS bundles: an .app (ad-hoc signed) and a
# .dmg containing it. Output: packaging/dist/macos/.
#
# The binary and sherpa-onnx's dylibs stay together in Contents/MacOS, which the
# driver's build.rs rpath (@loader_path) expects. RUNE_SIGN_IDENTITY may name a
# Developer ID to sign with instead of ad-hoc.

set -euo pipefail

readonly APP_ID="app.onspot.desktop"
readonly APP_NAME="onspot"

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

out="$packaging/dist/macos"
rm -rf "$out"
mkdir -p "$out"

binary="$target/release/onspot-rune"
if [ ! -x "$binary" ]; then
	cargo build --release --locked -p onspot-rune-driver
fi
[ -x "$binary" ] || { echo "error: $binary was not built" >&2; exit 1; }

shopt -s nullglob
libraries=("$target"/release/libsherpa-onnx-*.dylib "$target"/release/libonnxruntime*.dylib)
if [ "${#libraries[@]}" -eq 0 ]; then
	# A warm Cargo cache can skip the build script that copies these beside
	# the binary; the downloaded prebuilt folder still holds them.
	libraries=("$target"/sherpa-onnx-prebuilt/*/lib/libsherpa-onnx-*.dylib
		"$target"/sherpa-onnx-prebuilt/*/lib/libonnxruntime*.dylib)
fi
shopt -u nullglob
if [ "${#libraries[@]}" -eq 0 ]; then
	echo "error: sherpa-onnx's dylibs are not beside $binary" >&2
	exit 1
fi

case "$(uname -m)" in
	arm64) arch=arm64 ;;
	x86_64) arch=x86_64 ;;
	*) echo "error: unsupported architecture $(uname -m)" >&2; exit 2 ;;
esac

app="$out/onspot.app"
mkdir -p "$app/Contents/MacOS" "$app/Contents/Resources"
install -m755 "$binary" "$app/Contents/MacOS/onspot-rune"
for library in "${libraries[@]}"; do
	install -m644 "$library" "$app/Contents/MacOS/$(basename "$library")"
done
install -m644 "$workspace/../mobile/tauri/icons/icon.icns" "$app/Contents/Resources/onspot.icns"
install -m644 "$workspace/../../LICENSE" "$app/Contents/Resources/LICENSE"

cat >"$app/Contents/Info.plist" <<PLIST
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
	<key>CFBundleDevelopmentRegion</key>
	<string>en</string>
	<key>CFBundleDisplayName</key>
	<string>$APP_NAME</string>
	<key>CFBundleExecutable</key>
	<string>onspot-rune</string>
	<key>CFBundleIconFile</key>
	<string>$APP_NAME</string>
	<key>CFBundleIdentifier</key>
	<string>$APP_ID</string>
	<key>CFBundleInfoDictionaryVersion</key>
	<string>6.0</string>
	<key>CFBundleName</key>
	<string>onspot</string>
	<key>CFBundlePackageType</key>
	<string>APPL</string>
	<key>CFBundleShortVersionString</key>
	<string>$version</string>
	<key>CFBundleVersion</key>
	<string>$version</string>
	<key>LSMinimumSystemVersion</key>
	<string>12.0</string>
	<key>NSHighResolutionCapable</key>
	<true/>
	<key>NSMicrophoneUsageDescription</key>
	<string>onspot records your take so it can show what to correct.</string>
</dict>
</plist>
PLIST

identity="${RUNE_SIGN_IDENTITY:--}"
codesign --force --deep --sign "$identity" "$app"

stage="$out/dmg"
rm -rf "$stage"
mkdir -p "$stage"
cp -R "$app" "$stage/onspot.app"
ln -s /Applications "$stage/Applications"

hdiutil create -volname "onspot" -srcfolder "$stage" -ov -format UDZO \
	"$out/onspot-rune_${version}_${arch}.dmg"
rm -rf "$stage"

ls -lh "$out"
