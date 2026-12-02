#!/usr/bin/env bash
# SPDX-License-Identifier: AGPL-3.0-or-later

# Builds the Rune wasm shell and copies it into the Svelte app's static files,
# so /rune/ can load it in the dev server or a static build. The build output is
# gitignored (like static/core-bridge).

set -euo pipefail

root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
"$root/drivers/rune/web-build.sh" "$@"
rm -rf "$root/static/rune"
cp -R "$root/drivers/rune/target/web" "$root/static/rune"
echo "Rune shell copied to static/rune/"
