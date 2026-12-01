#!/usr/bin/env node
// SPDX-License-Identifier: AGPL-3.0-or-later

/**
 * Measures the language catalog's download sizes from the live files.
 *
 * This is an authoring tool, not a per-push CI gate: it needs the network.
 * It reads every downloadable model URL, asks the host for the real byte size,
 * and (with `--write`) records the measurements in `catalog.json`.
 *
 *   node scripts/measure-language-catalog.mjs            # dry run
 *   node scripts/measure-language-catalog.mjs --write    # update the catalog
 *   node scripts/measure-language-catalog.mjs --check    # fail on drift
 *
 * unpkg files use its `?meta` endpoint (which also carries an integrity hash);
 * Hugging Face files use a redirect-following HEAD and fall back to a one-byte
 * range request when the CDN omits `content-length`.
 */

import { readFileSync, writeFileSync } from 'node:fs';
import { dirname, join, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';

const ROOT = resolve(dirname(fileURLToPath(import.meta.url)), '..');
const CATALOG_PATH = join(ROOT, 'crates/onspot-language/assets/catalog.json');
const CONCURRENCY = 4;
const TIMEOUT_MS = 30_000;
const RETRIES = 2;

const write = process.argv.includes('--write');
const check = process.argv.includes('--check');
const catalog = JSON.parse(readFileSync(CATALOG_PATH, 'utf8'));
const tasks = [];
const cache = new Map();

function task(where, url, oldBytes, apply, shaApply) {
	tasks.push({ where, url, oldBytes, apply, shaApply });
}

async function fetchWithTimeout(url, options = {}) {
	const controller = new AbortController();
	const timer = setTimeout(() => controller.abort(), TIMEOUT_MS);
	try {
		return await fetch(url, { ...options, signal: controller.signal });
	} finally {
		clearTimeout(timer);
	}
}

async function headLength(url) {
	const response = await fetchWithTimeout(url, { method: 'HEAD', redirect: 'follow' });
	if (!response.ok) throw new Error(`HEAD ${response.status}`);
	const length = Number(response.headers.get('content-length'));
	if (Number.isFinite(length) && length > 0) return length;

	const ranged = await fetchWithTimeout(url, { redirect: 'follow', headers: { Range: 'bytes=0-0' } });
	const match = /\/(\d+)$/.exec(ranged.headers.get('content-range') ?? '');
	if (match) return Number(match[1]);
	throw new Error('the host did not report a size');
}

function hexFromIntegrity(integrity) {
	const match = /^sha256-(.+)$/.exec(integrity ?? '');
	if (!match) return null;
	const hex = Buffer.from(match[1], 'base64').toString('hex');
	return /^[a-f0-9]{64}$/.test(hex) ? hex : null;
}

async function unpkgFile(url) {
	const parsed = new URL(url);
	const directory = parsed.pathname.slice(0, parsed.pathname.lastIndexOf('/') + 1);
	const meta = await fetchWithTimeout(`${parsed.origin}${directory}?meta`, { redirect: 'follow' });
	if (!meta.ok) throw new Error(`meta ${meta.status}`);
	const body = await meta.json();
	const file = (body.files ?? []).find(
		(entry) => entry.path === parsed.pathname || entry.path.endsWith(parsed.pathname.slice(parsed.pathname.lastIndexOf('/')))
	);
	if (!file || !Number.isInteger(file.size)) throw new Error('unpkg did not report the file size');
	return { bytes: file.size, sha256: hexFromIntegrity(file.integrity) };
}

async function measure(url) {
	if (cache.has(url)) return cache.get(url);
	const pending = (async () => {
		if (new URL(url).hostname === 'unpkg.com') return unpkgFile(url);
		return { bytes: await headLength(url), sha256: null };
	})();
	cache.set(url, pending);
	try {
		return await pending;
	} catch (error) {
		cache.delete(url);
		throw error;
	}
}

const shared = catalog.shared ?? {};
for (const [name, model] of Object.entries(shared.sttModels ?? {})) {
	const cpp = model.whisperCpp;
	if (cpp?.url) task(`shared.sttModels.${name}.whisperCpp.bytes`, cpp.url, cpp.bytes, (measured) => (cpp.bytes = measured));
}
for (const file of shared.supertonic?.files ?? []) {
	task(`shared.supertonic.files[${file.role}].bytes`, file.url, file.bytes, (measured) => (file.bytes = measured));
}
const g2p = shared.piperPlus?.g2p;
if (g2p?.url) {
	task(
		'shared.piperPlus.g2p.bytes',
		g2p.url,
		g2p.bytes,
		(measured) => (g2p.bytes = measured),
		(sha) => {
			if (!sha || g2p.sha256 === sha) return false;
			g2p.sha256 = sha;
			return true;
		}
	);
}
for (const language of catalog.languages ?? []) {
	for (const voice of language.tts?.voices ?? []) {
		if (voice.engine === 'piper') {
			const url = `${shared.piper?.baseUrl ?? ''}${voice.voicePath}`;
			task(`languages[${language.id}].tts.voices[${voice.id}].downloadBytes`, url, voice.downloadBytes, (measured) => {
				voice.downloadBytes = measured;
			});
		} else if (voice.engine === 'piper-plus') {
			task(`languages[${language.id}].tts.voices[${voice.id}].modelBytes`, voice.voicePath, voice.modelBytes, (measured) => {
				voice.modelBytes = measured;
			});
		}
	}
}

async function run() {
	// `apply` gets bytes; `shaApply` is an optional second callback for hashes.
	let next = 0;
	const results = [];
	async function worker() {
		while (next < tasks.length) {
			const current = tasks[next++];
			let lastError;
			for (let attempt = 0; attempt <= RETRIES; attempt++) {
				try {
					const measured = await measure(current.url);
					results.push({ ...current, measured });
					lastError = undefined;
					break;
				} catch (error) {
					lastError = error;
				}
			}
			if (lastError) results.push({ ...current, error: lastError });
		}
	}
	await Promise.all(Array.from({ length: CONCURRENCY }, worker));

	const failures = results.filter((result) => result.error);
	const changes = results.filter((result) => !result.error && result.measured.bytes !== result.oldBytes);

	const hashChanges = results.filter(
		(result) => !result.error && result.measured.sha256 && result.shaApply?.(result.measured.sha256)
	);
	for (const result of results) {
		if (result.error) console.error(`- ${result.where}: ${result.error.message} (${result.url})`);
	}

	for (const change of changes) {
		console.log(`${change.where}: ${change.oldBytes} -> ${change.measured.bytes}`);
		if (write) change.apply(change.measured.bytes);
	}

	for (const change of hashChanges) console.log(`${change.where} (sha256): updated`);
	if (write && (changes.length > 0 || hashChanges.length > 0)) {
		writeFileSync(CATALOG_PATH, `${JSON.stringify(catalog, null, '\t')}\n`);
		console.log(`updated the catalog in ${CATALOG_PATH}`);
	}
	if (failures.length > 0) {
		console.error(`${failures.length} URL${failures.length === 1 ? '' : 's'} could not be measured`);
		process.exitCode = 1;
	} else if (check && (changes.length > 0 || hashChanges.length > 0)) {
		console.error('the catalog measurements drifted; run without --check');
		process.exitCode = 1;
	} else {
		console.log(
			changes.length === 0 && hashChanges.length === 0
				? `all ${results.length} catalog sizes and hashes match their live files`
				: `${changes.length} of ${results.length} sizes and ${hashChanges.length} hashes differ${write ? ' and were written' : ' (dry run)'}`
		);
	}
}

await run();
