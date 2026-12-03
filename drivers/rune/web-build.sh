#!/usr/bin/env bash
# SPDX-License-Identifier: AGPL-3.0-or-later

# Builds the Rune driver as a browser wasm package, using Rune's own
# `web-build.sh`. This host has no rustup or wasm std, so a cargo shim adds
# `-Z build-std` only when the target has no installed std. Set RUNE_WEB_BUILD
# to a Rune checkout's scripts/web-build.sh if it is not under $CARGO_HOME.
#
# Usage: drivers/rune/web-build.sh [--dev] [--watch] [--out DIR]

set -euo pipefail

here="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
workspace="$here"
out="${RUNE_WEB_OUT:-$workspace/target/web}"

rune_web="${RUNE_WEB_BUILD:-}"
if [ -z "$rune_web" ]; then
	rune_web="$(find "${CARGO_HOME:-$HOME/.cargo}/git/checkouts" \
		-path '*/rune-*/scripts/web-build.sh' -type f 2>/dev/null | head -1)"
fi
if [ -z "$rune_web" ] || [ ! -f "$rune_web" ]; then
	echo "error: Rune's scripts/web-build.sh was not found; set RUNE_WEB_BUILD" >&2
	exit 2
fi

real_cargo="$(command -v cargo)"
shim="$(mktemp)"
trap 'rm -f "$shim"' EXIT
cat >"$shim" <<SHIM
#!/usr/bin/env bash
set -euo pipefail
command="\${1:-}"
if [ "\$command" = build ] || [ "\$command" = check ]; then
	shift
	extra=()
	if [ ! -d "\$(rustc --print target-libdir --target wasm32-unknown-unknown)" ]; then
		extra=(-Z build-std=std,panic_abort)
	fi
	RUSTC_BOOTSTRAP=1 exec "$real_cargo" "\$command" "\$@" "\${extra[@]}"
fi
exec "$real_cargo" "\$@"
SHIM
chmod +x "$shim"

cd "$workspace"
CARGO="$shim" bash "$rune_web" onspot-rune-driver --out "$out" "$@"
