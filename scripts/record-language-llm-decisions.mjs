#!/usr/bin/env bun
// SPDX-License-Identifier: AGPL-3.0-or-later

/**
 * L4 catalog recorder: writes the per-language LLM decisions from evidence.
 *
 * - For the top-10 languages by Common Crawl web-text share, records
 *   `llm.cloudDecision = { provider: 'groq', modelId: 'openai/gpt-oss-120b',
 *   evalEvidence: ['docs/benchmarks/llm/<id>.md'] }` when that evidence doc exists.
 * - Sets `llm.localServer`: `not_recommended` for a language whose local
 *   correction engine is off (Persian today), else `allowed`.
 *
 * Then regenerates the driver TS registry and legacy JSON (`catalog:export`).
 */

import { readFileSync, writeFileSync, existsSync } from 'node:fs';
import { join, dirname } from 'node:path';
import { fileURLToPath } from 'node:url';

const REPO_ROOT = join(dirname(fileURLToPath(import.meta.url)), '..');
const CATALOG_PATH = join(REPO_ROOT, 'crates/onspot-language/assets/catalog.json');
const LLM_DIR = join(REPO_ROOT, 'docs/benchmarks/llm');

const catalog = JSON.parse(readFileSync(CATALOG_PATH, 'utf8'));

// The top 10 languages by web-text share, the gate's scope.
const top10 = [...catalog.languages]
	.sort((a, b) => (b.webTextPercent.value ?? b.webTextPercent) - (a.webTextPercent.value ?? a.webTextPercent))
	.slice(0, 10)
	.map((l) => l.id);

const GROQ_DECISION = {
	provider: 'groq',
	modelId: 'openai/gpt-oss-120b'
};

for (const language of catalog.languages) {
	// local_server allowance from the offered local correction engine.
	language.llm.localServer = language.local.correction ? 'allowed' : 'not_recommended';
	if (!language.local.correction) {
		language.llm.note =
			language.llm.note ??
			'No local correction model has passed the quality gates; cloud LLM only.';
	}

	// cloud decision where evidence exists (the top-10 gate).
	if (top10.includes(language.id)) {
		const evidence = join(LLM_DIR, `${language.id}.md`);
		if (existsSync(evidence)) {
			language.llm.cloudDecision = {
				...GROQ_DECISION,
				evalEvidence: [`docs/benchmarks/llm/${language.id}.md`]
			};
		}
	}
}

writeFileSync(CATALOG_PATH, `${JSON.stringify(catalog, null, '\t')}\n`);
console.log(
	`recorded local_server for ${catalog.languages.length} languages; cloud_decision for ${top10.length}`
);