#!/usr/bin/env bash
# SPDX-License-Identifier: AGPL-3.0-or-later
#
# Builds the Rune driver's copy of the Svelte app's look (driver/assets/):
#
#   fonts/     the faces app.css imports from @fontsource, the same files
#              converted from WOFF2 to TTF (Rune reads TTF and OTF only), with
#              their licences
#   paper/     the paper the Svelte layout renders with Paper Shaders at run
#              time, rendered once here from the same parameters
#              (paper-textures.mjs)
#
#   bash drivers/rune/desk-assets.sh
#
# Run it again after changing a font import in app.css or the paper parameters
# in drivers/mobile/app/lib/paper/paperParams.ts. Needs `bun install` (the
# fontsource packages, Paper Shaders, Playwright), Google Chrome, Python 3 with
# fontTools and brotli, and ImageMagick 7 (`magick`).

set -euo pipefail

here="$(cd "$(dirname "$0")" && pwd)"
repo="$(cd "$here/../.." && pwd)"
assets="$here/driver/assets"
fontsource="$repo/node_modules/@fontsource"

# The faces app.css imports: package, subset and weights. Only these are
# bundled, so Rune draws the same glyphs as the Svelte app and falls back
# where it falls back.
fonts=(
	"inter latin 400 500 600"
	"source-serif-4 latin 400 500 600"
	"jetbrains-mono latin 400 500"
	"caveat latin 400 700"
	"courier-prime latin 400 700"
	"noto-naskh-arabic arabic 400 700"
)

mkdir -p "$assets/fonts/licences"
rm -f "$assets/fonts/"*.ttf
for entry in "${fonts[@]}"; do
	read -r package subset weights <<<"$entry"
	for weight in $weights; do
		source="$fontsource/$package/files/$package-$subset-$weight-normal.woff2"
		python3 - "$source" "$assets/fonts/$package-$weight.ttf" <<-'PY'
			import sys
			from fontTools.ttLib import TTFont
			font = TTFont(sys.argv[1])
			font.flavor = None
			font.save(sys.argv[2])
		PY
	done
	cp "$fontsource/$package/LICENSE" "$assets/fonts/licences/$package.txt"
done

mkdir -p "$assets/paper"
node "$here/paper-textures.mjs" "$repo" "$assets/paper"

ls -l "$assets/fonts" "$assets/paper"
