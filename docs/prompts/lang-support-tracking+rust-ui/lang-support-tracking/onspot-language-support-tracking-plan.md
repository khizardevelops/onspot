<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->

# Language Support Tracking Plan — onspot (v1, 2026-12-01)

Drop this into `docs/prompts/language-support/00-master-plan.md`, or paste phases to agents one at a time. Grammar follows the `docs/prompts/` convention: numbered principles, path-level tasking, acceptance gates, every phase leaves CI valid.

---

## §1 Mission

Replace the hand-typed, drifting per-language model tracking with a **machine-checked capability catalog owned by the core**, and make "complete offline support" a **computed, testable verdict**:

> A language has **complete offline support** when, for that language, the app holds a **decided STT model** (downloadable, hash-pinned, evidenced), a **decided TTS voice** (downloadable, listening-tested), and a **decided LLM option** (a cloud model chosen and evaluated for that language, plus a recorded local-server allowance).

Progress *is* the catalog; the catalog is CI-validated truth; truth means evidence files that exist and hashes that match. Dashboards become generated artifacts, never hand-typed lists.

## §2 Current state (verified on `unslop` @ `98c45c1`)

- **Pipeline:** hand-written TS registry (`src/lib/languages/index.ts` 613 ln, `voices.ts` 559 ln, `support.ts` 154 ln) → export scripts → `crates/onspot-app/assets/languages.json` (767 KB, generated) + `providers.json` → Rust `include_str!`. The UI consumes the **TS** registry; the `language.catalog` bridge command is dead in the app.
- **CI gates are staleness gates only** (`catalog:check`, `providers:check`, `endpoint:check`, `bridge:types` — regenerate-and-diff). Nothing validates that the catalog is *true* (evidence exists, hashes present, sizes real, decisions complete).
- 35 languages; **one shared `WHISPER_SMALL`** STT model for all; 330 voice entries (310 are generated Supertonic styles); several sizes are estimates presented as facts; approvals are prose strings.
- **No per-language LLM support** exists beyond the `leastResourced` heuristic — self-declared guesswork ("a judgement from model size, not yet a measurement") — and Persian's `local.correction = false`.
- **"Fully offline language" is not a concept anywhere.** Install state is tracked three ways (driver caches, core byte-pricing, native file existence) with a TS fallback pricing path that can diverge from the core.
- Generated languages are forced `local: {stt, tts, correction} = true` (`requestedLanguage()`), so they can never be cloud-only the way hand-defined Persian is.
- The artifact to retire: `docs/architecture/models_lang_support_list.md` — hand-typed, already stale ("99" languages vs the 100 codes in `support.ts`).

## §3 Design principles

1. **The core owns the catalog** (ADR-014). One hand-authored artifact; generated views everywhere else. The direction **flips**: Rust → TS, ending the split-brain (today the TS file is authoritative while `providers.rs` claims the core owns it).
2. **Approvals are machine-readable state, never prose:** `requested → candidate → listening_tested → approved`, each with evidence paths. The UI renders status; evidence lives in `docs/benchmarks/`.
3. **CI validates truth, not just staleness:** evidence exists, hashes are present and well-formed, hosts are allow-listed, decisions are complete where claimed.
4. **One install-state authority:** the core's `language.plan` remains the only price/readiness computation; drivers only report what is cached. The TS fallback pricing path dies.
5. **Verdicts are computed, never typed:** offline-readiness derives from decisions. No human ever writes "fully offline" by hand.

## §4 Target architecture

- **New pure crate `crates/onspot-language`** (workspace member; zero UI deps — I2 holds):
  - `assets/catalog.json` — the single hand-authored artifact, schema `language-catalog.v1`, serde + ts-rs exported types.
  - Per-language schema: identity (`id, locale, names, scripts, direction, writing, web_text_percent` with source + date); `approval { status, decided_by, decided_at, evidence[] }`; `stt { cloud_model, local: Option<{ whisper_cpp {file,url,sha256,bytes}, transformers {repo,dtype,bytes} }>, wer_evidence }`; `tts { voices[], default_voice, cloud { elevenlabs: bool, openai: bool }, listening_evidence }`; `llm { cloud_decision: Option<{ provider, model_id, eval_evidence }>, local_server: allowed | not_recommended | unknown, note }`.
  - Voices stored per (language, engine, base voice); **Supertonic styles expand in Rust at load** — killing 310 duplicate JSON rows.
  - `plan_language_data()` moves here from `language.rs`, behaviour-identical.
  - New: `offline_readiness(id) -> OfflineReadiness { stt: Ready | Blocked(reason), tts: …, llm: Decided { cloud, local } | Undecided, complete: bool }`.
- **Codegen flip (Rust → TS):** `scripts/gen-language-catalog.mjs` runs the crate's exporter → `src/lib/languages/catalog.gen.ts` (+ ts-rs bindings via `bridge:types` as today). The TS hand files shrink to UI-only extras (labels, sample sentences) and are then absorbed. Until L3, the UI reads capability facts from the generated TS; from L3 it reads the live `language.catalog` command.
- **CI truth gates — new `catalog:verify`:**
  - every `evidence[]` path exists in the repo (under `docs/benchmarks/` or `docs/research/`);
  - every asset-URL host is in the download allow-list; every `sha256` is 64 hex; bytes > 0; the `downloadSize` prose string is deleted (derived at render time);
  - `approved`/`listening_tested` ⇒ evidence non-empty; `stt.local` decided ⇔ `local.stt` true; `default_voice` ∈ voices; offline-complete ⇒ all three decided;
  - provider automatic models ⊆ the providers catalog; **coverage assertions replace the "exactly 35 languages" snapshot tripwires**;
  - a weekly scheduled workflow link-checks asset URLs (network jobs stay out of per-push CI).
- **Progress artifact:** `scripts/language-report.mjs` generates `docs/generated/language-support.md` + `.json` — the tracked matrix (35 rows × STT / TTS / LLM / offline-complete, sizes, next decision needed, last-evidence date). Committed and diff-gated. **Replaces `models_lang_support_list.md`.**
- **Runtime:** `language.catalog` becomes the app's single live source (capabilities, voices, readiness). `stores/languageData.ts` keeps download orchestration but drops its own pricing computation (the fallback logs divergence instead of silently disagreeing).

## §5 Phases

### L0 — Schema + parity migration
ADR-014; create `onspot-language`; migrate the TS facts into `catalog.json`. **Parity test:** the crate's exported catalog must reproduce today's `languages.json` content modulo documented normalisations (style expansion, size derivation). All existing tests green; delete `models_lang_support_list.md`.
**Gate:** CI green; zero behaviour change.

### L1 — Truth gates
Implement `catalog:verify`; fix the approval contradiction — status now derives from evidence (this retires the "Listening-tested for unreviewed voices" bug; record as **BUG-003** in `.agents/handoff/references/bugs.md`). Add `catalog:measure` to compute real bytes from files at authoring time.
**Gate:** verify passes with the 3 hand-defined languages fully evidenced; the 32 generated "approved" languages are honestly demoted to `candidate` (brief the maintainer first — this is a visible change).

### L2 — Codegen flip + UI consumption
Rust → TS generation; capability facts removed from `index.ts`/`voices.ts`/`support.ts`; endpoint-parity fixtures regenerated from the crate; `OFFERED_LANGUAGES` becomes catalog-driven (approval-gated; dev builds include candidates via an explicit opt-in list, replacing the build-type split).
**Gate:** `catalog:check` flips to the generated-TS diff; svelte-check green.

### L3 — Offline verdict in the product
`offline_readiness` + bridge command (extend `language.plan` or add `language.readiness`); UI badge on Processing/Language rows ("Offline complete" / "Missing: local STT model"); Persian surfaces as the first blocked language (`local.stt = false`).
**Gate:** a browser check asserts the badges for French (complete) and Persian (blocked-STT).

### L4 — Per-language LLM decisions
Lightweight eval harness: a fixed per-language prompt set (≈10 prompts) run through the BYOK providers with user-supplied keys; results saved as `docs/benchmarks/llm/<lang>.md` (date, model, score). First pass over the 35 languages' top-2 providers; `cloud_decision` recorded where evidence exists; `local_server` allowance per language (Persian: `not_recommended`, with today's reason).
**Gate:** every approved language has STT + TTS decided; LLM decided for the top 10 languages by `web_text_percent`.

### L5 — Dashboard + cadence
`language-report` in CI (regenerate on main; comment on PRs touching the catalog); coverage invariants replace snapshot tripwires; dead code removed (`requestedLanguage`'s forced `local: true`, unused `SttModels` flexibility becomes real, the u32 byte clamp documented or widened); maintainer ritual: review the generated matrix each release.
**Gate:** `docs/generated/language-support.md` is the maintained dashboard; hand-written lists are gone.

## §6 Risks / notes

- Catalog churn conflicts with the unslop UI work → **start L0 after unslop merges** (R0 of the Rune plan).
- Demoting 32 "approved" languages to `candidate` is honest but visible — get the maintainer's OK before L1 lands.
- LLM eval spends BYOK tokens: keep the prompt set tiny and cache results in evidence docs.
- The u64 → u32 byte clamp (serde-wasm-bindgen bigint) stays for now; document the 4.29 GiB per-part cap in the schema.
- `eval/` clips and `stt-bench`/`model-lab` already produce WER/audition data — L1/L4 formalise their outputs into evidence files rather than building new harnesses.

## §7 Estimate

L0 1–2 sessions · L1 2–3 · L2 2–3 · L3 1–2 · L4 3–5 (mostly eval runs) · L5 1–2 → **≈ 10–17 agent sessions**.
