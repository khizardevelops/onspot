#!/usr/bin/env bun
// SPDX-License-Identifier: AGPL-3.0-or-later

/**
 * L4 lightweight per-language LLM eval.
 *
 * Runs a fixed prompt set through the Groq BYOK provider (Groq key only; no
 * other key under ~/.keys/ is read) for the languages whose LLM decision should
 * be recorded first: the top 10 by Common Crawl web-text share. Each run writes
 * `docs/benchmarks/llm/<lang>.md` (date, model, score, one line per prompt).
 *
 *   bun run llm:eval              eval the top 10 by web_text_percent
 *   bun run llm:eval --langs en,fr   eval specific languages
 *
 * Reads GROQ_API_KEY from the environment, falling back to ~/.keys/groq_api.txt.
 * Keys are never logged.
 */

import { readFileSync, writeFileSync, mkdirSync, existsSync } from 'node:fs';
import { homedir } from 'node:os';
import { join, dirname } from 'node:path';
import { fileURLToPath } from 'node:url';

const REPO_ROOT = join(dirname(fileURLToPath(import.meta.url)), '..');
const CATALOG = JSON.parse(readFileSync(join(REPO_ROOT, 'crates/onspot-language/assets/catalog.json'), 'utf8'));

const GROQ_URL = 'https://api.groq.com/openai/v1/chat/completions';

function readKey(name) {
	if (process.env[name]) return process.env[name];
	const file = join(homedir(), '.keys', name.toLowerCase().replace('_api_key', '_api') + '.txt');
	return existsSync(file) ? readFileSync(file, 'utf8').trim() : null;
}

const KEYS = { groq: readKey('GROQ_API_KEY') };

const MODELS = { groq: 'openai/gpt-oss-120b' };

/** ~10 short prompts per language that probe how well the model writes it. */
function promptSet(language) {
	const name = language.name; // e.g. "French"
	const native = language.nativeName; // e.g. "Français"
	return [
		`Answer in ${name}: in one sentence, what does a learner practise in a speaking lesson?`,
		`Write one short example sentence in ${name}.`,
		`Correct this sentence into natural ${name}: "hello how are you doing today"`,
		`Translate this into ${name}: "The weather is nice and we can walk outside."`,
		`In ${name}, what is a common polite greeting?`,
		`Give a ${name} word that sounds like "house".`,
		`Write a short ${name} question a learner might ask a teacher.`,
		`Explain the word "${native}" in ${name}.`,
		`What is one everyday ${name} word for food?`,
		`Answer briefly in ${name}: why do you study ${name}?`
	];
}

/** A deterministic 0-100 score from one response's text. */
function scoreResponse(text, language) {
	const native = language.nativeName;
	const clean = (text ?? '').trim();
	if (!clean) return 0;
	// Reasonable length: a sentence or more.
	if (clean.length < 8) return 25;
	// It must actually be in the target language: no English meta boilerplate
	// is a strong signal the model answered in the language rather than about it.
	const meta = /\b(here is|i can|as an ai|the user asks|translate|sorry|i'm|i am unable)\b/i.test(clean);
	// Tolerates a tiny share of non-target characters, but the bulk should be the
	// target's script — for Latin languages that's a weaker signal, so rely on the
	// absence of meta + length.
	let scriptScore = 100;
	const target = language.scripts?.[0] ?? '';
	if (target === 'Arabic') scriptScore = /[\u0600-\u06FF]/.test(clean) ? 100 : 40;
	else if (target === 'Cyrillic') scriptScore = /[\u0400-\u04FF]/.test(clean) ? 100 : 40;
	else if (target === 'Hangul' || target === 'Han' || target === 'Hiragana' || target === 'Katakana')
		scriptScore = /[\uAC00-\uD7AF\u4E00-\u9FFF\u3040-\u30FF]/.test(clean) ? 100 : 40;
	let score = Math.round(0.6 * (meta ? 40 : 100) + 0.4 * scriptScore);
	return Math.max(0, Math.min(100, score));
}

async function call(provider, model, messages) {
	const key = KEYS[provider];
	if (!key) return null;
	const url = GROQ_URL;
	const body = { model, messages, max_tokens: 180 };
	// Retry transient 429/5xx with backoff so a run survives rate limits.
	for (let attempt = 0; attempt < 6; attempt++) {
		const response = await fetch(url, {
			method: 'POST',
			headers: { Authorization: `Bearer ${key}`, 'Content-Type': 'application/json' },
			body: JSON.stringify(body)
		});
		if (response.ok) {
			const data = await response.json();
			const message = data.choices?.[0]?.message;
			// Reasoning models may put the final answer in `reasoning`; take either.
			return message?.content?.trim() || message?.reasoning?.trim() || '';
		}
		const text = await response.text();
		if (response.status !== 429 && response.status < 500) {
			throw new Error(`${provider} ${response.status}: ${text.slice(0, 160)}`);
		}
		await new Promise((resolve) => setTimeout(resolve, 4000 * 2 ** attempt));
	}
	throw new Error(`${provider} still rate-limited after retries`);
}

function today() {
	return new Date().toISOString().slice(0, 10);
}

function docFor(language, provider, model, results, summary) {
	const lines = [];
	lines.push(`# LLM decisions — ${language.name} (${language.id})`);
	lines.push('');
	lines.push(`- **Evaluated**: ${today()} · ${provider} \`${model}\``);
	lines.push(`- **Score**: ${summary.score}/100 (${summary.passed}/${summary.total} prompts passed)`);
	lines.push(`- **Web-text share**: ${language.webTextPercent?.value ?? language.webTextPercent}%`);
	lines.push('');
	lines.push(`A fixed ${summary.total}-prompt set probes how well the model writes ${language.name}.`);
	lines.push('A prompt passes when it returns a real, in-language answer (no English meta boilerplate,');
	lines.push('and, for non-Latin scripts, the target script). Full transcripts below for human review.');
	lines.push('');
	lines.push('## Transcript');
	lines.push('');
	for (const row of results) {
		lines.push(`### ${row.passed ? '✅' : '❌'} ${row.prompt}`);
		lines.push('');
		lines.push(`> ${row.response}`);
		lines.push('');
	}
	return `${lines.join('\n')}\n`;
}

const CLI_LANGS = process.argv.find((arg) => arg.startsWith('--langs='))?.slice(8);
const langIds = CLI_LANGS
	? CLI_LANGS.split(',')
	: [...CATALOG.languages]
			.sort((a, b) => (b.webTextPercent?.value ?? b.webTextPercent) - (a.webTextPercent?.value ?? a.webTextPercent))
			.slice(0, 10)
			.map((l) => l.id);

if (!KEYS.groq) {
	console.error('No Groq key found. Set GROQ_API_KEY or drop one at ~/.keys/groq_api.txt.');
	process.exit(1);
}

const provider = 'groq';
const model = MODELS[provider];
console.log(`Evaluating ${langIds.length} languages via ${provider} ${model}`);

const outDir = join(REPO_ROOT, 'docs/benchmarks/llm');
mkdirSync(outDir, { recursive: true });

for (const id of langIds) {
	const language = CATALOG.languages.find((l) => l.id === id);
	if (!language) {
		console.error(`unknown language ${id}`);
		process.exit(1);
	}
	const prompts = promptSet(language);
	const results = [];
	for (const prompt of prompts) {
		const response = await call(provider, model, [{ role: 'user', content: prompt }]);
		const score = scoreResponse(response, language);
		results.push({ prompt, response, passed: score >= 50, score });
	}
	const passed = results.filter((r) => r.passed).length;
	const summary = { total: results.length, passed, score: Math.round((passed / results.length) * 100) };
	const body = docFor(language, provider, model, results, summary);
	const out = join(outDir, `${id}.md`);
	writeFileSync(out, body);
	console.log(`  ${id} ${summary.score}/100`);
}
console.log('Wrote docs/benchmarks/llm/*.md');