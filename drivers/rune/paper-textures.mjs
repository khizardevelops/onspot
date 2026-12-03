// SPDX-License-Identifier: AGPL-3.0-or-later
//
// Renders the Svelte app's paper for the Rune driver (desk-assets.sh runs it):
// the same Paper Shaders texture, with the same parameters
// (drivers/mobile/app/lib/paper/paperParams.ts), drawn once in a browser.
//
//   node drivers/rune/paper-textures.mjs <repo> <out-dir>
//
// Writes, for each appearance:
//   page-<theme>.webp  the crumpled page behind everything (drawn to cover the
//                      window, as the Svelte layout's `.paper-page` is)
//   key-<theme>.webp   the card stock's grain as an alpha mask: how strongly
//                      the grain darkens (light) or lightens (dark) a surface.
//                      Rune has no multiply or screen blend, so the driver
//                      lays this mask over a surface tinted in the blended
//                      colour, which gives the same pixels (see paper.rs).

import { spawnSync } from 'node:child_process';
import { mkdtempSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';

const [repo, out] = process.argv.slice(2);
if (!repo || !out) {
	console.error('usage: node paper-textures.mjs <repo> <out-dir>');
	process.exit(2);
}

/*
 * The size each sheet is rendered at. The page's crumples scale with the
 * sheet, so it is rendered large enough for a 16:10 screen 2560 points wide
 * and drawn to cover the window, as `background-size: cover` does. The key
 * grain is a fixed number of pixels across, so it is rendered at the size
 * the Svelte app renders it on a 1536 x 864 screen (rounded up to 256), and
 * covers each card as it does there.
 */
const SHEETS = {
	page: { width: 2560, height: 1600 },
	key: { width: 1536, height: 1024 }
};

/* The page ships lossy, as the Svelte app caches it. */
const PAGE_WEBP_QUALITY = 92;

/*
 * The mask's alpha is stored in fewer levels: off by at most 9 of 255, which
 * moves a blended colour by under one level (the grain spans 38 of them),
 * at a third of the file.
 */
const MASK_ALPHA_QUALITY = 50;

const scratch = mkdtempSync(join(tmpdir(), 'onspot-paper-'));
try {
	const entry = join(scratch, 'entry.ts');
	writeFileSync(
		entry,
		[
			`import { renderPaper } from ${JSON.stringify(join(repo, 'drivers/mobile/app/lib/paper/paperRender.ts'))};`,
			`import { KEY_PAPER_BY_THEME, PAGE_PAPER_BY_THEME } from ${JSON.stringify(join(repo, 'drivers/mobile/app/lib/paper/paperParams.ts'))};`,
			'globalThis.onspotPaper = { renderPaper, PAGE_PAPER_BY_THEME, KEY_PAPER_BY_THEME };'
		].join('\n')
	);
	const bundle = join(scratch, 'paper.js');
	const built = spawnSync('bun', ['build', entry, '--target', 'browser', '--outfile', bundle], {
		cwd: repo,
		stdio: 'inherit'
	});
	if (built.status !== 0) throw new Error('bun build failed');

	const { chromium } = await import(join(repo, 'node_modules/playwright-core/index.mjs'));
	const browser = await chromium.launch({
		executablePath: '/usr/bin/google-chrome-stable',
		headless: true,
		args: ['--mute-audio', '--enable-unsafe-swiftshader', '--ignore-gpu-blocklist']
	});
	try {
		const page = await browser.newPage({ viewport: SHEETS.page, deviceScaleFactor: 1 });
		await page.setContent('<!doctype html><body style="margin:0"></body>');
		await page.addScriptTag({ path: bundle });

		for (const theme of ['light', 'dark']) {
			for (const sheet of ['page', 'key']) {
				const base64 = await page.evaluate(
					async ({ theme, sheet, size }) => {
						const paper = globalThis.onspotPaper;
						const params = (sheet === 'page' ? paper.PAGE_PAPER_BY_THEME : paper.KEY_PAPER_BY_THEME)[theme];
						const blob = await paper.renderPaper(params, size.width, size.height, { type: 'image/png' });
						const bytes = new Uint8Array(await blob.arrayBuffer());
						let binary = '';
						for (let i = 0; i < bytes.length; i += 0x8000) {
							binary += String.fromCharCode(...bytes.subarray(i, i + 0x8000));
						}
						return btoa(binary);
					},
					{ theme, sheet, size: SHEETS[sheet] }
				);
				writeFileSync(join(scratch, `${sheet}-${theme}.png`), Buffer.from(base64, 'base64'));
			}
		}
	} finally {
		await browser.close();
	}

	for (const theme of ['light', 'dark']) {
		magick(join(scratch, `page-${theme}.png`), '-quality', String(PAGE_WEBP_QUALITY), join(out, `page-${theme}.webp`));
		keyMask(theme);
	}
} finally {
	rmSync(scratch, { recursive: true, force: true });
}

/**
 * The key grain as an alpha mask. The grain runs from the paper colour to
 * the shadow colour (white to `#e2d9c8` in light, black to `#211d18` in dark);
 * its alpha is how far each pixel has gone, measured on the green channel,
 * where the two colours lie furthest apart in light and in dark.
 */
function keyMask(theme) {
	const source = join(scratch, `key-${theme}.png`);
	// Light: alpha = (255 - G) / (255 - 0xd9); dark: alpha = G / 0x1d.
	const alpha =
		theme === 'light'
			? ['-fx', `clamp((1 - g) / (1 - ${0xd9} / 255))`]
			: ['-fx', `clamp(g / (${0x1d} / 255))`];
	magick(
		source,
		'-channel',
		'G',
		'-separate',
		'+channel',
		...alpha,
		'-alpha',
		'off',
		'(',
		'+clone',
		'-fill',
		'white',
		'-colorize',
		'100',
		')',
		'+swap',
		'-compose',
		'CopyOpacity',
		'-composite',
		'-define',
		`webp:alpha-quality=${MASK_ALPHA_QUALITY}`,
		'-define',
		'webp:alpha-filter=best',
		'-quality',
		'90',
		join(out, `key-${theme}.webp`)
	);
}

function magick(...args) {
	const run = spawnSync('magick', args, { stdio: 'inherit' });
	if (run.status !== 0) throw new Error(`magick ${args.join(' ')} failed`);
}
