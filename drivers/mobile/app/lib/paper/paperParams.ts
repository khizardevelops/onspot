// SPDX-License-Identifier: AGPL-3.0-or-later

/**
 * The app's paper: Paper Shaders' paper texture with onspot's parameters.
 *
 * The Svelte layout renders these at run time (`PaperTexture.svelte`); the
 * Rune driver ships them rendered once (`drivers/rune/desk-assets.sh`), so
 * both drivers lay out the same sheet. Run that script after changing a value.
 */

import type { PaperTextureParams } from '@paper-design/shaders';

/** The two appearances a paper is rendered for. */
export type PaperTheme = 'light' | 'dark';

/** Paper Shaders' own "Default" preset (from `@paper-design/shaders-react`). */
export const PAPER_DEFAULTS: Required<Omit<PaperTextureParams, 'image' | 'speed' | 'frame'>> = {
	fit: 'contain',
	scale: 0.9,
	rotation: 0,
	originX: 0.5,
	originY: 0.5,
	offsetX: 0,
	offsetY: 0,
	worldWidth: 0,
	worldHeight: 0,
	colorBack: '#d3d2ab',
	colorPaper: '#ffffff',
	colorShadow: '#cccccc',
	blending: 1,
	distortion: 0.75,
	clip: false,
	angle: 300,
	seed: 4,
	roughness: 0.4,
	roughnessSize: 0.5,
	roughnessRows: 0,
	fiber: 0.4,
	fiberSize: 0.5,
	folds: 0.5,
	foldSizeX: 1,
	foldSizeY: 1,
	foldOffsetX: 0,
	foldOffsetY: 0,
	wrinkles: 1,
	wrinkleSize: 0.65,
	crumples: 0,
	crumpleCount: 6,
	drops: 0.4
};

const COVER: PaperTextureParams = { fit: 'cover', scale: 1 };

/*
 * The page: gently crumpled paper, with soft crumple and wrinkle facets,
 * almost no grain or fibre, and no speckles. Its colours sit on the theme's
 * --background; dark mode lightens the facets instead.
 */
const PAGE_PAPER: PaperTextureParams = {
	...COVER,
	roughness: 0.1,
	roughnessSize: 0.6,
	fiber: 0.1,
	fiberSize: 0.3,
	// No folds: straight creases would run across the whole window.
	folds: 0,
	wrinkles: 0.4,
	wrinkleSize: 0.6,
	crumples: 0.6,
	crumpleCount: 7,
	drops: 0,
	seed: 12
};

export const PAGE_PAPER_BY_THEME: Record<PaperTheme, PaperTextureParams> = {
	light: { ...PAGE_PAPER, colorBack: '#efeae0', colorPaper: '#f2ede3', colorShadow: '#c2b7a2' },
	/*
	 * Dark paper stays genuinely dark. The old shadow colour (#3d3830)
	 * lifted the rendered page to about #2c2823, within a step of the cards;
	 * the paper now lands near #1b1815, so every surface above it has room
	 * to read as a separate plane.
	 */
	dark: { ...PAGE_PAPER, colorBack: '#12110f', colorPaper: '#141210', colorShadow: '#26231f' }
};

/*
 * Card stock for keys, wells and the attempt cards (--paper-key): fine fibre
 * and tooth, no crumples, so they read as a different paper from the page.
 * It is blended over the surface's own colour (multiply in light, screen in
 * dark), so light mode is near-white and dark mode near-black.
 */
const KEY_PAPER: PaperTextureParams = {
	...COVER,
	roughness: 0.22,
	roughnessSize: 0.35,
	fiber: 0.35,
	fiberSize: 0.22,
	folds: 0,
	wrinkles: 0.12,
	wrinkleSize: 0.3,
	crumples: 0,
	drops: 0,
	seed: 41
};

export const KEY_PAPER_BY_THEME: Record<PaperTheme, PaperTextureParams> = {
	light: { ...KEY_PAPER, colorBack: '#ffffff', colorPaper: '#ffffff', colorShadow: '#e2d9c8' },
	dark: { ...KEY_PAPER, colorBack: '#000000', colorPaper: '#000000', colorShadow: '#211d18' }
};
