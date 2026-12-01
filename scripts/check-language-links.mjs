#!/usr/bin/env node
// SPDX-License-Identifier: AGPL-3.0-or-later

/**
 * Weekly link check for every downloadable language asset.
 *
 * Network jobs stay out of per-push CI. This script follows redirects, accepts
 * unpkg's `?meta` answer when a HEAD is not served, and fails when a URL no
 * longer resolves to a non-empty file.
 *
 * Usage: node scripts/check-language-links.mjs
 */

import { readFileSync } from 'node:fs';
import { dirname, join, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';

const ROOT = resolve(dirname(fileURLToPath(import.meta.url)), '..');
const CONCURRENCY = 4;
const TIMEOUT_MS = 30_000;
const RETRIES = 2;

const catalog = JSON.parse(
	readFileSync(join(ROOT, 'crates/onspot-language/assets/catalog.json'), 'utf8')
);
const shared = catalog.shared ?? {};

const urls = new Map();
const add = (where, url) => {
	if (!url) return;
	if (!urls.has(url)) urls.set(url, []);
	urls.get(url).push(where);
};

for (const [name, model] of Object.entries(shared.sttModels ?? {})) {
	add(`shared.sttModels.${name}.whisperCpp`, model.whisperCpp?.url);
}
for (const file of shared.supertonic?.files ?? []) {
	add(`shared.supertonic.files[${file.role}]`, file.url);
}
add('shared.piperPlus.g2p', shared.piperPlus?.g2p?.url);
for (const language of catalog.languages ?? []) {
	for (const voice of language.tts?.voices ?? []) {
		if (voice.engine === 'piper') {
			add(`languages[${language.id}].tts.voices[${voice.id}]`, `${shared.piper?.baseUrl ?? ''}${voice.voicePath}`);
		} else if (voice.engine === 'piper-plus') {
			add(`languages[${language.id}].tts.voices[${voice.id}]`, voice.voicePath);
		}
	}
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

async function check(url) {
	const response = await fetchWithTimeout(url, { method: 'HEAD', redirect: 'follow' });
	if (response.ok) {
		const length = Number(response.headers.get('content-length'));
		if (Number.isFinite(length) && length > 0) return;
	}
	if (new URL(url).hostname === 'unpkg.com') {
		const parsed = new URL(url);
		const directory = parsed.pathname.slice(0, parsed.pathname.lastIndexOf('/') + 1);
		const meta = await fetchWithTimeout(`${parsed.origin}${directory}?meta`, { redirect: 'follow' });
		if (meta.ok) {
			const body = await meta.json();
			const name = parsed.pathname.slice(parsed.pathname.lastIndexOf('/'));
			const file = (body.files ?? []).find((entry) => entry.path.endsWith(name));
			if (file && Number.isInteger(file.size) && file.size > 0) return;
		}
	}
	const ranged = await fetchWithTimeout(url, { redirect: 'follow', headers: { Range: 'bytes=0-0' } });
	if (ranged.ok && /\/\d+$/.test(ranged.headers.get('content-range') ?? '')) return;
	throw new Error(`HTTP ${response.status}`);
}

async function main() {
	const entries = [...urls.entries()];
	let next = 0;
	const failures = [];
	async function worker() {
		while (next < entries.length) {
			const [url, places] = entries[next++];
			let lastError;
			for (let attempt = 0; attempt <= RETRIES; attempt++) {
				try {
					await check(url);
					lastError = undefined;
					break;
				} catch (error) {
					lastError = error;
				}
			}
			if (lastError) failures.push(`${url} (${lastError.message}; used by ${places.join(', ')})`);
		}
	}
	await Promise.all(Array.from({ length: CONCURRENCY }, worker));

	if (failures.length > 0) {
		console.error(`${failures.length} of ${urls.size} language asset links failed:`);
		for (const failure of failures) console.error(`- ${failure}`);
		process.exit(1);
	}
	console.log(`all ${urls.size} language asset links resolve`);
}

await main();
