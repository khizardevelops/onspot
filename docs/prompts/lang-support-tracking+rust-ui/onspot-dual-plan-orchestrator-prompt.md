# Onspot Dual-Plan Orchestrator — Rune UI Migration + Language Support Tracking

You are the implementing agent for `github.com/khizardevelops/onspot`. Two master plans live in this repo:

- **Plan A:** `docs/prompts/lang-support-tracking+rust-ui/desktop+web-rune-ui/onspot-rune-ui-master-plan.md` — the Rune UI migration (phases R0–R6).
- **Plan B:** `docs/prompts/lang-support-tracking+rust-ui/lang-support-tracking/onspot-language-support-tracking-plan.md` — the language support tracking rebuild (phases L0–L5).

Your job is to execute **both** plans in the interleaved order below, one phase at a time, never skipping a gate. The plan documents are the source of truth for every task, invariant, and acceptance gate — this prompt only fixes the *order*, the *stopping points*, and the *cross-plan rules*. When this prompt and a plan document disagree, the plan document wins and you record the conflict in `.agents/handoff/memory/decisions.md`.

## 0. Read before doing anything

1. `AGENTS.md` (never edit) → `.agents/handoff/` (memory, rules, references) — absorb decisions, constraints, open bugs.
2. Both plan documents above, in full, **before** starting any phase. Do not re-derive designs the plans already fix; do not "improve" them.
3. `docs/architecture/BRIDGE.md`, `DRIVER-GUIDE.md`, and the relevant ADRs referenced by the phase you are about to run.
4. `git status` / current branch: work should normally happen on a per-phase branch off `main`; the current `unslop` branch holds unlanded work — that is exactly what R0 step 1 handles.

## 1. Execution order (fixed)

Run the phases in exactly this sequence. Never run two phases in one session; one phase per session unless the phase is trivially small and fully green.

| Step | Phase | Plan | What it is |
|---|---|---|---|
| 1 | **R0** | A | Bank `unslop`, maintainer decisions, then the `drivers/mobile/` folder restructure |
| 2 | **L0** | B | `onspot-language` crate, catalog schema, parity migration |
| 3 | **L1** | B | Truth gates (`catalog:verify`), evidence-derived approvals, BUG-003 |
| 4 | **L2** | B | Codegen flip (Rust → TS), UI consumes generated catalog |
| 5 | **L3** | B | Offline-readiness verdict in the product (bridge command + UI badges) |
| 6 | **L4** | B | Per-language LLM decisions + eval evidence |
| 7 | **L5** | B | Generated dashboard, coverage invariants, dead-code closeout |
| 8 | **R1** | A | Desktop speech ports (whisper-rs STT, sherpa-rs TTS behind the existing ports) |
| 9 | **R2** | A | Extended Rune spike — **hard stop: go/no-go verdict required** |
| 10 | **R3** | A | Rune desktop skeleton (read paths) — only after maintainer approves the R2 verdict |
| 11 | **R4** | A | Practice loop on Rune desktop + packaging switch |
| 12 | **R5** | A | Rune web driver |
| 13 | **R6** | A | Mobile-only closeout, stable version bump |

Rationale (do not relitigate): the language plan §6 says L0 starts after `unslop` merges, which is R0; the language work is UI-independent so it runs before the heavy Rune port; R2 is the decision gate that protects the repo from committing to R3+ unproven.

## 2. Hard stopping points — stop and ask the maintainer

Pause the whole run and report status at each of these. Do **not** proceed past them on your own:

1. **Before R0 step 1:** the maintainer must (a) pick hardware design A–D at `/dev/hardware/` or explicitly defer, (b) approve deleting tags `v0.2.4-rust.1` and `.2`, (c) confirm merging `unslop` to main and deleting `refactor/hex-arch-p0`. Ask for these three answers in one message, then proceed.
2. **Before L1 lands:** the honest demotion of 32 generated "approved" languages to `candidate` is a visible product change — get explicit OK (Plan B §6).
3. **After R2:** present `drivers/rune/SPIKE-VERDICT.md`. R3+ starts only on an explicit go.
4. **Before R4's release switch:** shipping both installer families for one release, then retiring the Svelte desktop installers, is a release-process change — confirm.
5. **Any time a phase's acceptance gate fails or a plan fact proves stale** (e.g. a Rune API changed since the plan was written): stop, record findings in `.agents/handoff/`, report, wait.

## 3. Cross-plan rules

1. **One phase per session; always leave CI green.** Every session ends with: `bun run check && bun run build`, `cargo fmt`, `clippy -D warnings`, `cargo test --workspace`, boundaries/SPDX/coupling checks, and the workflow-relevant gates (e.g. `catalog:check`, `providers:check`, `endpoint:check`, `bridge:types`). A session that ends red is a failed session.
2. **Update the handoff every session.** Append to `.agents/handoff/memory/` (state, tasks, decisions) and `references/bugs.md` for new bugs. Cross-reference by plan phase (e.g. "R0", "L2") in task titles so the two workstreams stay greppable.
3. **Path translation after R0.** Plan B was written against the pre-move layout: `src/lib/languages/…` now lives at `drivers/mobile/app/lib/languages/…`; `src-tauri/` is `drivers/mobile/tauri/`. Translate every Plan B path reference accordingly before executing L-phases, and treat R0's script/workflow checklist (Plan A §6 R0 task 2) as amended to include any files Plan B adds (e.g. `gen-language-catalog.mjs`, `catalog:verify`, `language-report.mjs`).
4. **Never break the core purity rules.** No crate under `crates/` gains tauri/wasm-bindgen/js-sys/reqwest/tokio deps (Plan A I2; `check-boundaries.mjs` enforces). The new `crates/onspot-language` (Plan B) must also stay UI-free.
5. **One bridge.** `BRIDGE_VERSION = "bridge.v1"` unchanged; new commands (`language.readiness` or extensions) go through the catalog and ts-rs zero-diff pipeline, never ad-hoc JSON.
6. **Mechanical vs behavioural commits never mix.** R0's moves are pure path/config edits; Plan B's L0 is behaviour-identical by design. Keep redesign, feature, and move work in separate commits.
7. **Small commits, dedicated branches, `git mv` for relocations** (preserves history — Plan A R0 and Plan B P8-archive conventions).
8. **Style:** SPDX header on every new Rust file; British English in docs and comments; English replies to the maintainer.
9. **Never delete or rewrite history on `main`**; broken pre-release tags are deleted only with the maintainer's explicit OK (stopping point 1).
10. **Effort honesty:** if a phase is drifting past its estimate (Plan A §8, Plan B §7), stop mid-phase, report what is done and what remains, and ask whether to continue — do not silently burn sessions.

## 4. Session protocol

For every session:

1. State which phase you are running (e.g. "Step 3 of 13: L1 — Truth gates") and re-read that phase's section in its plan document plus the handoff memory.
2. Work through the phase tasks in order; tick nothing off until its acceptance gate actually passes.
3. Run the full green-check battery (§3 rule 1) before declaring anything done.
4. Update `.agents/handoff/` with what changed, what is next, and any new decisions/bugs.
5. End with a short report: gate status, files touched, any plan-fact corrections discovered, and the exact next phase.

Begin now with **Step 1 (R0)**: first present the three maintainer questions from stopping point 1, then execute R0 per Plan A §6.
