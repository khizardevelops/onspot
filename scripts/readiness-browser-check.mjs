#!/usr/bin/env bun
// SPDX-License-Identifier: AGPL-3.0-or-later

/**
 * L3 offline-readiness browser check.
 *
 * Starts the dev server, opens the app in real Chrome and waits for the
 * dev-only `/dev/readiness-check/` readout: the wasm bridge boots and the Rust
 * core returns the offline verdicts for French (offline complete) and Persian
 * (blocked on local STT), shown as the badge text.
 *
 * Prerequisites: `bun run bridge:wasm` (the package is gitignored). Set
 * `CHROME_PATH` when Chrome is not in a standard location.
 */

import { existsSync, mkdtempSync, rmSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { spawn } from 'node:child_process';

import { chromium } from 'playwright-core';

const PORT = 4325;
const BASE = `http://127.0.0.1:${PORT}`;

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
			if (Date.now() - started > timeoutMs) return reject(new Error('dev server did not start'));
			setTimeout(tick, 300);
		};
		void tick();
	});
}

if (!existsSync('static/core-bridge/onspot_bridge.js')) {
	console.error('Missing static/core-bridge/onspot_bridge.js — run `bun run bridge:wasm` first.');
	process.exit(1);
}

const server = spawn(
	'bun',
	['run', 'dev', '--host', '127.0.0.1', '--port', String(PORT), '--strictPort'],
	{
		env: { ...process.env, ONSPOT_VITE_CACHE_DIR: 'node_modules/.vite-checks' },
		stdio: ['ignore', 'pipe', 'pipe']
	}
);
let serverLog = '';
server.stdout.on('data', (chunk) => (serverLog += chunk));
server.stderr.on('data', (chunk) => (serverLog += chunk));

const profile = mkdtempSync(join(tmpdir(), 'onspot-readiness-check-'));
let browser;
try {
	await waitForServer();
	browser = await chromium.launch({
		executablePath: chromePath(),
		headless: true,
		args: ['--mute-audio']
	});
	const page = await browser.newPage();
	const errors = [];
	const consoleLogs = [];
	page.on('pageerror', (error) => errors.push(error.message));
	page.on('console', (message) => consoleLogs.push(`[${message.type()}] ${message.text()}`));
	await page.addInitScript(() => localStorage.setItem('onspot.onboarding.v1', 'skipped'));
	await page.goto(`${BASE}/dev/readiness-check/`, { waitUntil: 'domcontentloaded' });
	let result;
	let outcome = 'unknown';
	try {
		await page.waitForSelector(
			'[data-readiness-check="pass"], [data-readiness-check="fail"]',
			{ timeout: 90_000 }
		);
		result = await page.$eval('[data-readiness-check]', (element) => ({
			status: element.getAttribute('data-readiness-check'),
			detail: element.getAttribute('data-readiness-detail')
		}));
		outcome = result.status === 'pass' && errors.length === 0 ? 'pass' : 'fail';
	} catch (error) {
		outcome = 'fail';
		let domDump = '';
		try {
			domDump = await page.evaluate(() => {
				const node = document.querySelector('[data-readiness-check]');
				return node
					? `status=${node.getAttribute('data-readiness-check')} detail=${node.getAttribute('data-readiness-detail')}`
					: 'no [data-readiness-check] node found; body=' + document.body.innerText.slice(0, 200);
			});
		} catch {
			domDump = 'could not read page';
		}
		console.error(
			`offline readiness check timed out or failed: ${error instanceof Error ? error.message : error}` +
				(errors.length ? `\npage errors:\n${errors.join('\n')}` : '') +
				`\nconsole:\n${consoleLogs.join('\n') || '(none)'}` +
				`\ndom: ${domDump}` +
				`\n\n--- dev server log ---\n${serverLog}`
		);
	}

	if (outcome === 'fail') {
		const pageErrors = errors.length ? `\npage errors:\n${errors.join('\n')}` : '';
		if (!result || result.status === 'pass') {
			// A page error or a timeout already logged its failure above.
		} else {
			console.error(
				`offline readiness check ${result.status}: ${result.detail}${pageErrors}\n\n--- dev server log ---\n${serverLog}`
			);
		}
		process.exitCode = 1;
	} else {
		console.log(`offline readiness check passed: ${result?.detail}`);
	}
} finally {
	if (browser) await browser.close();
	server.kill('SIGTERM');
	rmSync(profile, { recursive: true, force: true });
}