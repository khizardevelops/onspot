#!/usr/bin/env bun
// SPDX-License-Identifier: AGPL-3.0-or-later

/**
 * R5 shell check: starts the dev server, opens /rune/ in headless Chrome and
 * waits for Rune's canvas. It also fails on page errors. The practice parity
 * check is a later R5 gate.
 *
 * Prerequisites: `bun run rune:web` (the wasm output is gitignored).
 */

import { existsSync, mkdtempSync, rmSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { spawn } from 'node:child_process';

import { chromium } from 'playwright-core';

const PORT = 4328;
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

if (!existsSync('static/rune/app.js')) {
	console.error('Missing static/rune/app.js — run `bun run rune:web` first.');
	process.exit(1);
}

const server = spawn(
	'bun',
	['run', 'dev', '--host', '127.0.0.1', '--port', String(PORT), '--strictPort'],
	{
		env: { ...process.env, ONSPOT_VITE_CACHE_DIR: 'node_modules/.vite-rune-check' },
		stdio: ['ignore', 'pipe', 'pipe']
	}
);
let serverLog = '';
server.stdout.on('data', (chunk) => (serverLog += chunk));
server.stderr.on('data', (chunk) => (serverLog += chunk));

const profile = mkdtempSync(join(tmpdir(), 'onspot-rune-web-check-'));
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
	await page.goto(`${BASE}/rune/`, { waitUntil: 'domcontentloaded' });

	try {
		await page.waitForSelector('canvas[data-rune-canvas]', { timeout: 120_000 });
		await page.waitForFunction(() => document.body.innerText.includes('Practice'), {
			timeout: 120_000
		});
		if (errors.length > 0) throw new Error(errors.join('\n'));
		console.log('Rune web shell rendered Practice.');
	} catch (error) {
		console.error(
			`Rune web shell did not render: ${error instanceof Error ? error.message : error}` +
				(errors.length ? `\npage errors:\n${errors.join('\n')}` : '') +
				`\nconsole:\n${consoleLogs.join('\n') || '(none)'}` +
				`\n\n--- dev server log ---\n${serverLog}`
		);
		process.exitCode = 1;
	}
} finally {
	if (browser) await browser.close();
	server.kill('SIGTERM');
	rmSync(profile, { recursive: true, force: true });
}
