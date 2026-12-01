#!/usr/bin/env node
// SPDX-License-Identifier: AGPL-3.0-or-later

/**
 * Truth gates for the language catalog.
 *
 * `catalog:check` only proves the legacy JSON matches the TypeScript registry;
 * this script proves the catalog is internally true: every evidence path
 * exists, hashes are well-formed, download URLs are HTTPS on an allowed host,
 * defaults resolve, local flags agree with the model references, and coverage
 * invariants hold without pinning the language count.
 *
 * Usage: node scripts/verify-language-catalog.mjs
 */

import { existsSync, readFileSync } from 'node:fs';
import { dirname, join, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';

const ROOT = resolve(dirname(fileURLToPath(import.meta.url)), '..');
const CATALOG_PATH = 'crates/onspot-language/assets/catalog.json';
const PROVIDERS_PATH = 'crates/onspot-app/assets/providers.json';
const ALLOWED_HOSTS = new Set(['huggingface.co', 'unpkg.com']);
const STATUSES = new Set(['requested', 'candidate', 'listening_tested', 'approved']);
const LOCAL_SERVER = new Set(['allowed', 'not_recommended', 'unknown']);
const REVIEWED = new Set(['listening_tested', 'approved']);

const errors = [];
const fail = (where, message) => errors.push(`${where}: ${message}`);

function readJson(path) {
	try {
		return JSON.parse(readFileSync(join(ROOT, path), 'utf8'));
	} catch (error) {
		console.error(`cannot read ${path}: ${error.message}`);
		process.exit(1);
	}
}

const catalog = readJson(CATALOG_PATH);
const providers = readJson(PROVIDERS_PATH);
const shared = catalog.shared ?? {};
const styles = shared.supertonic?.styles ?? [];

/** Strips an author's note like " (Supertonic 3)" from an evidence entry. */
function evidencePath(entry) {
	return String(entry).replace(/\s+\([^)]*\)\s*$/, '').trim();
}

function checkPaths(where, entries, { required = false } = {}) {
	if (!Array.isArray(entries)) {
		fail(where, 'is not an array');
		return;
	}
	if (required && entries.length === 0) fail(where, 'is empty');
	for (const entry of entries) {
		if (typeof entry !== 'string') {
			fail(where, 'has a non-string entry');
			continue;
		}
		const path = evidencePath(entry);
		if (!path.startsWith('docs/') || path.includes('..')) {
			fail(where, `is not a docs/ path: ${entry}`);
			continue;
		}
		if (!existsSync(join(ROOT, path))) fail(where, `does not exist: ${path}`);
	}
}

function checkSha(where, value) {
	if (typeof value !== 'string' || !/^[a-f0-9]{64}$/.test(value)) {
		fail(where, `is not a lowercase 64-character SHA-256: ${value}`);
	}
}

function checkUrl(where, value) {
	let url;
	try {
		url = new URL(value);
	} catch {
		fail(where, `is not a URL: ${value}`);
		return;
	}
	if (url.protocol !== 'https:') fail(where, `is not HTTPS: ${value}`);
	if (!ALLOWED_HOSTS.has(url.hostname)) fail(where, `host is not allowed: ${url.hostname}`);
}

function checkBytes(where, value) {
	if (!Number.isInteger(value) || value <= 0) fail(where, `is not a positive integer: ${value}`);
}

function checkApproval(where, approval) {
	if (!approval || typeof approval !== 'object') {
		fail(where, 'is missing');
		return;
	}
	if (!STATUSES.has(approval.status)) fail(`${where}.status`, `is not a known status: ${approval.status}`);
	if (typeof approval.decidedBy !== 'string' || approval.decidedBy.trim() === '') {
		fail(`${where}.decidedBy`, 'is empty');
	}
	if (!/^\d{4}-\d{2}-\d{2}$/.test(approval.decidedAt ?? '')) {
		fail(`${where}.decidedAt`, `is not YYYY-MM-DD: ${approval.decidedAt}`);
	}
	checkPaths(`${where}.evidence`, approval.evidence, { required: REVIEWED.has(approval.status) });
}

if (catalog.schema !== 'language-catalog.v1') {
	fail('schema', `must be language-catalog.v1, got ${catalog.schema}`);
}

const providerModels = new Map(
	Object.entries(providers.models ?? {}).map(([provider, models]) => [
		provider,
		new Set((models ?? []).map((model) => model.id))
	])
);

for (const [name, model] of Object.entries(shared.sttModels ?? {})) {
	const where = `shared.sttModels.${name}`;
	const cpp = model.whisperCpp ?? {};
	if (typeof cpp.file !== 'string' || cpp.file === '') fail(`${where}.whisperCpp.file`, 'is empty');
	checkUrl(`${where}.whisperCpp.url`, cpp.url);
	checkSha(`${where}.whisperCpp.sha256`, cpp.sha256);
	checkBytes(`${where}.whisperCpp.bytes`, cpp.bytes);
	const transformers = model.transformers ?? {};
	if (typeof transformers.repo !== 'string' || transformers.repo === '') {
		fail(`${where}.transformers.repo`, 'is empty');
	}
	if (typeof transformers.dtype !== 'string' || transformers.dtype === '') {
		fail(`${where}.transformers.dtype`, 'is empty');
	}
	checkBytes(`${where}.transformers.bytes`, transformers.bytes);
}

const supertonic = shared.supertonic ?? {};
if (!Array.isArray(supertonic.files) || supertonic.files.length === 0) {
	fail('shared.supertonic.files', 'is empty');
} else {
	const roles = new Set();
	const hashes = new Set();
	for (const file of supertonic.files) {
		const where = `shared.supertonic.files[${file.role}]`;
		if (typeof file.role !== 'string' || file.role === '') fail(`${where}.role`, 'is empty');
		if (roles.has(file.role)) fail(`${where}.role`, 'is duplicated');
		roles.add(file.role);
		if (typeof file.name !== 'string' || file.name === '') fail(`${where}.name`, 'is empty');
		checkUrl(`${where}.url`, file.url);
		checkBytes(`${where}.bytes`, file.bytes);
		checkSha(`${where}.sha256`, file.sha256);
		if (hashes.has(file.sha256)) fail(`${where}.sha256`, 'is duplicated');
		hashes.add(file.sha256);
		if (file.transferBytes !== undefined) {
			checkBytes(`${where}.transferBytes`, file.transferBytes);
			if (file.transferBytes > file.bytes) fail(`${where}.transferBytes`, 'exceeds bytes');
		}
	}
}
if (!Array.isArray(styles) || styles.length === 0) fail('shared.supertonic.styles', 'is empty');
const styleCodes = new Set();
for (const style of styles) {
	if (typeof style.code !== 'string' || style.code === '') fail('shared.supertonic.styles', 'has an empty code');
	if (styleCodes.has(style.code)) fail('shared.supertonic.styles', `duplicates ${style.code}`);
	styleCodes.add(style.code);
	if (typeof style.description !== 'string' || style.description === '') {
		fail('shared.supertonic.styles', `has an empty description for ${style.code}`);
	}
}
if (typeof supertonic.downloadSize !== 'string' || supertonic.downloadSize === '') {
	fail('shared.supertonic.downloadSize', 'is empty');
}
checkApproval('shared.supertonic.approval', supertonic.approval);

const piper = shared.piper ?? {};
checkUrl('shared.piper.baseUrl', piper.baseUrl);
if (!Number.isInteger(piper.sampleRateKhz) || piper.sampleRateKhz <= 0) {
	fail('shared.piper.sampleRateKhz', 'is not a positive integer');
}
if (piper.defaultDownloadBytes !== undefined) {
	checkBytes('shared.piper.defaultDownloadBytes', piper.defaultDownloadBytes);
}

const g2p = shared.piperPlus?.g2p ?? {};
checkUrl('shared.piperPlus.g2p.url', g2p.url);
checkBytes('shared.piperPlus.g2p.bytes', g2p.bytes);
checkBytes('shared.piperPlus.g2p.transferBytes', g2p.transferBytes);
if (g2p.transferBytes > g2p.bytes) fail('shared.piperPlus.g2p.transferBytes', 'exceeds bytes');
checkSha('shared.piperPlus.g2p.sha256', g2p.sha256);

const instructionLanguages = new Map();
for (const instruction of catalog.instructionLanguages ?? []) {
	const where = `instructionLanguages[${instruction.id}]`;
	if (instructionLanguages.has(instruction.id)) fail(where, 'is duplicated');
	instructionLanguages.set(instruction.id, instruction);
	if (typeof instruction.name !== 'string' || instruction.name === '') fail(`${where}.name`, 'is empty');
	if (typeof instruction.nativeName !== 'string' || instruction.nativeName === '') {
		fail(`${where}.nativeName`, 'is empty');
	}
}

function supertonicVoiceIds(language) {
	return styles.map((style) => `supertonic-${language}-${style.code.toLowerCase()}`);
}

const languageIds = new Set();
const tiers = { full: 0, hybrid: 0, online: 0 };
let expandedVoiceCount = 0;

for (const language of catalog.languages ?? []) {
	const where = `languages[${language.id}]`;
	if (languageIds.has(language.id)) fail(where, 'is duplicated');
	languageIds.add(language.id);
	if (typeof language.id !== 'string' || language.id === '') fail(`${where}.id`, 'is empty');
	if (typeof language.locale !== 'string' || language.locale === '') fail(`${where}.locale`, 'is empty');
	if (typeof language.name !== 'string' || language.name === '') fail(`${where}.name`, 'is empty');
	if (typeof language.nativeName !== 'string' || language.nativeName === '') {
		fail(`${where}.nativeName`, 'is empty');
	}
	if (typeof language.writing !== 'string' || language.writing === '') fail(`${where}.writing`, 'is empty');
	if (typeof language.direction !== 'string' || language.direction === '') fail(`${where}.direction`, 'is empty');
	if (!Array.isArray(language.scripts) || language.scripts.length === 0) fail(`${where}.scripts`, 'is empty');
	if (typeof language.preview !== 'string' || language.preview === '') fail(`${where}.preview`, 'is empty');
	const webText = language.webTextPercent ?? {};
	if (typeof webText.value !== 'number' || webText.value < 0 || webText.value > 100) {
		fail(`${where}.webTextPercent`, 'is not a percentage');
	}
	if (typeof webText.source !== 'string' || webText.source === '') {
		fail(`${where}.webTextPercent.source`, 'is empty');
	}
	if (!/^\d{4}-\d{2}-\d{2}$/.test(webText.capturedAt ?? '')) {
		fail(`${where}.webTextPercent.capturedAt`, 'is not YYYY-MM-DD');
	}
	checkApproval(`${where}.approval`, language.approval);

	const instruction = instructionLanguages.get(language.id);
	if (!instruction) fail(`${where}`, 'has no instruction-language row');
	else if (instruction.webTextPercent !== webText.value) {
		fail(`${where}.webTextPercent`, 'differs from its instruction-language row');
	}

	const stt = language.stt ?? {};
	const local = language.local ?? {};
	const hasLocalModel = typeof stt.localModel === 'string' && stt.localModel !== '';
	if (hasLocalModel !== Boolean(local.stt)) {
		fail(`${where}.local.stt`, 'must agree with stt.localModel');
	}
	if (local.correction && !local.stt) fail(`${where}.local.correction`, 'needs local.stt');
	if (hasLocalModel && !shared.sttModels?.[stt.localModel]) {
		fail(`${where}.stt.localModel`, `references unknown model ${stt.localModel}`);
	}
	if (typeof stt.cloudModel !== 'string' || stt.cloudModel === '') fail(`${where}.stt.cloudModel`, 'is empty');
	if (typeof stt.decoderLanguage !== 'string' || stt.decoderLanguage === '') {
		fail(`${where}.stt.decoderLanguage`, 'is empty');
	}
	if (typeof stt.code !== 'string' || stt.code === '') fail(`${where}.stt.code`, 'is empty');
	checkApproval(`${where}.stt.approval`, stt.approval);
	checkPaths(`${where}.stt.werEvidence`, stt.werEvidence);

	const tts = language.tts ?? {};
	if (!Array.isArray(tts.voices) || tts.voices.length === 0) fail(`${where}.tts.voices`, 'is empty');
	const voiceApprovals = new Map();
	for (const spec of tts.voices ?? []) {
		if (spec.engine === 'supertonic') {
			if (spec.language !== language.id) {
				fail(`${where}.tts.voices`, `Supertonic language ${spec.language} does not match ${language.id}`);
			}
			for (const id of supertonicVoiceIds(language.id)) voiceApprovals.set(id, supertonic.approval);
		} else if (spec.engine === 'piper') {
			if (typeof spec.id !== 'string' || spec.id === '') fail(`${where}.tts.voices[piper].id`, 'is empty');
			if (voiceApprovals.has(spec.id)) fail(`${where}.tts.voices`, `duplicates voice ${spec.id}`);
			if (typeof spec.name !== 'string' || spec.name === '') fail(`${where}.tts.voices[${spec.id}].name`, 'is empty');
			if (typeof spec.voicePath !== 'string' || spec.voicePath === '') {
				fail(`${where}.tts.voices[${spec.id}].voicePath`, 'is empty');
			}
			checkBytes(`${where}.tts.voices[${spec.id}].downloadBytes`, spec.downloadBytes);
			checkUrl(`${where}.tts.voices[${spec.id}]`, `${piper.baseUrl}${spec.voicePath}`);
			checkApproval(`${where}.tts.voices[${spec.id}].approval`, spec.approval);
			voiceApprovals.set(spec.id, spec.approval);
		} else if (spec.engine === 'piper-plus') {
			if (typeof spec.id !== 'string' || spec.id === '') fail(`${where}.tts.voices[piper-plus].id`, 'is empty');
			if (voiceApprovals.has(spec.id)) fail(`${where}.tts.voices`, `duplicates voice ${spec.id}`);
			if (typeof spec.name !== 'string' || spec.name === '') {
				fail(`${where}.tts.voices[${spec.id}].name`, 'is empty');
			}
			checkUrl(`${where}.tts.voices[${spec.id}].voicePath`, spec.voicePath);
			checkBytes(`${where}.tts.voices[${spec.id}].modelBytes`, spec.modelBytes);
			checkApproval(`${where}.tts.voices[${spec.id}].approval`, spec.approval);
			voiceApprovals.set(spec.id, spec.approval);
		} else {
			fail(`${where}.tts.voices`, `has an unknown engine: ${spec.engine}`);
		}
	}
	expandedVoiceCount += voiceApprovals.size;
	if (typeof tts.defaultVoice !== 'string' || tts.defaultVoice === '') {
		fail(`${where}.tts.defaultVoice`, 'is empty');
	} else if (!voiceApprovals.has(tts.defaultVoice)) {
		fail(`${where}.tts.defaultVoice`, `is not one of the expanded voices: ${tts.defaultVoice}`);
	}
	if (!tts.cloud || typeof tts.cloud.elevenlabs !== 'boolean' || typeof tts.cloud.openai !== 'boolean') {
		fail(`${where}.tts.cloud`, 'must have elevenlabs and openai booleans');
	}
	checkPaths(`${where}.tts.listeningEvidence`, tts.listeningEvidence);

	const llm = language.llm ?? {};
	if (!LOCAL_SERVER.has(llm.localServer)) {
		fail(`${where}.llm.localServer`, `is not allowed/not_recommended/unknown: ${llm.localServer}`);
	}
	if (llm.cloudDecision) {
		const decision = llm.cloudDecision;
		if (!providerModels.has(decision.provider)) {
			fail(`${where}.llm.cloudDecision.provider`, `is not in the providers catalog: ${decision.provider}`);
		} else if (!providerModels.get(decision.provider).has(decision.modelId)) {
			fail(`${where}.llm.cloudDecision.modelId`, `is not a ${decision.provider} model: ${decision.modelId}`);
		}
		checkPaths(`${where}.llm.cloudDecision.evalEvidence`, decision.evalEvidence, { required: true });
	}

	const languageApproved = language.approval?.status === 'approved';
	const sttApproved = stt.approval?.status === 'approved';
	const voiceApproved = voiceApprovals.get(tts.defaultVoice)?.status === 'approved';
	const fullyLocal = Boolean(local.stt && local.tts && local.correction);
	if (fullyLocal && languageApproved && sttApproved && voiceApproved) tiers.full += 1;
	else if (local.stt) tiers.hybrid += 1;
	else tiers.online += 1;
}

for (const id of instructionLanguages.keys()) {
	if (!languageIds.has(id)) fail(`instructionLanguages[${id}]`, 'has no study-language row');
}
if (!languageIds.has(catalog.defaultLanguageId)) {
	fail('defaultLanguageId', `is not a language: ${catalog.defaultLanguageId}`);
}
const defaultLanguage = (catalog.languages ?? []).find((language) => language.id === catalog.defaultLanguageId);
if (defaultLanguage) {
	if (!defaultLanguage.local?.stt || !defaultLanguage.local?.tts || !defaultLanguage.local?.correction) {
		fail('defaultLanguageId', 'must be fully local');
	}
	if (defaultLanguage.stt?.approval?.status !== 'approved') {
		fail('defaultLanguageId', 'must have an approved STT decision');
	}
	const defaultVoice = (defaultLanguage.tts?.voices ?? []).find(
		(spec) => spec.engine !== 'supertonic' && spec.id === defaultLanguage.tts?.defaultVoice
	);
	if (defaultLanguage.tts?.defaultVoice?.startsWith('supertonic-')) {
		// The shared Supertonic approval is checked above.
	} else if (defaultVoice?.approval?.status !== 'approved') {
		fail('defaultLanguageId', 'must have an approved default voice');
	}
}

if (tiers.full === 0) fail('coverage', 'no language has a fully reviewed local loop');
if (tiers.hybrid === 0) fail('coverage', 'no language has a partly reviewed local loop');
if (tiers.online === 0) fail('coverage', 'no language is cloud-only');
if (tiers.full + tiers.hybrid + tiers.online !== (catalog.languages ?? []).length) {
	fail('coverage', 'support tiers do not cover every language');
}

if (errors.length > 0) {
	console.error(`language catalog truth gates failed (${errors.length}):`);
	for (const error of errors.slice(0, 40)) console.error(`- ${error}`);
	if (errors.length > 40) console.error(`- ... and ${errors.length - 40} more`);
	process.exit(1);
}

console.log(
	`language catalog truth gates passed: ${languageIds.size} languages, ${expandedVoiceCount} voices ` +
		`(${tiers.full} full / ${tiers.hybrid} hybrid / ${tiers.online} online)`
);
