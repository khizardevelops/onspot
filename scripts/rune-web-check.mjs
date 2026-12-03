#!/usr/bin/env bun
// SPDX-License-Identifier: AGPL-3.0-or-later

/**
 * R5 shell check: starts the dev server, opens /rune/ in headless Chrome and
 * waits for Rune's canvas and the Practice screen. It fails on page errors, on
 * a shell command that failed (logged as `[onspot-rune web]`), and when the
 * page's Svelte helpers boot a second core instead of using the shell's (the
 * Svelte core loads from `/core-bridge/`). It then switches to DeepSeek with a
 * dummy key, reloads, and checks the usage monitor reads the account through
 * the page: the balance API is answered here, so nothing leaves the machine.
 * The practice parity check is a later R5 gate.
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

/** DeepSeek's balance endpoint, answered by the check. */
const DEEPSEEK_BALANCE = 'https://api.deepseek.com/user/balance';
const DEEPSEEK_REPLY = {
	is_available: true,
	balance_infos: [
		{ currency: 'USD', total_balance: '4.20', granted_balance: '0.00', topped_up_balance: '4.20' }
	]
};

/** Waits for Rune's canvas and its Practice screen. */
async function waitForPractice(page) {
	await page.waitForSelector('canvas[data-rune-canvas]', { timeout: 120_000 });
	await page.waitForFunction(() => document.body.innerText.includes('Practice'), {
		timeout: 120_000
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
	const secondCore = [];
	page.on('pageerror', (error) => errors.push(error.message));
	page.on('console', (message) => consoleLogs.push(`[${message.type()}] ${message.text()}`));
	page.on('request', (request) => {
		if (request.url().includes('/core-bridge/')) secondCore.push(request.url());
	});
	/** Fails on page errors, failed shell commands, and a second core. */
	const assertClean = () => {
		const shellFailures = consoleLogs.filter((line) => line.includes('[onspot-rune web]'));
		if (errors.length > 0) throw new Error(errors.join('\n'));
		if (shellFailures.length > 0) throw new Error(shellFailures.join('\n'));
		if (secondCore.length > 0) throw new Error(`a second core booted: ${secondCore.join(', ')}`);
	};
	await page.goto(`${BASE}/rune/`, { waitUntil: 'domcontentloaded' });

	try {
		await waitForPractice(page);

		// The Svelte helpers the page reuses must reach the shell's core: a stored
		// recording lookup goes through `audio.get`, and key hashes never carry keys.
		await page.evaluate(() => globalThis.onspotPlayRecording('rune-web-check-missing-take'));
		const keyIds = await page.evaluate(() => globalThis.onspotKeyIds());
		if (keyIds.groq !== 'no-key') throw new Error(`a fresh profile has a Groq key id: ${keyIds.groq}`);
		await page.waitForTimeout(1_000);

		assertClean();
		console.log('Rune web shell rendered Practice on one core.');

		// The usage monitor: a DeepSeek balance read through the page reaches the core.
		let balanceReads = 0;
		await browser.route(DEEPSEEK_BALANCE, (route) => {
			balanceReads += 1;
			return route.fulfill({ json: DEEPSEEK_REPLY });
		});
		await page.evaluate(async () => {
			// The dev server serves the page's import of the shell under `?import`;
			// the same URL reaches the same, already started module.
			const shell = await import('/rune/app.js?import');
			await shell.rune_dispatch('settings.patch', {
				patch: { correctionMode: '"cloud"', llmProvider: '"deepseek"' }
			});
			globalThis.onspotSaveKey('deepseek', 'sk-rune-web-check');
		});
		await page.reload({ waitUntil: 'domcontentloaded' });
		await waitForPractice(page);
		await page.keyboard.press('Control+2');
		await page.waitForFunction(() => document.body.innerText.includes('4.20'), { timeout: 60_000 });
		if (balanceReads === 0) throw new Error('the DeepSeek balance was never read');
		assertClean();
		console.log(`Rune web usage monitor read the DeepSeek balance (${balanceReads} reads).`);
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
