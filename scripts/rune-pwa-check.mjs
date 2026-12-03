#!/usr/bin/env bun
// SPDX-License-Identifier: AGPL-3.0-or-later

/**
 * R5 PWA check for the Rune web shell, on a production build.
 *
 * Serves `build/` with `vite preview`, opens /rune/ in headless Chrome on a
 * fresh profile and checks, in order:
 *   1. the first visit registers the service worker (no visit to / needed);
 *   2. Chrome finds the app installable (manifest + worker, no errors);
 *   3. after one controlled visit, the shell opens offline: the page, the
 *      Rune script, fonts and wasm come from the worker's cache and the core
 *      opens its database, until the Practice screen shows.
 *
 * Prerequisites: `bun run rune:web:release` (or `rune:web`) and then
 * `bun run build`, so `build/rune/` holds the shell.
 *
 * `RUNE_PWA_BASE=https://…` checks a deployed copy instead (e.g. the
 * `onspot-staging` Worker); no local build or server is needed then.
 */

import { existsSync, mkdtempSync, rmSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { spawn } from 'node:child_process';

import { chromium } from 'playwright-core';

const PORT = 4329;
/** A deployed copy to check, or none for the local production build. */
const DEPLOYED = process.env.RUNE_PWA_BASE?.replace(/\/+$/, '') ?? '';
const BASE = DEPLOYED || `http://127.0.0.1:${PORT}`;

function chromePath() {
	const candidates = [
		process.env.CHROME_PATH,
		'/usr/bin/google-chrome',
		'/usr/bin/google-chrome-stable',
		'/opt/google/chrome/chrome',
		'/usr/bin/chromium',
		'/snap/bin/chromium'
	].filter(Boolean);
	const found = candidates.find((candidate) => existsSync(candidate));
	if (!found) throw new Error('Chrome not found; set CHROME_PATH.');
	return found;
}

function waitForServer(timeoutMs = 60_000) {
	const started = Date.now();
	return new Promise((resolve, reject) => {
		const tick = async () => {
			try {
				const response = await fetch(BASE);
				if (response.ok) return resolve();
			} catch {
				// not listening yet
			}
			if (Date.now() - started > timeoutMs) return reject(new Error('preview server did not start'));
			setTimeout(tick, 300);
		};
		void tick();
	});
}

/**
 * Waits for Rune's canvas and a Practice screen with its prompt loaded from
 * the core ("New prompt" sits on the prompt sheet; the sidebar's "Practice"
 * shows even when the core failed).
 */
async function waitForPractice(page) {
	await page.waitForSelector('canvas[data-rune-canvas]', { timeout: 120_000 });
	await page.waitForFunction(() => document.body.innerText.includes('New prompt'), {
		timeout: 120_000
	});
}

/**
 * Waits until the page's service worker has activated. A deployed copy can take
 * a while: the worker precaches the app shell over the network first.
 */
async function waitForActiveWorker(page, timeoutMs = 120_000) {
	const deadline = Date.now() + timeoutMs;
	while (Date.now() < deadline) {
		const state = await page.evaluate(async () => {
			const registration = await navigator.serviceWorker.getRegistration();
			return registration?.active?.state ?? null;
		});
		if (state === 'activated') return;
		await page.waitForTimeout(500);
	}
	throw new Error('the service worker never activated');
}

if (!DEPLOYED && (!existsSync('build/rune/app.js') || !existsSync('build/service-worker.js'))) {
	console.error('Missing build/rune/ or the service worker — run `bun run rune:web:release` and `bun run build`.');
	process.exit(1);
}

const server = DEPLOYED
	? null
	: spawn('bun', ['run', 'preview', '--host', '127.0.0.1', '--port', String(PORT), '--strictPort'], {
			env: { ...process.env, ONSPOT_VITE_CACHE_DIR: 'node_modules/.vite-checks' },
			stdio: ['ignore', 'pipe', 'pipe']
		});
let serverLog = DEPLOYED ? `(checking the deployed copy at ${DEPLOYED})` : '';
server?.stdout.on('data', (chunk) => (serverLog += chunk));
server?.stderr.on('data', (chunk) => (serverLog += chunk));

const profile = mkdtempSync(join(tmpdir(), 'onspot-rune-pwa-check-'));
let browser;
try {
	await waitForServer();
	browser = await chromium.launchPersistentContext(profile, {
		executablePath: chromePath(),
		headless: true,
		args: ['--mute-audio', '--enable-unsafe-swiftshader', '--ignore-gpu-blocklist']
	});
	const page = await browser.newPage();
	const errors = [];
	const consoleLogs = [];
	page.on('pageerror', (error) => errors.push(error.message));
	page.on('console', (message) => consoleLogs.push(`[${message.type()}] ${message.text()}`));

	try {
		// 1. A first visit to /rune/ registers the worker.
		await page.goto(`${BASE}/rune/`, { waitUntil: 'domcontentloaded' });
		await waitForPractice(page);
		await waitForActiveWorker(page);
		console.log('The first visit to /rune/ registered the service worker.');

		// 2. Installable: Chrome reports no installability errors.
		const cdp = await browser.newCDPSession(page);
		const { installabilityErrors } = await cdp.send('Page.getInstallabilityErrors');
		if (installabilityErrors.length > 0) {
			throw new Error(`not installable: ${JSON.stringify(installabilityErrors)}`);
		}
		console.log('Chrome finds the app installable.');

		// 3. A controlled visit fills the runtime cache; then /rune/ opens offline.
		await page.reload({ waitUntil: 'domcontentloaded' });
		await waitForPractice(page);
		const controlled = await page.evaluate(() => Boolean(navigator.serviceWorker.controller));
		if (!controlled) throw new Error('the reloaded page is not controlled by the service worker');
		await page.waitForTimeout(2_000);

		await browser.setOffline(true);
		await page.reload({ waitUntil: 'domcontentloaded' });
		await waitForPractice(page);
		console.log('Offline, /rune/ opened from the cache and showed Practice.');

		const shellFailures = consoleLogs.filter((line) => line.includes('[onspot-rune web]'));
		if (errors.length > 0) throw new Error(errors.join('\n'));
		if (shellFailures.length > 0) throw new Error(shellFailures.join('\n'));
	} catch (error) {
		const screen = await page.innerText('body').catch(() => '(unreadable)');
		console.error(
			`Rune PWA check failed: ${error instanceof Error ? error.message : error}` +
				(errors.length ? `\npage errors:\n${errors.join('\n')}` : '') +
				`\nscreen:\n${screen.slice(0, 2_000)}` +
				`\nconsole:\n${consoleLogs.join('\n') || '(none)'}` +
				`\n\n--- preview server log ---\n${serverLog}`
		);
		process.exitCode = 1;
	}
} finally {
	if (browser) await browser.close();
	server?.kill('SIGTERM');
	rmSync(profile, { recursive: true, force: true });
}
