<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->

# ADR-014 — The core owns the language catalog

- Status: accepted
- Date: 2026-12-01
- Deciders: migration lead, in the language-support tracking plan (L0)

## Context

The language facts live in two places with opposite authority. The TypeScript
registry under `drivers/mobile/app/lib/languages/` is hand-written and is what
the UI reads. `scripts/generate-language-catalog.mjs` copies it into
`crates/onspot-app/assets/languages.json`, which the Rust core reads through
`include_str!`. The generated file is the core's input, but the TS file is the
actual source, so `providers.rs` claiming the core owns the catalog is not true.

That split caused three problems:

- 310 of the 330 voice rows are the same ten Supertonic styles repeated for 31
  languages. Every language change duplicates model URLs, hashes and sizes.
- Approval state is prose (`by`, `at`, `evidence` strings), so CI cannot check
  whether a claimed test exists or whether a decision is complete.
- "Fully offline" is not a computed verdict anywhere; the app has no single
  answer for whether a language has STT, TTS and an LLM decision.

## Decision

- Add the pure crate `crates/onspot-language` with one hand-authored artifact,
  `assets/catalog.json`, schema `language-catalog.v1`.
- Store voices per `(language, engine, base voice)`. Supertonic's ten styles are
  stored once in `shared.supertonic` and expanded in Rust at load, so the JSON
  no longer contains 310 duplicate rows.
- Store the shared Whisper weights once in `shared.sttModels`; a language
  references its local model, and `stt.local` stays absent for a cloud-only
  language such as Persian.
- Make approvals machine-readable (`status`, `decided_by`, `decided_at`,
  `evidence[]`) and derive the offline verdict with `offline_readiness()`.
- Move `plan_language_data()` and its input/output types into the crate
  behaviour-identically. `onspot-app` keeps the `language` module as a
  re-export so the bridge and the use cases keep their existing paths.
- Add `onspot-language` to the core-crate guard and to the blueprint's target
  tree, so the same framework-free rule applies to it.
- The direction flips: from L2 the crate exports the TypeScript catalog and the
  hand-written TS files shrink to UI-only extras.

## Consequences

- One catalog to edit; the generated Rust and (from L2) TypeScript views follow.
- The L0 parity test rebuilds the old `languages.json` from the expanded
  catalog, so the move changes no planner byte or voice order.
- `docs/architecture/models_lang_support_list.md`, a stale hand-typed list, is
  deleted; the generated progress report replaces it in L5.
- The `language.catalog` bridge command now returns the expanded schema. It is
  currently unused by the app, so L0 changes no learner-visible behaviour.
- L1 can validate evidence, hashes and decisions; L3 can surface the computed
  readiness without inventing a second source of truth.
