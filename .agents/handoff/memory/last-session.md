# Last Session

## 2026-12-03: R7 — the Rune session tab in the Svelte look

- **Ask.** "I want the Rune UI to look exactly like the Svelte one … treat the Svelte UI as the
  north star", the session tab first (cards, animation, blur, the hand-tuned dark mode).
- **Done.** Desk kit + paper/fonts/icons/tape; the session tab ported by three parallel agents
  (attempt card, feedback notebook + timeline, header/bar/stage/controls) plus the card stack
  and its snapping/glide/arrival motion; integrated, then light/dark/phone renders compared with
  the Svelte shots side by side (match apart from font metrics and the accent: the Svelte shots
  were exam-red, the sample session is casual-teal).
- **Found and fixed.** Scenes run before `setup`, so snapshots lacked paper (`state.still` waits).
  The fake transcript equalled its correction, so the corrected section was hidden (faithful
  to Svelte); the fake now has a real mistake. `test:rune-web` waited for the old view's words
  and used a punctuation-only correction, which the core drops (`llm-openai/src/parse.rs`).
- **Verified.** 135 driver tests, clippy native and wasm, fmt, svelte-check, boundaries,
  `test:rune-web`, snapshots regenerated.
- **Learned.** The distro Rust has no wasm target: run the CI wasm clippy as
  `RUSTC_BOOTSTRAP=1 cargo clippy … --target wasm32-unknown-unknown -Z build-std=std,panic_abort`.
  Wheel tests must aim off the card's own scroll (it scrolls its text first); negative dy is down.
- **Next.** Port History, Insights, Settings, About (faithfully), Welcome; the session follow-ups
  in tasks.md; PR #15 is stacked on #14; #14's merge still needs the maintainer.
- **Then: `/rune/` "Unknown failure" in Zen.** It persisted in Zen (not Firefox), with the Svelte
  tab open beside it. Not reproduced headless; a Web Lock now tells a second tab the database is
  in use (references/bugs.md). The maintainer's dev server once hung on every SvelteKit page (files
  under `static/` still served) after the checks ran; `touch vite.config.ts` restarted it cleanly.
  Headless Zen can be driven over WebDriver BiDi:
  `zen --headless --no-remote --profile DIR --remote-debugging-port=PORT`, then
  `ws://127.0.0.1:PORT/session`; give it a few seconds to exit before reusing a profile.
  Playwright's own Firefox needs `playwright-core install firefox` at the project's version (it
  removes unreferenced older browser builds).

## 2026-12-03: R5 — data parity (backup, restore, sync), interface scale, CI, docs

- **Ask.** "Go ahead polish it all out" (finish R5 parity, R3 leftovers, R6 docs, handoff).
- **Done.** Export/Restore and Cloud sync (Google Drive loopback + PKCE, WebDAV) on desktop and
  web; copy for every sync/network code; interface scale with device-local storage shared with
  the Svelte web app; `rune-checks.yml`; DRIVER-GUIDE Rune section and doc updates;
  `dev:rune:web`.
- **Found and fixed.** `/rune/` inherited the root layout's CSS zoom (a Svelte-stored scale would
  have scaled Rune's canvas too). `rune-desktop.yml` lacked `GGML_NATIVE=OFF` (whisper.cpp tuned
  to the CI CPU) and the Google client id. Two elements shared the key `sync-now`. Credential
  hints said "keychain" on the web. ubuntu-22.04's Python 3.10 has no `tomllib` (pin check).
- **Not done.** Text size (needs Rune practice parity first: translation note, word list,
  Feedback cards), narrow-window layout, Insights pattern detail, motion tokens; staging deploy,
  `/` swap, release tagging and retiring the Svelte desktop installers still need the maintainer.
- **Learned.** Rune's `runtime.find` returns the first element with a key in tree order, so keep
  keys unique within a screen. `--crop` measures in unzoomed points. A global `npx prettier`
  ignores this repo's style (no config here): never run it on project files.

## 2026-12-03: R5 — one core per web page, settings follow-through, web take, PWA

- **Ask.** "Continue where you left off" (R5 on `r5/rune-web`).
- **Found by testing, fixed.** (1) `/rune/` booted a second Svelte core over the same database —
  languageData's import-time `appSettings` subscription and every `getCoreClient()` helper; the
  page now adopts the shell's client first and languageData waits for `settingsReady`. (2) The web
  Svelte settings store was never loaded, so web STT/read-back used default settings. (3) Web
  practice used `no-key`/assumed keys; now real hashes. (4) Native keyless ledger bucket was `none`
  (core: `no-key`); now the core's `key_id`. (5) The web shell boots on defaults and the stored
  settings arrive later, but the data check/usage/badge never re-derived → Record held for
  "missing data" with cloud STT; native Settings STT/TTS switches had the same gap →
  `follow_settings`. (6) Production build: the shell's `index.html` shadowed the `/rune/` route;
  settings read failure looped forever; `/rune/` never registered the PWA; shell script/fonts never
  cached offline.
- **Verified.** 67 driver tests, clippy native + wasm, fmt, snapshots `--check`, svelte-check,
  boundaries, `test:practice` (Svelte), `test:rune-web` (also with `RUNE_CHECK_WEBGPU=1`),
  `test:rune-pwa`; native debug app run on a DB copy with a clean log.
- **Learned.** Headless Chrome gets a real WebGPU adapter here with `--enable-unsafe-webgpu
  --enable-features=Vulkan --use-angle=vulkan`. In dev, Vite serves a dynamic import of a static
  file as `…?import`, so a test must import the same URL to reach the started module. The Rune
  accessibility mirror always shows the sidebar's "Practice"; wait for "New prompt" instead.
- **Next.** Ask before the staging deploy and the `/` swap; browser matrix by hand.

## 2026-12-02: R4 slice 2 — downloads, usage, cloud read-back, installers

- **Merged.** After the Linux/macOS/Windows installer preview went green, PR #13 was squashed as
  `dad9342`. The branch `r5/rune-web` starts from that `main`.
- **R5 started.** Extracted the portable model (`Request`, `Reply`, `CoreError`, `Snapshot`,
  `HistoryEntry`, `OfflineBadge`, `LanguageDownloadOutcome`, `MAX_RECORDING_SECONDS`) into `model.rs`
  with a `CoreLink` trait implemented by the native `CoreClient`. Gated `core_host`, `host` and
  `speech` and their crates to non-wasm, added the wasm `start` entry and
  `drivers/rune/web-build.sh` (build-std shim). The wasm shell builds, and `web.rs` now has a
  `WebCore` `CoreLink` that boots `init_core_wasm` and calls `dispatch_wasm` for the read paths
  (settings, history, insights, readiness, language planning), forwarding events. The page's
  `globalThis.onspotSqlHost` (the Svelte `sqlHost.ts`) is required for storage; practice
  configure/speech, downloads, usage and keys still answer `web.not_wired`. Added a `/rune/`
  route that supplies the SQL host and loads the shell, `bun run rune:web` to build/copy it, and
  `bun run test:rune-web`, which now renders Rune's canvas in headless Chrome. The web host also
  answers the core's `HostRequest`s through the Svelte `createCoreHost` (capture, STT, HTTP, files,
  device, OAuth, downloads), and key status/save reuse the Svelte secret store. Practice configure
  and start now build the same `PracticeConfig`; read-back uses the Svelte `speakText`/
  `playStoredAudio`/`stopAudio` path. Usage now calls `usage.snapshot` (ledger meters; account
  probes not bridged); `/rune/` runs inside the existing PWA and is excluded from the precache.
  `bun run test:rune-web` now opens a fresh profile, waits for the Rune canvas and Practice
  screen, and fails on page errors; headless Chrome exercises Rune's CPU fallback. A recorded full
  take and live account probes remain.

- **Ask.** "Commit slice, then usage monitor"; then "keep working on the plan ... no slacking off".
- **How.** Branch `r4/downloads-and-voices` off `main` (`6c9f42d`). Committed the downloads/voice/
  playback slice (`821b98b`), the usage monitor (`440dd6a`), cloud read-back and its Settings rows
  (`5dec079`), cloud speech accounting (`054ca4e`), and the native installers (`88fbc37`). Pushed
  with the SSH URL because the HTTPS remote cannot prompt here; opened PR #13.
- **Found / fixed.** The host had no settings for cloud read-back; the `SpeechPiece` carries only
  the text, so the worker now remembers `AppSettings` on Configure/Start/LoadUsage and the host picks
  the provider. rodio has no Opus feature, so ElevenLabs is asked for MP3 (not the web's
  `opus_48000_32`) and an OpenAI-compatible server is retried with WAV on 400/415/422. Cloud calls
  were missing from the ledger; successful Groq transcriptions and cloud syntheses now record
  audio seconds / UTF-16 characters, key id, host and headers directly through
  `Core::usage_ledger()`.
- **Packaging.** `drivers/rune/packaging/`: `.deb` + `.AppImage`, `.app` + `.dmg`, `.zip` + NSIS;
  manual `.github/workflows/rune-desktop.yml` builds all of them and uploads Actions artifacts. It
  does not touch `release.yml` or publish — that is the plan's stop-and-ask gate.
- **Verified.** 61 driver tests; clippy `--all-targets`; fmt; snapshot trees unchanged and `--check`
  stable; root fmt/clippy and bridge language tests. Linux release binary and the 34 MB AppImage
  both pass `packaging/smoke-test.sh` on a fresh XDG profile (DB after 4 s).
- **Learned.** `dpkg-deb` is absent on this CachyOS host (the .deb branch is skipped locally), so
  the `.deb` needs the Ubuntu CI runner; the AppImage can be built and smoked here with the pinned
  continuous `appimagetool`. Edit-tool output occasionally injects a stray token (an extra `)`
  or a word fragment); read the file back after each write and grep for it.
- **Decision.** The maintainer wants both versions available side by side: the Rune driver is the
  desktop app; the existing Svelte APK (and web fallback) stays the mobile version. R6 may retire
  only the Svelte desktop installers, never mobile/Web.
- **Commands.** Added `bun run ui:targets` and an `action:ui:platform` script set
  (`dev:svelte:web|desktop|mobile`, `dev:rune:desktop`, matching `build:*`), with the old `dev`,
  `build`, `rune:*` and `android:*` names kept as aliases. Rune web is R5 and has no command.
- **Release.** `release.yml` gained a reusable `rune` job (the preview workflow) plus
  `rune-publish`, so tags ship Rune desktop installers beside the Svelte-Tauri ones; mobile and web
  are untouched.
- **History.** Added Open/Rename/Delete to each History card. Rename is an inline field, Delete an
  inline confirmation; both go through the bridge's session commands and reload on `history_changed`.
  Covered by a record → rename → delete test (62 driver tests).
- **CI.** The preview's macOS/Windows "headless" checks hung on Rune's `--snap` (no window server);
  replaced with an ad-hoc-signature/`.dmg` check and a zip/exe/DLL check. Blacksmith turned out to
  be organization-only (this repo is on a personal account), so the variable-driven hybrid was
  removed. The preview now caches the Rust target plus the sherpa-onnx prebuilt folder separately
  and repairs a partial prebuilt restore before building.
- **Next.** Push the packaging + handoff commits. Run the "Rune desktop preview" workflow on
  GitHub to smoke macOS/Windows installers on fresh profiles. Then ask the maintainer for the
  release switch (R4 stopping point 4): wire the Rune matrix into `release.yml`, ship both installer
  families for one release, and schedule retiring the Svelte desktop installers for R6. R5 follows
  after that decision.

## 2026-12-01: R4 practice loop, slice 1

- **How.** Native host for the core's host requests; Practice screen; keys in the keychain.
- **Found and fixed.** With no key the core still sent the evaluation (real 401) → recording is
  gated on an LLM being configured; tests must not reach the network → HTTP is an injectable
  transport; progress sinks called `block_on` inside `block_on` (panic, core hung) → one reporter
  thread + panic-safe replies; explanation markup printed raw → core parser + spans; choosing the
  current value wrote a row → no-op changes skip.
- **Result.** A real French take is transcribed natively and judged by Groq through the Rune host.
- **Then.** Start-up resumes the latest same-language session; History opens sessions in Practice.
- **Save point.** The maintainer asked to wrap up. PR #12 holds R4 slice 1 (pushed, unmerged).
- **Resume here.** (1) Check PR #12's CI and merge. (2) R4 slice 2: downloads UI
  (`language.download_stt/voice/cancel` host requests + progress), voice picker, usage monitor,
  recording playback, cloud read-back. (3) Ask the maintainer before the release switch (both
  installer families, then retire Svelte desktop). (4) Decide native Piper (sherpa `vits-piper`
  catalog assets). (5) R5 web driver, R6 closeout. R3 leftovers: remaining Settings rows,
  Insights detail, motion tokens, CI snapshot job.

## 2026-12-01: R1 desktop speech ports

- **Ask.** "keep working, finish the plan": R1 had been skipped; R4 needs it.
- **How.** Native engines in the Rune driver behind the existing ports; harness examples.
- **Found and fixed.** whisper.cpp takes `stt.code` (`fr`), not `decoderLanguage` (`french`);
  the static sherpa-onnx prebuilt aborted in onnxruntime's std::regex (libstdc++ clash), fixed by
  shared linking plus an rpath from the driver's own `build.rs` (a dependency's rpath flag does
  not reach the final binary).
- **Result.** WER 4.9% (17/345) vs 5.8% reference; Supertonic round-trips at 0.0% WER.
- **Next.** PR + merge, then R4 (host requests, practice screen, keys) on `r4/…`.

## 2026-12-01: R3 Rune desktop skeleton, slice 1

- **Ask.** Continue the dual plan (R3 after the R2 go), and after each change launch the app in
  debug mode, read logs and errors, fix, repeat.
- **How.** New branch `r3/rune-desktop-skeleton`. Replaced the hello app with `core_host` (boot +
  worker thread), `theme`, `copy`, `languages`, `app` (state, poll, keys, sidebar) and four
  screens on rune-kit. Tested with headless runtime tests, `--snap`/`--tree`/`--script` renders,
  and a live window against a scratch copy of the real `onspot.db` (never the original).
- **Found and fixed while testing.** Text overflowed cards (Rune text is one line unless `.wrap()`);
  a boot-time history/insights load raced the snapshot scenes and replaced their fixtures; the off
  switch knob was ink-dark on paper; Insights headed "Repeated mistakes" over ×1 patterns (now the
  Svelte groups); deletions read "x →" (now the red pen); 56 ms of reads in `init` (now on open).
- **Result.** 25 tests, clippy `-D warnings`, fmt, pins, SPDX, boundaries, coupling green. Interop
  gate met both ways on the DB copy. PR #10's three checks passed on `8bba8c6`; merged as `eba83ca`.
- **Learned.** The HTTPS remote has no credential helper; push with
  `git -c credential.helper= -c 'credential.helper=!gh auth git-credential' push` (T3's PR tool
  cannot push here either).
- **Next.** The remaining Settings rows, Insights detail, motion tokens, a CI
  snapshot job. R1 (speech ports) must land before R4.

## 2026-12-01: R2 Rune spike (PR #9)

- **Ask.** Continue Plan A: build a hello Rune app and check it headlessly (the maintainer's note).
- **How.** Created an isolated `drivers/rune/` workspace pinned to RUNE_REV `71add23e` with Rune's
  `[patch.crates-io]` list; a `drivers/rune/driver` hello screen; built it (~2m21s), ran its
  `Runtime` unit test, and rendered a headless 640x400 PNG via `--snap --scene on`. Copied
  `check_rune_pins.py` (passes). Wrote `SPIKE-VERDICT.md`.
- **Result.** Rune is viable: builds, renders headlessly, pin recipe works, core untouched. It is
  isolated because Rune needs the 2024 edition + a newer toolchain than onspot's MSRV 1.77.2.
  Provisional go for R3 on desktop; macOS/Windows packaging + wasm32/WebGPU web pending.
  PR #9's three checks passed on `14c35e9` and it merged as `1e5198c`.
- **Learned.** Rune does not inherit `[patch.crates-io]` from a dependency; the adopting workspace
  must replicate its full list (9 entries, incl. `accesskit_unix`). It must live in its own
  workspace to keep onspot's MSRV/CI green.
- **Next.** Maintainer go/no-go on the SPIKE-VERDICT gates R3+ (desktop skeleton); macOS/Windows
  packaging + wasm32/WebGPU web proof need other hosts.


## 2026-12-01: L5 dashboard + cadence (PR #8)

- **Ask.** Continue the dual plan: finish with the maintained support dashboard and CI cadence.
- **How.** Added `scripts/language-report.mjs` (`language-report`/`--check`) that regenerates
  `docs/generated/language-support.md` — the 35-language matrix (tier, local STT, read-back, LLM
  decision, voice count) from the catalog + expanded `languages.json`, with a maintainer-ritual
  note. Added `.github/workflows/language-report.yml` (`report` check): gate + comment on PRs
  touching the catalog, regenerate/commit on main. Documented the `u32` byte clamp in `plan.rs`.
- **Result.** Gate met: the dashboard is the maintained matrix; hand-written lists are gone.
  Coverage invariants were already in place (L1); `requestedLanguage` was removed in L2. Gates
  green; PR #8's four checks passed on `0f59b0b` and it merged as `2ebb662`.
- **Result.** This completes the Plan B language-support tracking leg (L0-L5).
- **Next.** The remaining work in the whole dual plan is the Plan A Rune UI migration (R0-R6),
  per `desktop+web-rune-ui/onspot-rune-ui-master-plan.md`.

## 2026-12-01: L4 per-language LLM decisions (PR #7)

- **Ask.** Continue the dual plan: record per-language LLM decisions via a lightweight BYOK eval.
- **How.** Built `scripts/eval-language-llm.mjs` (Groq-only, fixed 10-prompt set, deterministic
  scoring, retry-on-rate-limit) and ran it for the top-10 languages by web_text_percent — all
  scored 100/100 via Groq `openai/gpt-oss-120b`, writing `docs/benchmarks/llm/<lang>.md`. Built
  `scripts/record-language-llm-decisions.mjs` to set `cloud_decision` for the top-10 and
  `local_server` = allowed/not_recommended (Persian). Updated the catalog + regenerated artifacts.
- **Result.** Gate met: every approved language has STT+TTS decided; LLM decided for the top-10.
  Persian `local_server: not_recommended`. Gates green; PR #7's readiness test needed a rustfmt
  pass (`3264db0`) after CI flagged it; three checks green on `3264db0`; merged as `a64d183`.
- **Learned.** Only the user's Groq key is usable (the DeepSeek key has no balance, and the other
  `~/.keys/` entries are shared with a sibling — never read them). Record LLM decisions in the
  catalog and keep the readiness test in step (French is now fully offline-ready).
- **Next.** L5: dashboard + cadence (`language-report` in CI; `docs/generated/language-support.md`
  is the maintained dashboard; remove hand-written language lists).

## 2026-12-01: L3 offline-readiness verdict (PR #6)

- **Ask.** Continue the dual plan: surface the core's offline-readiness verdict in the product, with
  Persian as the first blocked language.
- **How.** Added a `language.readiness` bridge command returning `OfflineReadiness`; a driver
  `languageReadinessCore`; an `Offline complete` / `Missing: local STT model` badge in the
  Processing section; and a browser check (`bun run test:readiness`, dev route `/dev/readiness-check/`)
  that boots the wasm bridge and asserts the badges for French and Persian.
- **Result.** Badge reflects STT+read-back readiness (the `complete` flag needs L4's LLM decisions).
  Browser check passes: "fr: Offline complete · fa: Missing: local STT model". Gates green.
  The coupling matrix was refreshed after CI flagged it stale; PR #6's three checks passed on
  `c942e66` and it merged as `ca9e566`.
- **Learned.** A bridge request struct needs `#[serde(rename_all = "camelCase")]` to accept the
  driver's camelCase field names; the bridge response wraps the result (`{ readiness }`), so the
  driver must unwrap it. Rebuilding `bridge:wasm` after adding a command is required for the
  browser check to see it.
- **Next.** L4: per-language LLM decisions (eval harness over BYOK providers; Persian
  `local_server: not_recommended`).

## 2026-12-01: L2 catalog-driven registry (merged `a5f3c8e`)

- **Ask.** Continue the dual plan: make the TypeScript registry catalog-driven (L2) without
  demoting or hiding the 35 languages. Also the data partition was 96% full.
- **How.** Added a Rust `export-language-catalog` binary and exposed `legacy_catalog_json()`;
  new `scripts/generate-language-catalog.mjs` (`catalog:export`/`catalog:check`) regenerates
  `catalog.generated.ts` and the legacy `languages.json` from the crate. `index.ts`/`voices.ts`
  re-export the generated data; `support.ts` uses generated cloud-language sets; `OFFERED_LANGUAGES`
  is approval-gated with an empty explicit dev opt-in list. For disk: moved `dev-cache` (25G) to
  `/opt/onspot-dev-cache` (symlink at the old path; updated `android.local.env` + `build.sh`) and
  deleted the workspace `target/` (32G).
- **Result.** All 35 stay offered (override honored). Gates green; two CI fixes (stale coupling
  matrix; rustfmt on the new binary). PR #5's three checks passed on `e6c6ba7` and merged as
  `a5f3c8e`. `/mnt/data` went from 96% (5.2G free) to 43% (61G free).
- **Learned.** CI runs `coupling-audit.mjs --check` and `cargo fmt -- --check`, so a change to
  coupling counts or a new non-fmt-clean file needs the matrix refreshed and rustfmt run locally
  before the PR. rustup/cargo embed absolute paths in their caches, so a symlink (not a bare move)
  is the safe way to relocate `dev-cache`.
- **Next.** L3: surface the offline verdict in the product (`offline_readiness` + a bridge command,
  badge on Processing/Language rows; Persian surfaces as blocked for local STT).

## 2026-12-01: L1 truth gates

- **Ask.** Continue the whole dual plan; keep all 35 languages selectable (no demotion) while
  making the catalog's claims checkable.
- **How.** Added `catalog:verify` (offline truth gates), `catalog:measure` (live byte sizes and
  unpkg hashes), and a weekly link-check workflow; fixed BUG-003's misleading "Listening-tested"
  label; replaced the Rust language-count snapshot with coverage assertions; stripped parenthetical
  prose from evidence arrays and regenerated the legacy `languages.json`.
- **Result.** See state.md → "Language tracking L1 truth gates". Verify reports 35 languages,
  330 voices, 1 full / 33 hybrid / 1 online; 17 Piper/piper-plus sizes are now measured; every
  gate passes, including `cargo test --workspace` after clearing 5.6 GB of incremental artifacts
  for disk space. Committed as `e619c10`; PR #4's three checks passed and it merged as `8f2b1c3`.
- **Learned.** L0 parity is a hard constraint: any catalog truth edit must be mirrored in the
  TypeScript registry and `languages.json` regenerated, or the recursive parity test fails. unpkg's
  file metadata lives on its directory `?meta` endpoint and carries a usable SHA-256 integrity.
- **Next.** L2 is underway on branch `l2/catalog-driven-registry` (PR #5): the TypeScript registry is
  now generated from the Rust catalog. Merge PR #5 once its three checks pass (typescript re-run was
  needed after a stale coupling matrix), then continue to L3.

## 2026-12-01: language support grouping

- **Ask.** Keep all languages selectable and group the language dropdown into full support,
  offline + online support, and only online support; do not change support or options.
- **How.** Added a derived `languageSupportTier()`/`languageSupportGroup()` classifier, optional
  `group` support to the shared Select, and grouped the Studying picker. No catalog, approval,
  voice or offering data changed.
- **Result.** 35 options remain, 0 disabled; browser-verified groups 1/33/1 (French / generated 32
  + Japanese / Persian); flat Level picker still works. `bun run check` 0/0, build, boundaries,
  SPDX, catalog and provider checks pass. PR #3 passed its three checks on `f6507a0` and merged
  as `998fcfe`. Main workflows on `998fcfe` were still running at handoff.
- **Next.** Check main's workflows on `998fcfe`; then L1 truth gates still remain, without
  demoting the 32.

## 2026-12-01: language tracking L0

- **Ask.** Continue the dual-plan orchestrator after R0 merged; implement Plan B L0 (core-owned
  language crate and parity migration).
- **How.** Read the active handoff and L0 plan, then migrated the legacy facts into
  `crates/onspot-language/assets/catalog.json`; moved the planner into the crate; added
  `offline_readiness()`; made `onspot-app::language` a re-export; added ADR-014 and the boundary
  guard entry; rebuilt the legacy JSON in a strict parity test.
- **Result.** See state.md → "Language tracking L0" and tasks.md. All L0 gates pass, including
  `test:storage` and `test:practice`; the parity test is 21/21 with the full crate suite. Committed
  as `48caac3`; PR #2's three checks passed and it merged as `ba63d1c`.
- **Learned.** Legacy parity is a strict JSON comparison, not a spot check: the first helper
  silently passed on missing keys and array-length mismatches. `f64` values that are whole
  numbers serialize as `500.0` unless a private serializer emits `i64`; the old JSON has `500`.
- **Next.** Commit/push/open the L0 PR when asked, wait for CI, then L1 truth gates. Do not include
  the maintainer's uncommitted Plan A note or its `~` backup.

## 2026-12-01: R0 mobile restructure

- **Ask.** Continue the dual-plan orchestrator prompt; R0 step 2 approved ("Proceed with the
  move").
- **How.** `git mv` the Svelte app and Tauri shell under `drivers/mobile/`; updated SvelteKit
  `files.src`, Tauri paths/hooks, Cargo workspace, ts-rs export paths and scripts/CI; regenerated
  catalogues, coupling matrix and Android `gen`; fixed two stale gate assertions found by the
  browser checks.
- **Result.** See state.md → "R0 mobile restructure" and decisions.md → "R0 path corrections".
  All local gates and both desktop checks pass; the Android release APK built.
- **CI.** PR #1's typescript check first failed on stale golden `source` paths; regenerated the
  five fixtures (`d33c280`) and all 3 PR checks passed. PR #1 merged as `5737cca`; main's
  Architecture, Android APK, GitHub Pages and Cloudflare workflows are green (`Release` is
  tag-only).
- **Learned.** Moving the SvelteKit root one level deeper breaks every relative import that
  escaped `src/` (the dev storage fixture needed two more `../`); `files.src` avoids rewriting
  every `files.*`; Tauri hook `cwd` is relative to the Tauri dir, not the repo root; Svelte 5.57
  rejects `bind:ref={undefined}` when the child has a fallback (`$bindable(null)`), so bind
  targets start `null`.

## 2026-11-23: Ark UI everywhere, hardware designs, About restored

- **Ask.** "implement this: docs/prompts/claude_plan_ui_fix.md", then "i authorise you for all
  components, we are shifting to ark ui 100 percent", "i dont just want to replace neo but use ark
  ui as the basis for all components used in the svelte frontend". Midway: "i hate the current
  look of the buttons and components", "i wanted neumorphic components like on guitar amps, a mix of
  neumorphism and skeuomorphism", "i had handcrafed the about section, i want that back. the only
  problem that had was the github card was buggy", "remove the unslop skills file", and "keep
  showing me new designs in hardware section until i decide on one". Nothing committed.
- **How.** Baseline (pages, popups, select-zoom probe, bundle) first; the lead laid tokens; four
  agents by component type (buttons, floating, forms, disclosure) with one browser/svelte-check lock;
  the lead removed neo and verified. Tests ran against the maintainer's Vite (:5173) through a
  `socat` forward on 127.0.0.1:5199 so the seeded profiles kept their origin.
- **Result.** See state.md and decisions.md ("Ark UI for every part", "Controls as hardware",
  "About page restored"). The unslop skill copy (scratchpad only) is deleted.
- **Learned.** resvg's `stitchTiles` does not close slow noise (long streaks, broad mottle): mirror
  the tile. ImageMagick's Gray colour space is linear, so maths for a CSS blend texture must be on
  sRGB channels. Zag copies the content's z-index onto the positioner (set z-index on the content).
  `svelte-check` cannot parse `<style>` written inside a script comment.


## 2026-11-22: unslop pass

- **Ask.** "a lot of the sections in the app are sloppy. it looks like ai generated slop … i like the
  attempt cards that i made … make a new git branch for unslopping this app … use this skill
  (heydamir/unslop) … remember our brand theme … paper texture, arts and crafts diy … sticky notes …
  journal book … a study session … run sub agents over a full analysis and proper audit and then full
  unslopping it", then "you also need to unslop things behind progressive disclosure like drop down
  menus, pop up modals, expanding things". Nothing committed.
- **How.** Branch `unslop` (+ `refs/unslop/baseline`). Six read-only audit agents (shell/tokens,
  Settings ×2, History+Insights, About+Welcome, Practice) screenshotted every page and every menu,
  dialog and expander against a private :5199 dev server (`ONSPOT_VITE_CACHE_DIR`), then the lead did
  the shared system, then six implementation agents owned disjoint files, then the lead integrated
  the hand-offs and verified.
- **Result.** See state.md → "Unslop pass" and decisions.md → "Unslop pass".
- **Learned.** neo 1.2.0's `rounded` is a 32px capsule and its switch sizes from the unitless
  `--neo-line-height` (it collapsed to a sliver); neo puts a switch's `id`/`aria-label` on a hidden
  checkbox, so they go in `buttonProps`. `/tmp` is RAM here: copied browser profiles (60 MB each)
  should skip their caches. Agents editing the same tree need strict file ownership.

## 2026-11-22: fixing the phone audit (and the open Linux and general items)

- **Ask.** "you have a full list of all the problems in the mobile and linux build and in general.
  fix all of them now". Nothing committed.
- **How.** Core and bridge changes first (Rust: hyphens, migration 13, delete/rename through
  practice, Feedback titles, model names, gloss word spans), then shared UI (dropdowns, Back,
  touch rings, toggles, menus), then screens, then measured performance in a phone-sized touch
  Chrome at 4x CPU against the dev server and a production build (`sc/*.mjs` + `mobile.mjs`,
  `trace.mjs` in the session scratchpad; a production origin is seeded through Settings → Restore
  .json with the phone seed's JSON). The phone was disconnected, so it is not re-checked there.
- **Result.** bugs.md Fixed → "Android phone audit" lists every fix; several audit items were my
  own measuring mistakes or your decisions and are listed there as not bugs.
- **Learned.** The web build runs the core from `static/core-bridge/` (`bun run bridge:wasm`):
  after a Rust change it must be rebuilt or the page silently runs the old core (Feedback titles
  were blank until it was). `getAnimations()` and an animation's `playState` force a style flush.
  neo rewrites a floating element's `style` attribute, so floating-ui `size()` caps go on its
  child too. A test that calls `abandon_take` hangs unless a take holds the mic (fixed in core).

## 2026-11-21/22: Android phone audit

- **Ask.** "run the latest build on android and look out for any and all issues and bugs. be
  harsh", then "check all the features" and "make sure all the dropdown boxes and all elements
  dosnt look ugly and out of place. record list of all the issues". Paused once ("i need to use my
  phone"), resumed ("im back, you can continue"), finished. Audit only: no code changed, nothing
  committed. The phone's settings were restored afterwards (theme, scale, EQ, rotation).
- **How.** Debug APK of the working tree on the maintainer's Galaxy S24 FE over USB; raw CDP into
  the WebView with page shims (all media muted, fake getUserMedia playing a French clip), real taps
  via `adb shell input`, frame timing from rAF in the page plus `dumpsys gfxinfo`, screenrecord
  reels. The maintainer's own Groq key was used for one take and one translation.
- **Result.** Findings in `references/bugs.md` (Active → Android phone audit), tasks in
  `memory/tasks.md`. Biggest: U+2011 hyphens drawn as underscores; a deleted session lingering on
  Practice until restart; Back leaving Settings with a dropdown open; dropdowns wider than the
  screen; a 600 ms freeze opening Settings; feedback-sheet jank; ~1 GB of memory.
- **Learned.** A wait loop or `pkill -f` whose pattern appears in its own command line matches
  itself: anchor the pattern (`^node bin/cdp.mjs keep$`). The phone gets calls mid-test: check
  `dumpsys telephony.registry` before tapping. In landscape, `input tap` takes rotated screen
  coordinates (offset by the cutout inset). Settings' bottom-left button is Back, not the menu.

## 2026-11-21 (later): Linux smoothness fixes

- **Ask.** "fix all the issues", then "our codebase is now rust not typescript so dont go and try
  coding in ts". Logic went to Rust (provider error wording, Linux page recovery); the rest are
  view-only changes in the Svelte/CSS layer WebKit animates. Nothing committed.
- **How.** Chrome CPU profiles (style/layout/script split) and WebKit frame timing in a debug
  desktop build against a :5199 dev server, then a release build run inside the AppImage's own
  WebKitGTK 2.50 for an A/B with the original binary on one seeded profile.
- **Root causes found on the way:** 7,316 colour transitions per theme switch; a keyed icon fade
  forcing a whole-page restyle; per-frame `box-shadow` on moving cards; the mic level in the global
  practice store; one transition per Feedback card on every take change; Cache API rejecting
  `tauri://`; a missing `</div>` in About's hero; a dead frame selector.
- **Result.** See bugs.md (Fixed + Active) and decisions.md. The machine was swapping (20 GB) all
  afternoon, so absolute numbers are noisy; the A/B was taken in one sitting.
- **Learned.** Under automation a `prompt()` blocks the page invisibly; WebKitGTK's
  `content-visibility` does not skip style; Svelte's `fade`/`scale` read computed style at start
  (a forced restyle of whatever is dirty); a `log::warn!` in the release shell goes nowhere.

## 2026-11-21: Linux visual and smoothness audit of `v0.2.4-rust.3`

- **Ask.** Download the 0.2.4 AppImage and Flatpak, run them in a debug setting, read logs, and
  list every visual bug and glitch; goal: smooth movement everywhere, Linux first. Audit only, no
  code changed, nothing committed.
- **How.** AppImage from the release (extracted; driven by Ubuntu's matching WebKitWebDriver
  2.50.4) and the already-installed Flatpak (driven by the runtime's own WebKitWebDriver), on a
  headless `mutter` with the Intel GPU at 60 Hz, real input via xdotool, a throwaway profile seeded
  with `longTakes.json`, silent audio and a fake microphone. Recipe in `references/commands.md`.
- **Result.** 18 findings in `references/bugs.md` (Active), tasks in `memory/tasks.md`. Biggest:
  power-saver caps WebKitGTK at 30 fps (OS setting, no opt-out); a theme switch starts 7,316 CSS
  transitions (4 s freeze in the AppImage); per-frame blur/shadow on the take stack; 100–530 ms of
  work per Practice click; Cache API rejects `tauri://` so paper textures re-render per size.
- **Learned.** Xvfb reports 0 Hz and renders on the CPU, so it caps WebKit at 30 fps; useless for
  smoothness. A headless compositor's XTest triggers the remote-desktop portal unless its bus can
  start no services. Start every private bus inside the isolated environment, or portals inherit
  the real display. Never select processes by name for cleanup: `pgrep -x Xwayland` also matches
  the desktop's own Xwayland.

## 2026-11-20: word-gloss sections and the last driver leftovers

- **Scope.** The maintainer asked for the last two remaining items: driver-side leftovers (direct
  `adapters/db` view shims, usage-ledger persistence) and ~90-word word-gloss sections.
- **Leftovers were already closed by the migration.** `adapters/db/index.ts` exports only types and
  the browser SQLite engine; reminders/audio/sync/session-setup go through core commands in
  `records.ts`. The ledger already uses the `DeviceStore` port (`device.read`/`device.write` →
  `localStorage`, `onspot.usage.v1`). Added a restart test with `MemoryDevice` instead of porting
  anything new; corrected the stale state/tasks text.
- **Gloss sections.** Added `onspot-dsp::gloss` (sentence packing up to 90 words, a >180-word
  sentence windowed, `section_text`/`section_at`/`sections`), reused `word_spans` in the LLM
  adapter so tokenisation matches, added `word_index` to `GlossesRequest`, and made
  `EnrichTake::glosses` fetch/merge only the hovered section. Legacy whole-text sets are upgraded
  in place.
- **Found a real bug on the way.** The old early return ignored `with_pos`, so saved glosses never
  got POS labels; and the bridge had no `word_index` field, so the UI's hover index was silently
  dropped by serde. Both fixed.
- **Verification.** Full workspace tests/clippy/fmt green; `bun run check` 0 errors; build;
  `test:practice` extended to two 50-word sections (asserts 2 section requests, merged 100-word
  `sections`, duplicate cache hit), `test:storage`; boundaries, SPDX, catalogs, providers, endpoint
  parity, coupling, bridge types; wasm rebuilt. `docs/planning/ideas.md` was already edited by the
  maintainer and left alone.
- **Not done:** no commit (not asked); Japanese `Intl.Segmenter` vs Rust word indices remains a
  pre-existing mismatch when word glossing is enabled, recorded rather than changed.

## 2026-11-16 (later): merged to main, first CI and release runs

- Pushed over SSH (`git@github.com:khizardevelops/onspot.git`; the HTTPS remote cannot prompt
  here), fast-forwarded `main`, tagged previews. First real CI runs surfaced five issues, all fixed:
  release bundles path (`target/`), architecture CI (coupling audit on tracked files, wasm build,
  DB fixture), GitHub Pages prerender of `/about/`, and a fresh-install crash from the plugin-sql
  removal (config folder never created). A macOS Intel job failed once on corrupted `bun install`
  downloads and passed on re-run.
- Result: `v0.2.4-rust.3` pre-release with 15 installers; `main` green; live web app on the core.
- Learned: the desktop checks and phone test reused existing app data, so they could not catch a
  first-run failure; the AppImage smoke test (fresh profile) did. Keep a fresh-profile run in mind
  for any change to startup or storage.

## 2026-11-16: migration completed after an independent review

- **Review first.** Verified the agents' claims (tests/clippy/check all green) and found what they
  missed: core LLM calls uncounted and unpaced (fresh client per request), dropped temperatures/JSON
  mode/token budgets, no long-take splitting, the pacing notice gone, a local LLM server sent the
  custom provider's key, desktop opening `onspot.db` twice, `native-stt` unused, `golden:capture`
  broken, unmuted test browsers, dev harnesses in the product layout, and a **sync data-loss path**
  (the "device changed" revision was only bumped by TS writes).
- **Fixed, in three commits:** `a8ad303` (P8 as the agents left it), `71dd15c` (ledger + pacing +
  client parity, ADR-011), `8b895e3` (one database connection, core-owned revision, enrichment and
  prompt seeding in the core, `native-stt` removed, ADR-012/013), then this closeout (allowlists,
  docs, handoff). Details in `state.md` and `bugs.md`.
- **Verification:** 308 Rust tests; all four browser checks (practice now asserts the ledger); both
  desktop checks against a fresh release build; boundaries/SPDX/coupling/endpoint parity; golden
  capture reproduces every fixture.
- **Phone test (after the learner reconnected it):** Samsung SM-S721B, Android 17. The arm64 debug
  APK installs as `app.onspot.desktop.debug` (`adb install -r --user 0`; the shell cannot reach the
  phone's other user profiles). Android WebViews expose no browser-level CDP endpoint, so drive
  the page socket directly (`adb forward tcp:9333 localabstract:webview_devtools_remote_<pid>`,
  then `Runtime.evaluate` on `/json`'s `webSocketDebuggerUrl`). 24/24 checks passed, including real
  Groq calls (prompt topic, translation, glosses) with the key the debug app already stored; the
  Usage screen showed the core's LLM tokens and Groq's live headers. Observation: the connection
  test returns an empty reply with GPT-OSS at its 16-token budget (reasoning uses it up); the TS
  client had the same budget, so this is unchanged behaviour, and the UI already says "Connected,
  but the model returned an empty reply."
- **Disk:** `/mnt/data` filled to 100% once (target/ grew to 44 GB). Cleared `target/debug`
  (regenerable); the Android cache lives in `/mnt/data/not_synced/dev-cache/onspot-target`.
- **Maintainer's decision kept:** legacy TS is archived under `deprecated/`, never deleted.

## 2026-11-16: P8 acceptance gates actually closed

- **Audit against `09-phase-8-cli-cutover.md`.** The 2026-11-15 pass was "structurally green" but
  four acceptance boxes were still unticked. This session closed the two that could be closed on
  this host and documented the rest with evidence.
- **Cross-driver golden test (gate 1).** `drivers/cli/tests/cross_driver_endpoint.rs` builds the
  endpoint the GUI practice path would send and the endpoint `onspot_cli::evaluation::build_request`
  sends, from the same `AppSettings`: groq Automatic, custom local server, and ja/fa (the
  less-resourced language must decide). Also pins the wire key set (`baseUrl/fallbackModels/model/
  provider`). To make the GUI side real, the CLI's `build_request` no longer carries its own
  base-URL/Automatic-model duplication; it calls `providers::resolve_endpoint`. `EndpointSettings`
  now takes the target and instruction language ids and computes the level, so GUI and CLI cannot
  differ on "high vs medium".
- **Fresh-clone bug found and fixed (gate 4).** `crates/adapters/repo-sql/tests/fixtures/
  onspot-v0.2.4.sqlite` is gitignored (`*.sqlite`) but the migration/snapshot/repository tests
  hard-require it. A clean `git clone` therefore failed `cargo test` with `fixture copy: No such
  file`. Fix: `tests/fixtures/ensure.rs` (included by the three test binaries) rebuilds the binary
  from the tracked `v9.sql` with rusqlite, using a lock file + atomic rename so parallel test
  binaries do not race; `rusqlite` is now a dev-dependency of the adapter. `scripts/make-fixture.sh` is
  not needed manually. Verified: logical `.dump` of the rebuilt file matches `sqlite3 < v9.sql`
  byte-for-content, and a clean clone with no `.sqlite` passes all four repo-sql binaries.
- **Android actually built and run (gate 4).** Installed rustup + `aarch64`/`x86_64` Android
  targets locally (distro rustc could not add them), used the machine's JDK 21 and NDK 28.2,
  built the **x86_64 debug APK** and installed it on the `dev_api36` emulator. The activity
  resumed, WebView devtools showed `http://tauri.localhost/welcome/` "Set up onspot", and the DOM
  had 16 stylesheets / 9 buttons — the real Svelte UI, not a blank or error page. (arm64 release
  APK left to CI: same pipeline, no local arm64 device.)
- **Desktop installer built and smoked (gate 4).** Release build produced `.deb` (32M) and
  `.rpm` (32M) plus a 42M binary; the binary launches under Xvfb and stays running (only a benign
  GTK titlebar warning). **AppImage did not build locally**: `linuxdeploy` fails on CachyOS/Arch;
  `.github/workflows/release.yml` builds it on Ubuntu, so this is a host limitation, not a
  regression — recorded rather than papered over.
- **Fresh-clone checks.** `bun install --frozen-lockfile` and `bun run build` succeed in a
  clean clone. Full `cargo test --workspace` in the clone compiled every crate and then hit the
  112 GB filesystem limit at the final link (35 GB debug target); the repo-tree run is the
  evidence there: **281 passed, 0 failed**.
- **Version left alone.** I bumped to 0.2.5 and drafted `docs/releases/v0.2.5.md`, then the
  maintainer said they do the version by hand. Both are reverted; `package.json`,
  `tauri.conf.json` and `src-tauri/Cargo.toml` are 0.2.4 again and no release-notes file is
  staged. No tag was pushed.
- **Gates 3/5 (boundaries, release) remain as before:** TS rules error-level and green, Rust
  boundary green, coupling `--check` current (308 files) with the P0-vs-final table in
  `coupling-matrix.md`; the UI is not yet wired to the Rust endpoint resolver because the web
  driver needs the BYOK key synchronously — `stores/llm.ts` is documented as the permanent
  `SecretStore` adapter and the cross-driver test pins its rule to Rust (see `decisions.md`).
- **Not verified here:** Windows/macOS runtime, real arm64 phone, live Groq/DeepSeek keys,
  real Google Drive, AppImage locally. No secrets were read or written; `.mntsyncd/` untouched.
- **Commit:** not made (the maintainer did not ask). Working tree on
  `refactor/hex-arch-p0` at `9a08523` + these uncommitted changes.

## 2026-11-16: live Groq, arm64 APK, endpoint parity

- **Endpoint policy is now one rule with two callers and a shared golden.**
  `providers::resolve_endpoint` takes the target/instruction language ids and computes the
  Automatic-model level itself (it used to trust a precomputed level, which hid a GUI/CLI
  divergence). `stores/llm.ts` now delegates URL/model choice to
  `providers.ts::resolveLlmEndpointPolicy` and only adds the BYOK key. New
  `scripts/check-endpoint-parity.mjs` (`bun run endpoint:capture|check`) writes/replays
  `crates/onspot-app/tests/fixtures/request-endpoints.json`; the Rust test `endpoint_fixture`
  replays the same cases through `resolve_endpoint`. It immediately caught a real bug: the
  hand-rolled TS copy read `llmModel` for the custom provider instead of `customModel`, so the
  web driver and the core disagreed on the custom endpoint. Fixed; both sides now pass on all six
  cases (groq Automatic, fa instruction, pinned model, deepseek, custom, local server). The check
  is in `architecture.yml`.
- **Live Groq verified (real key, never logged or committed).** `onspot-cli evaluate` on
  "Bonjour je vais au marche ce matin" hit `openai/gpt-oss-120b`, HTTP 200, and the Rust parser
  returned a valid `EvaluationResult`. The exact prompt-topic body the Rust core renders was
  posted to Groq (`200`, finish `stop`, content), and the Rust `parse_prompt_topic` /
  `validate_prompt_topic` accepted the model's reply as a `GeneratedPrompt`. Both live checks ran
  from throwaway test files that were deleted afterward, so CI never calls the network.
- **Android arm64 release APK built:** `--apk --target aarch64`, 52 MB, arm64-v8a only,
  `zipalign -c` passes delim, signed with the release keystore (APK Signature Scheme v2 finalize,
  `CN=onspot`). This is the artifact `android.yml` publishes. The x86_64 debug APK was already
  installed and rendered the Svelte UI in the `dev_api36` emulator.
- **AppImage left to CI** (decided with the maintainer). Local bundling fails because linuxdeploy's
  GTK plugin resolves `/usr/lib/openshot/libgobject-2.0.so.0` (an unrelated app's copy) and that
  needs `libffi.so.7`; this host has `libffi.so.8`. It is a CachyOS filesystem collision, not a
  packaging defect — `release.yml` builds the AppImage on Ubuntu. `.deb` and `.rpm` build and the
  release binary runs under Xvfb here.
- **Google Drive left to the user** (decided): the in-memory WebDAV round-trip already proves the
  sync protocol; a real Drive test needs an OAuth client + account and stays out of CI.
- **Verified after these changes:** workspace fmt/clippy/test **282 passed**, `check` 0 errors,
  `build`, `bridge:wasm`, `test:practice`, `test:storage`, boundaries, SPDX 423, catalog/provider
  and the new `endpoint:check`, coupling current. No key, token or account id is in the tree.

## 2026-11-15: Rust/TS parity follow-up

- **Prompt generation moved into Rust.** Added `llm-openai::prompt_topic` and a `PromptSource`
  implementation in the bridge over the LLM adapter, so evaluation and prompt writing share the
  same transport, pacing, JSON repair and cancellation. The core renders/validates the title and
  task, caps title/text/word length, checks the instruction language's scripts from the exported
  language catalog, and refuses recent topics. Host `prompt.write` and the unused
  `evaluation.evaluate` case are gone. `PracticeConfig.llmConfigured` (driver-computed)
  stops a doomed request when no key is configured and still falls back to catalogue prompts.
- **Language catalog carries `scripts`** (fr Latin, ja Han/Hiragana/Katakana, fa Arabic, ...), so
  `couldBeWrittenIn` is now Rust (`onspot-dsp::text_language`) with tests for wrong scripts,
  Urdu-only letters, Ukrainian/Russian markers and kana-free Japanese.
- **Legacy JSON import moved into Rust.** `onspot-app::legacy_import` is a merge-only port of
  `importLegacyJsonBackup`, invoked as `restore.legacy_json`; it keeps unrelated rows, imports
  sessions/prompts/attempts/corrections/recordings and `onspot.setting.*`, skips orphans and bad
  enums, and accepts sessions without setup. Tests cover the merge counts/flags and a
  foreign/unreadable file. The TS function now reads the file, calls the command, and only
  reloads settings when one was imported. A bridge-level dispatch test also proves
  `restore.legacy_json` reaches the repositories through the real command table.
- **Dead TS archived:** `evaluate.ts`, `prompt.ts`, `languageGuidance.ts`, `promptTopic.ts` are
  under mirrored `deprecated/`; `capture-golden.mjs` imports them from there so fixture
  regeneration still works. `jsonRepair.ts`/`pacing.ts` stay live because `client.ts` still uses
  them for model listing and the connection test.
- **Prompt-submission outbox moved.** `onspot-app::prompt_submissions` owns the batch size (20),
  oldest-first due order, the 30 s → 1 h exponential backoff and the `{consent, prompts}` wire body;
  bridge `prompts.flush_submissions` runs it over `RecordsStore` + `HttpClient` + `Clock`.
  `practice/promptSubmissions.ts` now only decides *when* to ask (start, online, visible) and maps
  the result count, keeping consent/connection checks driver-side.
- **Session setup moved.** `onspot-app::session_setup` ports `setup_from_settings`,
  `same_setup`, `parse_session_setup` (language/pace validation), `usable_setup` (voice repair,
  cloud-only read-back) and `infer_session_setup` (voice language, script guesses, translation
  language). Bridge `sessions.infer_setup` / `sessions.parse_setup` / `sessions.usable_setup`.
  `inferSessionSetup` is now async in the TS store; `languages/textLanguage.ts` is archived, so
  `couldBeWrittenIn` exists only in Rust.
- **LLM endpoint policy now exists in Rust too.** `providers::resolve_endpoint` / `models_for` /
  `is_configured` / `provider_id_for` own Automatic-model choice, local-server mode and the
  cloud-key gate (`EndpointSettings` + `ResolvedEndpoint`), with tests. Not yet wired into the UI:
  `stores/llm.ts` still resolves synchronously from the settings view + secret store, and the key
  never crosses into the core. The CLI now calls it; the web driver keeps its synchronous copy only for the BYOK key (see the 2026-11-16 entry).
- **P5 completion:** added `the_fixture_translations_and_glosses_interoperate_with_the_core`
  to repo-sql tests: reads `a-1`'s stored v3 English translation, sees null glosses, rewrites
  glosses through the core store, and checks the persisted JSON shape.
- **Verified:** check 0 errors/9 warnings; build; `test:storage`, `test:practice`, `test:sync`,
  `test:portability`; boundaries; SPDX 418; catalogs/providers; coupling 307 files current;
  workspace fmt/clippy/test (277 passing); bridge types 53; wasm rebuilt. Practice initially caught
  a real regression: with no key the core still asked Groq and the check saw a 401, fixed by
  `llmConfigured` plus catalogue fallback.
- **Left:** direct `adapters/db` view shims and the device-local usage ledger *persistence* remain
  (documented as storage adapters); packaging and commit still open.

## 2026-11-15: P8 closeout verification

- **Sync pruning finished:** `SyncProvider` now only carries `id`/`label`/`getAccount`/`connect`/
  `disconnect`; WebDAV and Drive are account providers, while whole-database transfer stays in
  Rust `sync.now`. Removed `getRemote`/`download`/`upload` from the interface and confirmed the
  live `sync/http.ts` is only the OAuth host transport.
- **Archive cleanup:** archived the pre-edit `utils/export.ts` (449 lines, including the removed
  Tauri wrappers) at `deprecated/src/lib/utils/export.ts` so no TypeScript was deleted outright.
  `sessionTranscript.ts` uses `platform/saveDocument.ts`; dead sync decisions stay removed.
- **Docs:** refreshed handoff `commands.md` (toggle references removed, CLI driver section added)
  and corrected `state.md`/`tasks.md` to the actual remaining work.
- **Verified:** svelte-check 0 errors/9 warnings, production build, storage/practice/sync/
  portability browser checks, boundaries, SPDX 412, catalog/provider checks, coupling regenerated
  and current, and offline workspace fmt/clippy/test.
- **Left:** final packaging gates (fresh clone, desktop installer, Android APK, release tag) and
  the P8 commit. Android/live-key/Drive/device smokes are still blocked; P5 gloss fixture remains.

## 2026-11-14: P0-P7 audit before P8

- **Verdict:** P0-P7 are behaviourally green, but P7 is not fully closed against its own deferred
  promises. Do not start P8 cutover yet.
- **Found:** `c11ca8c` shipped a stale coupling matrix (`--check` failed); regenerated it, so the
  architecture job is green again. ADR-008's typed `AppSettings` defaults/merge/normalise still
  live in `stores/settings.ts` (520 lines) and ADR-010's provider/model catalog + automatic-model
  policy still live in `adapters/llm/providers.ts` (167 lines). P8 deletes both. P5's phrase task
  was stale; its real gap is a legacy-written gloss/translation fixture assertion. Gloss job
  coalescing is still driver-side in `stores/practice.ts` (unrecorded deviation, behaviour fine).
- **Docs fixed:** PORTS.md statuses for HttpClient/OAuthBroker/BlobStore/NotificationScheduler/
  Settings and the provider-catalog note; BRIDGE.md command names (`usage.snapshot`,
  `insights.build`, `sync.connect/account/disconnect/now`), `usage_warning` implemented, removed
  the nonexistent `sync_changed` row and duplicate `error` row.
- **Verified now:** `test:storage`, `test:sync`, `check` (0 errors), boundaries (0 warnings), SPDX
  (383), catalog, typegen (no diff), coupling `--check`. Earlier session already ran workspace
  tests/clippy/fmt and all P7 desktop/browser smokes.
- **Blocked:** Android (SDK/NDK present, no rustup Android targets), live keys, real downloads,
  Drive, physical devices.

## 2026-11-14: P7 desktop sync smoke unblocked; driver host centralized

- **Real bug found and fixed:** `getCoreClient` did not install the driver host. Only
  `stores/practice.ts` wired `createCoreHost` and answered `host_request`, so sync, database
  export/restore and language downloads hung on any screen that had not booted Practice (for
  example a fresh install opening Settings → Sync). `core-client/client.ts` now creates one host
  per core client, subscribes to `host_request`, replies through `core.host_reply`, and exports
  `getCoreHost()`; the practice store uses that shared host instead of installing its own.
- **Desktop boot:** the Tauri/Android layout now boots `getCoreClient()` at startup (web stays
  lazy), so the host answers before the first feature screen and raw bridge use.
- **Desktop smoke:** `bun run test:sync:desktop` now passes. Fixed the script's `mkdtempSync`
  misuse (it created random dirs instead of `config`/`data`/`cache`), the missing
  `config/app.onspot.desktop` directory (the app panicked opening `onspot.db`), the driver flag
  form (`--port=` not `--port N`), the W3C script timeout, `core.ping`'s `appVersion` field, error
  serialization, and the foreign-remote message match. It also waits for the first app screen so
  settings hydration (and the host install) has finished. Result: connect, native export, upload,
  no-op, conflict, rusqlite restore, foreign remote refused.
- **Portability/first-run check:** new `bun run test:portability` writes a session, exports
  through `export.database` (captured browser download), closes the context (a real wipe), and
  restores in a fresh context through `restore.pick`/`restore.confirm` (file chooser), then reads
  history and session Markdown back through the core. It also skips the fresh-database setup guide
  and proves the redirect stops, and makes a reminder due and proves a system notification is
  constructed.
- **Diverged conflict:** `test:sync` now writes a local session after the untouched upload and
  rewrites the remote, so both sides changed; the explicit download discards the local edit.
- **Desktop Restore button fixed:** the default Tauri capability granted `dialog:allow-save` but
  not `dialog:allow-open`, so the restore picker was rejected and the button appeared dead. Added
  `dialog:allow-open`; the dialog's dynamic scope then satisfies `fs:allow-read-file` for the
  chosen path. New `bun run test:portability:desktop` drives the release app under Xvfb, clicks the
  real Settings → Data buttons, answers the GTK Save/Open dialogs with xdotool (a bare Xvfb has no
  WM, so `windowfocus` is required, not `windowactivate`), confirms the replace, and proves a
  setting written before export and changed before restore comes back.
- **Asset-level language planning:** `voiceAssets`/`voiceModelUrl` moved into
  `languages/voices.ts` (`assets.ts` deleted), the exported catalog now carries each voice's asset
  list, and `plan_language_data` sums it, counts shared URLs once (Supertonic model, Japanese
  dictionary) and keeps `transfer` distinct from `storage` for the compressed Japanese G2P. Added
  `catalog:export`/`catalog:check` so the checked-in JSON cannot drift from the TypeScript
  registry. Rebuilt the wasm bridge and the desktop binary for the catalog change.
- **Planner partial-cache parity:** `LanguagePlanInput` now takes `cachedAssets` (the URLs the
  driver's cache check found); `missing_assets` skips cached URLs as well as URLs an earlier part
  already counted. The driver passes them from `voiceCacheState`, so switching to a shared-model
  Supertonic style no longer re-prices a model that is already on disk. Rust unit test added;
  regenerated bindings/wasm and rebuilt the desktop binary.
- **Committed:** P7 is `c11ca8c` (`P7: port export, sync and language-data features to the core`).
- **Verified:** `bun run test:sync`, `bun run test:sync:desktop`, `bun run test:portability`,
  `bun run test:portability:desktop`, `bun run test:practice`, `bun run test:storage`,
  `cargo test --workspace`, clippy `-D warnings`, `cargo fmt --check`, svelte-check 0 errors,
  `bun run build`, `bun run bridge:types`, `bun run catalog:check`, boundaries, SPDX.
- **Not done:** the Drive smoke (needs real Google credentials; explicitly skipped). The desktop
  checks rebuild the release binary, so run `bunx tauri build --no-bundle` after frontend,
  capability or Rust changes.

## 2026-11-13: P7 sync adapters, bridge and browser smoke

- **Built:** `onspot-ports::sync` (`RemoteSnapshot`, `SyncAccount`, `SyncProvider` native/wasm,
  `OAuthBroker`, `SyncStore`); binary `HttpClient::send_bytes`; `onspot-app::sync::run_sync`;
  full `sync-webdav` and `sync-drive` adapters; bridge `sync.connect/account/disconnect/now` with
  `http.sync`, `oauth.*` host shims and a `RecordsStore`-backed `SyncStore`; TS
  `core-client/sync.ts` commands; `syncNow` plus WebDAV/Drive connect/disconnect branch on
  `useCore('sync')`.
- **Goldens:** `crates/onspot-app/tests/golden/syncDecisions.json` (9 synthetic snapshot pairs,
  including both explicit choices) read by `tests/sync_golden.rs`.
- **Smoke:** new `bun run test:sync` starts an in-memory WebDAV server with CORS, boots the wasm
  bridge in Chrome and drives the app's own service: connect, upload, no-op, touched remote →
  needs-choice, explicit download restores, corrupt remote rejected with the database intact.
  Rebuilt `static/core-bridge` first (wasm-bindgen 0.2.130 present).
- **Verified:** `cargo test --workspace`, clippy on the touched crates, `cargo fmt`, svelte-check 0
  errors, production build, boundaries, SPDX, and the new sync browser check.
- **Not run:** desktop WebDAV round-trip and the manual export/restore/reminder/onboarding
  walks (no display here); Drive smoke (no Google credentials). P7 source changes are uncommitted.

## 2026-11-12 (latest): P7 whole-database backup/restore

- **Built:** `FileSystemSink` + `DatabaseFile` ports; `onspot-app::portability` export/restore
  use cases with format checks and a staged two-step restore; bridge `export.database` and
  `restore.pick/confirm/cancel` over base64 host calls; native rusqlite `VACUUM INTO` export and
  online-backup import with migration; Svelte Data settings switched to the core path.
- **Fixed/verified:** 8 portability tests (secrets boundary, foreign files, staging), 3 snapshot
  tests including the v0.2.4 schema-9 fixture restoring to schema 12 and a core-to-core round
  trip, workspace tests/clippy, svelte-check 0 errors, production build, boundaries, SPDX.
- **Wasm fixed:** the distro Rust has no wasm target and no rustup, but `rust-src` is installed;
  `scripts/bridge-wasm.sh` now falls back to `RUSTC_BOOTSTRAP=1 ... -Z build-std=std,panic_abort`.
  Downloaded the matching prebuilt `wasm-bindgen` 0.2.130 CLI and rebuilt `static/core-bridge`.
- **Browser gates:** `bun run test:storage` and `bun run test:practice` pass against the new wasm.
- **Language data:** added `LanguageDataInstaller`, the core `RunLanguageDownload` sequence and
  the `download_progress` event; the driver fetches through `language.download_stt/voice` and
  reports via `language.download_progress`, Cancel through `language.cancel`. The store now takes
  pending/readiness from `language.plan`, and byte fields are `u32` to avoid JS `bigint`.
- **Not done:** browser/desktop export-restore manual smokes (the native snapshot tests cover the
  format path); WebDAV/Drive ports and the Sync UI rewire.
- **Disk:** removed stale `src-tauri/target` (14 GB) and `target/debug/incremental` after
  `/mnt/data` hit 100%.

## 2026-11-12: P7 foundations

- **Built:** core session Markdown export + bridge/UI route; backup guards; sync policy +
  `sync.decide`; language catalog and prompt catalogue as checked-in JSON + Rust lookup/seeding;
  pure reminder/onboarding helpers and the core reminder route.
- **Fixed:** chrono `wasmbind` for wasm clocks; the export command hung without it. Rebuilt wasm.
- **Verified:** workspace tests/clippy, svelte-check 0 errors, build, boundaries, SPDX, and
  `test:practice` (export + sync commands on the persisted take).
- **Not done:** whole-database export/restore API/FileSystemSink, sync adapters/conflict smoke,
  language planner/download events, core reminder/onboarding wiring, UI section rewires, desktop
  and export/restore manual smokes.
- **Disk:** removed 6.5 GB incremental build after `/mnt/data` hit 100%.



## 2026-11-14: P7 closeout — typed settings and provider catalog

- **Built:** `onspot-app::settings` (`AppSettings`, `VoiceTuning`, defaults/merge/normalise,
  Automatic-model migration, `load_document`/`patch_document`) and `onspot-app::providers`
  (catalog + policy over generated `assets/providers.json`); bridge `settings.load`/`settings.patch`;
  TS store delegates under `useCore('settings')`; generated ts-rs types; provider export/check
  scripts + CI step; compile-time store/core document coverage guard.
- **Verified:** `cargo test --workspace` (108 app tests), clippy `-D warnings`, `cargo fmt --check`,
  svelte-check 0 errors/9 warnings, `test:storage` (now includes load/patch round trip),
  `test:practice`, `test:sync`, `test:portability`, boundaries, SPDX (385), catalog/providers checks,
  coupling `--check`, wasm rebuild.
- **Not done:** commit; P5 gloss fixture assertion; Android/live-key/Drive/device smokes. P8 can
  start once the user confirms the closeout.

## 2026-11-14: P8 cutover — CLI, practice/settings collapse, boundary rules

- **CLI:** `drivers/cli` is complete for the phase's command set with 7 integration tests. It uses a
  manual parser (crates.io is unreachable and `clap`/`tracing-subscriber` are not cached), `libc`
  SIGINT → global `CancelToken`, env then keyfile secrets, and `reqwest::blocking` over rustls.
- **Cutover:** removed `VITE_CORE_BACKEND`; `stores/practice.ts` now always runs the core and lost
  its legacy recorder/transcriber/evaluator/prompt/persistence bodies (~900 lines removed).
  `stores/settings.ts` no longer has the `coreStorageBroken` fallback or legacy defaults/merge/
  normalisation; `initSettings()` is one `settings.load`, writes are one `settings.patch`.
  Pre-cutover TS is under `deprecated/` (mirrored paths, SPDX kept).
- **Boundaries:** `scripts/check-boundaries.mjs` now rejects live imports of `deprecated/`, limits
  `svelte/store` to view-state stores/host shims, and limits `@tauri-apps/*`/`plugin:speech` to the
  transport/platform/adapter shims. Error-level and green.
- **Archived after the collapse:** `adapters/llm/translate.ts`, `glossary.ts`, `translationPrompt.ts`
  and `lib/insights.ts` moved to `deprecated/`; pure gloss-intent helpers live in
  `components/transcriptGlosses.ts`; `/insights/` uses generated core types and `bigint` counts.
- **Verified:** `bun run check` 0 errors/9 warnings; `bun run build`; `test:storage`, `test:practice`,
  `test:sync`, `test:portability`; `lint:boundaries`; `spdx:check` (410 files); coupling `--check`.
  Rust CLI/workspace gates had passed earlier in the phase.
- **Not done:** remaining dead-TS audit/archive (`adapters/db` business methods still used by
  export/reminders/prompt submissions/read-back, `adapters/sync` send logic,
  `usage/ledger` + `usage/coreMonitor` host accounting, `utils/export.ts` legacy JSON import,
  `sessionTranscript.ts` Tauri save shim), fresh-clone/desktop/Android gates, release tag reused
  commit. P5 gloss fixture, live-key/Drive/device smokes still unavailable.
