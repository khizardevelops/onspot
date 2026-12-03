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
 * On that Settings screen, an interface scale the Svelte app stored shows as
 * Rune's own, and the page itself is not CSS-zoomed on top.
 *
 * Last, a full take through Rune's own controls: cloud speech-to-text with a
 * dummy Groq key, a tone from Chrome's fake microphone, Space to record and
 * Space to stop. Groq's transcription and chat endpoints are answered here and
 * every other outside request is refused, so the take only completes when the
 * page's capture and speech-to-text follow the settings chosen in Rune.
 *
 * Headless Chrome draws on the CPU by default. `RUNE_CHECK_WEBGPU=1` runs the
 * same check on this machine's GPU through Vulkan and fails if Rune falls back
 * to the CPU (the plan's "practice loop over WebGPU" gate; CI has no GPU).
 *
 * Prerequisites: `bun run rune:web` (the wasm output is gitignored).
 */

import { existsSync, mkdtempSync, rmSync, writeFileSync } from 'node:fs';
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

/** Run on the GPU (WebGPU over Vulkan) instead of Rune's CPU fallback. */
const WEBGPU = process.env.RUNE_CHECK_WEBGPU === '1';
const WEBGPU_ARGS = ['--enable-unsafe-webgpu', '--enable-features=Vulkan', '--use-angle=vulkan'];

/** What Rune logs when it has no WebGPU adapter and draws on the CPU. */
const CPU_FALLBACK = 'draws on the CPU';

/** DeepSeek's balance endpoint, answered by the check. */
const DEEPSEEK_BALANCE = 'https://api.deepseek.com/user/balance';
const DEEPSEEK_REPLY = {
	is_available: true,
	balance_infos: [
		{ currency: 'USD', total_balance: '4.20', granted_balance: '0.00', topped_up_balance: '4.20' }
	]
};

/**
 * What Groq "hears" in the take, and the feedback its model "gives". The
 * mistake changes a word: the core drops a correction that only adds
 * punctuation (the take then reads as Correct, as in the Svelte card).
 */
const HEARD = 'Bonjour je va au marché ce matin';
const CORRECTED = 'Bonjour, je vais au marché ce matin.';
const CORRECTION_LABEL = 'Conjugaison';
const EXPLANATION = 'Très bien. Avec « je », aller devient « vais ».';
const EVALUATION = {
	correctedText: CORRECTED,
	spokenLanguage: 'French',
	explanation: EXPLANATION,
	followUp: { question: 'Et ensuite ?', translation: 'And then?' },
	corrections: [
		{
			category: 'grammar',
			severity: 'error',
			label: CORRECTION_LABEL,
			original: 'je va',
			replacement: 'je vais',
			explanation: 'Aller with je is vais.',
			formalAlternatives: []
		}
	],
	vocabulary: [],
	connectors: []
};

/** A 16 kHz mono 220 Hz tone, so the take is not rejected as silent. */
function toneWav(path, seconds) {
	const rate = 16_000;
	const samples = rate * seconds;
	const buffer = Buffer.alloc(44 + samples * 2);
	buffer.write('RIFF', 0);
	buffer.writeUInt32LE(36 + samples * 2, 4);
	buffer.write('WAVEfmt ', 8);
	buffer.writeUInt32LE(16, 16);
	buffer.writeUInt16LE(1, 20);
	buffer.writeUInt16LE(1, 22);
	buffer.writeUInt32LE(rate, 24);
	buffer.writeUInt32LE(rate * 2, 28);
	buffer.writeUInt16LE(2, 32);
	buffer.writeUInt16LE(16, 34);
	buffer.write('data', 36);
	buffer.writeUInt32LE(samples * 2, 40);
	for (let i = 0; i < samples; i += 1) {
		buffer.writeInt16LE(Math.round(12_000 * Math.sin((2 * Math.PI * 220 * i) / rate)), 44 + i * 2);
	}
	writeFileSync(path, buffer);
}

/** The dummy Groq key the take saves through Rune's key bindings. */
const GROQ_KEY = 'gsk_rune_web_check';

/** Answers Groq's speech-to-text and chat endpoints; counts each, and refuses a call without the key. */
function answerGroq(calls) {
	return (route) => {
		const url = route.request().url();
		if (route.request().headers().authorization !== `Bearer ${GROQ_KEY}`) {
			calls.unauthorised += 1;
			return route.fulfill({ status: 401, json: { error: { message: 'missing or wrong key' } } });
		}
		if (url.includes('/audio/transcriptions')) {
			calls.transcriptions += 1;
			return route.fulfill({ json: { text: HEARD } });
		}
		if (url.includes('/chat/completions')) {
			calls.chats += 1;
			return route.fulfill({
				json: {
					id: 'stub',
					model: 'stub',
					choices: [{ message: { content: JSON.stringify(EVALUATION) }, finish_reason: 'stop' }],
					usage: { prompt_tokens: 10, completion_tokens: 10, total_tokens: 20 }
				}
			});
		}
		return route.fulfill({ status: 404, body: 'not found' });
	};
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
const tone = join(profile, 'tone.wav');
toneWav(tone, 4);
let browser;
try {
	await waitForServer();
	browser = await chromium.launchPersistentContext(profile, {
		executablePath: chromePath(),
		headless: true,
		permissions: ['microphone'],
		args: [
			'--mute-audio',
			'--enable-unsafe-swiftshader',
			'--ignore-gpu-blocklist',
			'--use-fake-ui-for-media-stream',
			'--use-fake-device-for-media-stream',
			`--use-file-for-fake-audio-capture=${tone}`,
			...(WEBGPU ? WEBGPU_ARGS : [])
		]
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
		if (WEBGPU && consoleLogs.some((line) => line.includes(CPU_FALLBACK))) {
			throw new Error('Rune fell back to the CPU although RUNE_CHECK_WEBGPU=1 asked for the GPU');
		}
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
		console.log(`Rune web shell rendered Practice on one core (${WEBGPU ? 'WebGPU' : 'CPU fallback allowed'}).`);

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
			// The interface scale the Svelte app stored: Rune applies it itself.
			localStorage.setItem('onspot.ui-zoom.v1', '1.2');
		});
		await page.reload({ waitUntil: 'domcontentloaded' });
		await waitForPractice(page);
		await page.keyboard.press('Control+2');
		await page.waitForFunction(() => document.body.innerText.includes('4.20'), { timeout: 60_000 });
		if (balanceReads === 0) throw new Error('the DeepSeek balance was never read');
		assertClean();
		console.log(`Rune web usage monitor read the DeepSeek balance (${balanceReads} reads).`);

		// The stored scale reaches Rune's Settings, and the page does not also
		// CSS-zoom the canvas (the root layout's zoom).
		await page.waitForFunction(() => document.body.innerText.includes('120%'), { timeout: 30_000 });
		const rootZoom = await page.evaluate(() => getComputedStyle(document.documentElement).zoom);
		if (rootZoom !== '1') throw new Error(`the Rune page is CSS-zoomed (${rootZoom}) on top of Rune's own scale`);
		await page.evaluate(() => localStorage.removeItem('onspot.ui-zoom.v1'));
		console.log('Rune web follows the stored interface scale (120%) without zooming the page.');

		// A full take through Rune's controls. Outside requests are refused unless
		// answered below (later routes take precedence).
		const groq = { transcriptions: 0, chats: 0, unauthorised: 0 };
		await browser.route(/^https?:\/\/(?!127\.0\.0\.1)/, (route) => route.abort());
		await browser.route('https://api.groq.com/**', answerGroq(groq));
		await page.evaluate(async (key) => {
			const shell = await import('/rune/app.js?import');
			await shell.rune_dispatch('settings.patch', {
				patch: {
					correctionMode: '"cloud"',
					llmProvider: '"groq"',
					sttMode: '"cloud"',
					ttsMode: '"cloud"'
				}
			});
			globalThis.onspotSaveKey('groq', key);
		}, GROQ_KEY);
		await page.reload({ waitUntil: 'domcontentloaded' });
		await waitForPractice(page);
		// The session bar's main key, named as in the Svelte bar.
		await page.waitForFunction(() => document.body.innerText.includes('Start speaking'), {
			timeout: 60_000
		});
		await page.waitForTimeout(1_000);
		await page.keyboard.press('Space');
		await page.waitForFunction(() => document.body.innerText.includes('Finish take'), {
			timeout: 30_000
		});
		await page.waitForTimeout(2_500);
		await page.keyboard.press('Space');
		// The take's card and its note in the Feedback notebook.
		await page.waitForFunction(
			([explanation, label]) => {
				const screen = document.body.innerText;
				return screen.includes(explanation) && screen.includes(label);
			},
			[EXPLANATION, CORRECTION_LABEL],
			{ timeout: 120_000 }
		);
		if (groq.unauthorised > 0) throw new Error(`${groq.unauthorised} Groq call(s) came without the key`);
		if (groq.transcriptions !== 1) throw new Error(`expected one cloud transcription, saw ${groq.transcriptions}`);
		assertClean();
		console.log(`Rune web take judged: heard "${HEARD}", ${groq.chats} chat call(s).`);
	} catch (error) {
		// What Rune shows (its accessibility mirror), and a picture when asked for.
		const screen = await page.innerText('body').catch(() => '(unreadable)');
		if (process.env.RUNE_CHECK_SCREENSHOT) {
			await page.screenshot({ path: process.env.RUNE_CHECK_SCREENSHOT }).catch(() => undefined);
		}
		console.error(
			`Rune web check failed: ${error instanceof Error ? error.message : error}` +
				(errors.length ? `\npage errors:\n${errors.join('\n')}` : '') +
				`\nscreen:\n${screen.slice(0, 2_000)}` +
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
