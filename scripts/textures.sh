#!/usr/bin/env bash

# SPDX-License-Identifier: AGPL-3.0-or-later
# Renders the paper and hardware textures in drivers/mobile/app/lib/textures/ from their SVG sources to WebP.
#
#   scripts/textures.sh
#
# The sources are SVG noise (feTurbulence). Used directly as CSS backgrounds, a browser
# renders that filter again whenever the surface moves or scrolls (measured on a Galaxy
# S24 FE: a slow drag of the Feedback sheet ran at 33 fps, with the sheet's tiles redrawn
# on every frame; 120 fps once the noise was a bitmap). As images they are drawn once and
# only composited after that, in every engine onspot runs in.
#
# Each texture is rendered at twice its CSS size: grain this fine looks the same on denser
# screens, and fine noise is what makes these files large.
#
# The Feedback panel's and the timeline's overall grain were dropped rather than rendered:
# at 6–7% opacity they changed the paper by under one grey level (light and dark), yet
# they were what made those surfaces redraw.
#
# Needs resvg and ImageMagick 7 (`magick`).
set -euo pipefail

HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
TEXTURES="$(cd "$HERE/../drivers/mobile/app/lib/textures" && pwd)"
WEBP_QUALITY=80

# name: width and height in px of the rendered image (twice the size the CSS draws it at).
declare -A RENDER_SIZE=(
	[tape-crepe]='320 80'
	[tape-grain]='240 240'
	[bookmark-grain]='240 240'
	[bookmark-fibres]='180 180'
)

scratch="$(mktemp -d)"
trap 'rm -rf "$scratch"' EXIT

for name in "${!RENDER_SIZE[@]}"; do
	read -r width height <<<"${RENDER_SIZE[$name]}"
	resvg -w "$width" -h "$height" "$TEXTURES/$name.svg" "$scratch/$name.png"
	magick "$scratch/$name.png" -quality "$WEBP_QUALITY" -define webp:alpha-quality=100 "$TEXTURES/$name.webp"
	echo "$name.webp  ${width}x${height}  $(du -h "$TEXTURES/$name.webp" | cut -f1)"
done

# ── Hardware materials (drivers/mobile/app/lib/components/ui/) ─────────────────────────────
# Grey noise that the controls blend over their own colours (soft-light/overlay), so
# each one is shifted to a mean of exactly 50% grey: a blend then adds texture
# without lightening or darkening the surface it lies on.
#   hw-grain    fine grain: bakelite caps, powder-coated wells
#   hw-mottle   slow mottling of moulded bakelite
#   hw-brushed  brushed metal, streaked along x
#   hw-spun     spun metal for knob tops: hw-rings (streaks with no variation along
#               them) wrapped into concentric rings, so the rings close without a seam
HW_WEBP_QUALITY=72

# name: render size in px, then how strongly its grain stands out (the standard
# deviation of its grey, 0–0.5): a part's texture should read as its material,
# not as dirt on it, so fine grain stays faint and metal brushing shows.
declare -A HW_RENDER=(
	[hw-grain]='256 256 0.05'
	[hw-mottle]='512 512 0.045'
	[hw-brushed]='512 128 0.08'
)
HW_SPUN_STRENGTH=0.12

# Centres an image's grey on 50% and scales its spread to the given standard deviation.
# The sums are on the sRGB values a browser blends with (ImageMagick's Gray colour
# space is linear, and converting back to sRGB for WebP shifted the mean to 44%).
shape_grey() {
	local mean deviation
	mean="$(magick "$1" -format '%[fx:mean.r]' info:)"
	deviation="$(magick "$1" -format '%[fx:standard_deviation.r]' info:)"
	magick "$1" -alpha off -channel RGB -fx "0.5 + (r - $mean) * $2 / $deviation" +channel "$1"
}

for name in "${!HW_RENDER[@]}"; do
	read -r width height strength <<<"${HW_RENDER[$name]}"
	resvg -w "$width" -h "$height" "$TEXTURES/$name.svg" "$scratch/$name.png"
	shape_grey "$scratch/$name.png" "$strength"
	# resvg's stitchTiles does not close noise this slow (long streaks, broad mottle); the
	# tile beside its own mirror image always meets itself at the seam.
	if [[ "$name" == hw-brushed || "$name" == hw-mottle ]]; then
		magick "$scratch/$name.png" \( +clone -flop \) +append "$scratch/$name.png"
		width=$((width * 2))
	fi
	if [[ "$name" == hw-mottle ]]; then
		magick "$scratch/$name.png" \( +clone -flip \) -append "$scratch/$name.png"
		height=$((height * 2))
	fi
	magick "$scratch/$name.png" -quality "$HW_WEBP_QUALITY" "$TEXTURES/$name.webp"
	echo "$name.webp  ${width}x${height}  $(du -h "$TEXTURES/$name.webp" | cut -f1)"
done

resvg -w 1024 -h 512 "$TEXTURES/hw-rings.svg" "$scratch/hw-rings.png"
magick "$scratch/hw-rings.png" -flip -virtual-pixel edge +distort Polar 512 +repage -resize 512x512! "$scratch/hw-spun.png"
shape_grey "$scratch/hw-spun.png" "$HW_SPUN_STRENGTH"
magick "$scratch/hw-spun.png" -quality "$HW_WEBP_QUALITY" "$TEXTURES/hw-spun.webp"
echo "hw-spun.webp  512x512  $(du -h "$TEXTURES/hw-spun.webp" | cut -f1)"
