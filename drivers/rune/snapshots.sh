#!/usr/bin/env bash
# SPDX-License-Identifier: AGPL-3.0-or-later
#
# Renders every scene of the Rune driver headlessly (I6): a PNG and an element
# tree per scene, light theme at 1x, plus the Settings screen in dark. Headless
# runs boot over an in-memory database, so the output never depends on the
# learner's data.
#
#   bash drivers/rune/snapshots.sh          # rewrite driver/snapshots/
#   bash drivers/rune/snapshots.sh --check  # fail when a tree differs
#
# Pixels differ slightly between hosts (system fonts, GPU), so --check compares
# the element trees: what is on screen, where, and with which words.

set -euo pipefail

here="$(cd "$(dirname "$0")" && pwd)"
out="$here/driver/snapshots"
check=false
[[ "${1:-}" == "--check" ]] && check=true

cd "$here"
cargo build --quiet -p onspot-rune-driver
app="$here/target/debug/onspot-rune"
scenes=$("$app" --list-scenes | tr -s ' ' '\n' | grep -v '^$' | grep -v '^default$')

render() {
	local scene="$1" theme="$2" name="$3" dir="$4"
	"$app" --scene "$scene" --theme "$theme" --scale 1 --settle --snap "$dir/$name.png" >/dev/null 2>&1
	"$app" --scene "$scene" --theme "$theme" --scale 1 --settle --tree "$dir/$name.json" >/dev/null 2>&1
}

if $check; then
	fresh="$(mktemp -d)"
	trap 'rm -rf "$fresh"' EXIT
	for scene in $scenes; do render "$scene" light "$scene" "$fresh"; done
	render settings dark settings-dark "$fresh"
	status=0
	for tree in "$fresh"/*.json; do
		if ! cmp -s "$tree" "$out/$(basename "$tree")"; then
			echo "snapshot changed: $(basename "$tree" .json)" >&2
			status=1
		fi
	done
	exit $status
fi

rm -f "$out"/*.png "$out"/*.json
for scene in $scenes; do render "$scene" light "$scene" "$out"; done
render settings dark settings-dark "$out"
ls -1 "$out"
