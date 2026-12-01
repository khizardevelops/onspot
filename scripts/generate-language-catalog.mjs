#!/usr/bin/env bun
// SPDX-License-Identifier: AGPL-3.0-or-later

/**
 * Generates the driver's language registry from the Rust core catalog.
 *
 * The Rust crate (`crates/onspot-language`) is the single source of truth.
 * This script asks its `export-language-catalog` binary for the expanded
 * registry and writes two artifacts from it:
 *
 *   - `drivers/mobile/app/lib/languages/catalog.generated.ts` — the typed
 *     data the web driver consumes. `index.ts` and `voices.ts` re-export it,
 *     so capability facts live in the crate, not in hand-written driver files.
 *   - `crates/onspot-app/assets/languages.json` — the legacy L0 parity file.
 *
 * Pass `--check` to verify both are current without writing them.
 */

import { execFileSync } from 'node:child_process';
import { readFileSync, writeFileSync } from 'node:fs';
import { dirname, join, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';

const REPO_ROOT = resolve(dirname(fileURLToPath(import.meta.url)), '..');
const GENERATED_TS = join(
	REPO_ROOT,
	'drivers/mobile/app/lib/languages/catalog.generated.ts'
);
const LEGACY_JSON = join(REPO_ROOT, 'crates/onspot-app/assets/languages.json');

/** Run the Rust exporter and return its stdout. */
function runBinary(arg) {
	return execFileSync(
		'cargo',
		['run', '-q', '-p', 'onspot-language', '--bin', 'export-language-catalog', '--', arg],
		{ cwd: REPO_ROOT, encoding: 'utf8', maxBuffer: 64 * 1024 * 1024 }
	);
}

/** Map a crate approval (decidedBy/decidedAt/evidence[]) to the driver shape. */
function approval(record) {
	return {
		status: record.status,
		by: record.decidedBy,
		at: record.decidedAt,
		evidence: record.evidence.join(', ')
	};
}

/** A voice as the driver's `LanguageVoice` union sees it (no crate-only fields). */
function voice(entry) {
	const out = {
		id: entry.id,
		name: entry.name,
		engine: entry.engine,
		downloadSize: entry.downloadSize,
		downloadBytes: entry.downloadBytes,
		processing: entry.processing ?? null,
		approval: approval(entry.approval)
	};
	if (entry.voicePath !== undefined) out.voicePath = entry.voicePath;
	if (entry.samplePath !== undefined) out.samplePath = entry.samplePath;
	if (entry.modelLanguage !== undefined) out.modelLanguage = entry.modelLanguage;
	if (entry.language !== undefined) out.language = entry.language;
	if (entry.style !== undefined) out.style = entry.style;
	return out;
}

/** A language as the driver's `LanguageDefinition` sees it. */
function language(entry) {
	return {
		id: entry.id,
		locale: entry.locale,
		writing: entry.writing,
		direction: entry.direction,
		scripts: entry.scripts,
		local: entry.local,
		name: entry.name,
		nativeName: entry.nativeName,
		webTextPercent: entry.webTextPercent,
		approval: approval(entry.approval),
		stt: {
			models: entry.stt.models,
			decoderLanguage: entry.stt.decoderLanguage,
			code: entry.stt.code,
			approval: approval(entry.stt.approval)
		},
		defaultVoice: entry.defaultVoice,
		preview: entry.preview
	};
}

function buildTypeScript(expanded, sharedSource) {
	const languages = expanded.languages.map(language);
	const voicesByLanguage = Object.fromEntries(
		Object.entries(expanded.voicesByLanguage).map(([code, voices]) => [
			code,
			voices.map(voice)
		])
	);
	const shared = {
		supertonic: sharedSource.supertonic ?? null,
		piper: sharedSource.piper ?? null,
		piperPlus: sharedSource.piperPlus ?? null
	};
	const header = `// SPDX-License-Identifier: AGPL-3.0-or-later
//
// GENERATED FILE — do not edit by hand.
//
// The hand-authored source of truth is the Rust catalog:
//   crates/onspot-language/assets/catalog.json
// Rebuild with:  bun run catalog:export
import type { InstructionLanguage, LanguageDefinition, LanguageVoice } from './index';
import type { SupertonicFileRole, SupertonicModelFile } from './voices';

/** Every language onspot knows, expanded by the Rust core. */
export const LANGUAGES: readonly LanguageDefinition[] = ${JSON.stringify(languages, null, '\t')};

/** The languages explanations are taught in. */
export const INSTRUCTION_LANGUAGES: readonly InstructionLanguage[] = ${JSON.stringify(expanded.instructionLanguages, null, '\t')};

/** The default study language. */
export const DEFAULT_LANGUAGE_ID: string = ${JSON.stringify(expanded.defaultLanguageId)};

/** Every on-device voice, by the language it speaks. */
export const VOICES_BY_LANGUAGE: Readonly<Record<string, readonly LanguageVoice[]>> = ${JSON.stringify(voicesByLanguage, null, '\t')};

/** Every on-device voice across all languages. */
export const ALL_VOICES: readonly LanguageVoice[] = ${JSON.stringify(Object.values(voicesByLanguage).flat(), null, '\t')};

/** The languages Whisper (local or cloud) can recognise. */
export const STT_LANGUAGES: readonly string[] = ${JSON.stringify(expanded.languages.map((l) => l.id), null, '\t')};

/** The languages an ElevenLabs model speaks. */
export const ELEVENLABS_LANGUAGES: readonly string[] = ${JSON.stringify(
		expanded.languages.filter((l) => l.tts.cloud.elevenlabs).map((l) => l.id),
		null,
		'\t'
	)};

/** The languages OpenAI's speech API speaks. */
export const OPENAI_SPEECH_LANGUAGES: readonly string[] = ${JSON.stringify(
		expanded.languages.filter((l) => l.tts.cloud.openai).map((l) => l.id),
		null,
		'\t'
	)};

/** The shared Supertonic 3 model files. */
export const SUPERTONIC_MODEL_FILES: readonly SupertonicModelFile[] = ${JSON.stringify(
		shared.supertonic?.files ?? [],
		null,
		'\t'
	)};

/** Supertonic generation steps and speaking rate. */
export const SUPERTONIC_STEPS: number = ${JSON.stringify(shared.supertonic?.steps ?? 0)};
export const SUPERTONIC_SPEED: number = ${JSON.stringify(shared.supertonic?.speed ?? 1)};

/** The rhasspy Piper voices base URL. */
export const PIPER_VOICES_BASE: string = ${JSON.stringify(shared.piper?.baseUrl ?? '')};

/** The Japanese G2P dictionary shared by piper-plus voices. */
export const JAPANESE_G2P_URL: string = ${JSON.stringify(shared.piperPlus?.g2p.url ?? '')};
export const JAPANESE_G2P_BYTES: number = ${JSON.stringify(shared.piperPlus?.g2p.bytes ?? 0)};
export const JAPANESE_G2P_TRANSFER_BYTES: number = ${JSON.stringify(shared.piperPlus?.g2p.transferBytes ?? 0)};
export const JAPANESE_G2P_SHA256: string = ${JSON.stringify(shared.piperPlus?.g2p.sha256 ?? '')};
`;
	return header;
}

const check = process.argv.includes('--check');
const SOURCE_CATALOG = join(REPO_ROOT, 'crates/onspot-language/assets/catalog.json');

if (check) {
	const expanded = JSON.parse(runBinary('json'));
	const sharedSource = JSON.parse(readFileSync(SOURCE_CATALOG, 'utf8')).shared;
	const expectedTs = buildTypeScript(expanded, sharedSource);
	const legacy = runBinary('--legacy');
	const failures = [];
	if (readFileSync(GENERATED_TS, 'utf8') !== expectedTs) {
		failures.push(`${GENERATED_TS} is stale; run \`bun run catalog:export\`.`);
	}
	if (readFileSync(LEGACY_JSON, 'utf8') !== legacy) {
		failures.push(`${LEGACY_JSON} is stale; run \`bun run catalog:export\`.`);
	}
	if (failures.length) {
		console.error(failures.join('\n'));
		process.exit(1);
	}
	console.log('catalog.generated.ts and languages.json match the Rust catalog');
} else {
	const expanded = JSON.parse(runBinary('json'));
	const sharedSource = JSON.parse(readFileSync(SOURCE_CATALOG, 'utf8')).shared;
	writeFileSync(GENERATED_TS, buildTypeScript(expanded, sharedSource));
	writeFileSync(LEGACY_JSON, runBinary('--legacy'));
	console.log(`wrote ${expanded.languages.length} languages and ${Object.values(expanded.voicesByLanguage).flat().length} voices`);
}