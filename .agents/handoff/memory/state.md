# State

## R7 Rune looks like the Svelte UI: the session tab (2026-12-03, branch `r7/rune-svelte-look`)

- **Desk kit.** `desk/`: palette (every app.css token, exam accent), relief.css shadows, embedded
  fonts (Inter, Source Serif 4, Caveat, Courier Prime, JetBrains Mono, Noto Naskh), Lucide icons
  at stroke 1.75 (`lucide-icons.mjs`), washi tape, controls (`Key` = Svelte `Button`). Paper is
  baked from the Svelte Paper Shaders params, now shared in `drivers/mobile/app/lib/paper/`
  (`paperParams.ts`, `paperRender.ts`); `desk-assets.sh` → `paper-textures.mjs` regenerates
  `driver/assets/paper/*.webp`. `paper::install` + `set_window` let any view lay the window-sized
  card-stock grain (`key_grain`) under a surface, as `--paper-key-size` does.
- **Session screen.** `views/session/`: `card_stack.rs` (cardStack.ts port: sticky tilted deck on
  `Live` values, snap after a 120 ms settle, timed glides, `jump_to`, drop-in for a new take,
  first-take arrival; resting picks the active attempt through `practice.set_active_attempt`),
  `attempt_card.rs` + `attempt/`, `feedback/`, `timeline.rs`, `bar*`, `stage.rs`. Phones
  (≤640 px) get flat full-width cards, the bar at the bottom, Feedback as a sheet.
- **Scenes.** `practice-session` renders the Rust port of `sampleSession.ts`; snapshot scenes set
  `state.still` so setup waits for the paper. `host/fakes.rs` `SPOKEN` holds a real mistake.
- **Not yet in the Svelte look.** History, Insights, Settings, About, Welcome (they sit under the
  new header in the old Rune style). Gaps listed in tasks.md R7.

## R5 data parity, interface scale, docs (2026-12-03, branch `r5/rune-web`)

- **Your data.** `data/backup.rs`: the window asks for the file first (Rune's native dialog,
  `native-file-dialog` feature on non-wasm only) and sends the path with the request; the host's
  `ChosenFile` answers the core's `fs.save`/`fs.pick` (`host/files.rs`, written through a
  `.partial` file). The web passes no path and the page's pickers answer. Restore is staged and
  confirmed; success calls `reload_replaced_database()`.
- **Cloud sync.** `data/sync.rs` + `views/sync.rs` follow `SyncSection.svelte`. The core's
  `sync.account` treats a filled-in WebDAV folder + username as connected; `sync.connect` proves it.
  Native: `http.sync` over ureq (`allow_non_standard_methods`, no 10 MB body cap), Google
  installed-app loopback with PKCE (`host/google.rs`; refresh token + label in keychain slots
  `google-drive`/`google-drive-account`), WebDAV login in `webdav-username`/`webdav-password`
  (filled into the target by the worker). The client id is compile-time
  (`ONSPOT_GOOGLE_CLIENT_ID_DESKTOP` or `VITE_GOOGLE_CLIENT_ID_DESKTOP`); no repo variable is set,
  so Drive is not offered on desktop builds yet. Web: `onspotSyncLogin` adds the stored login; the
  Svelte host answers `http.sync`/`oauth.*`.
- **Interface scale.** `device.rs` (`DevicePrefs`, `PrefsHome::{Memory, File, Browser}`) and
  `views/interface_scale.rs`; `view` calls `cx.zoom` every run. Rune's `--crop KEY` ignores the
  zoom, so the `settings-scale` snapshot is the plain window.
- **Checks.** 94 driver tests (two-device WebDAV sync over `FakeWebdav`, refused login, export →
  restore, interface scale). `snapshots.sh` renders bottom-of-Settings scenes in a 960x4200 window
  cropped to their section. `rune-checks.yml` runs on PRs. `test:rune-web` also checks the stored
  scale reaches Rune and `/rune/` is not CSS-zoomed.

## R5 Rune web driver (2026-12-02, branch `r5/rune-web`)

- **Wasm shell builds.** `model.rs` now owns the portable `Request`/`Reply`/`CoreError`/`Snapshot`/
  `HistoryEntry`/`OfflineBadge`/`LanguageDownloadOutcome` and the `CoreLink` trait; `core_host`
  re-exports them and `CoreClient` implements it. `core_host`, `host` and `speech` are native-only,
  and their crates are target-gated. `src/web.rs` exports the wasm `start`; `drivers/rune/web-build.sh`
  drives Rune's `web-build.sh` with the build-std shim for this host.
- **Web `CoreLink`.** `web.rs` boots `init_core_wasm`, calls `dispatch_wasm` for settings, history,
  insights, readiness and language planning, and forwards core events into the same `Reply` queue.
  The page supplies `globalThis.onspotSqlHost` (reusing the Svelte `sqlHost.ts`); without it the
  core's storage answers `bridge.unavailable`.
- **Web route and check.** `routes/rune/+page.svelte` supplies `globalThis.onspotSqlHost` from the
  existing `createCoreSqlHost` and loads `/rune/app.js`; `bun run rune:web` copies the wasm shell
  into `static/rune/`, and `bun run test:rune-web` proves Rune renders its canvas in headless
  Chrome.
- **Web host.** `web.rs` answers `HostRequest` events through `globalThis.onspotHostHandle`, which
  the Svelte `createCoreHost` supplies (capture, STT, HTTP, files, device, OAuth, language
  downloads). Key status/save use the Svelte secret store; practice configure/start and language
  downloads now work through the same `PracticeConfig`.
- **Web read-back.** `Request::Speak`, `StopSpeaking` and `PlayRecording` call the Svelte speech
  service through `onspotSpeakText`/`onspotStopAudio`/`onspotPlayRecording`, so the browser
  Supertonic/ElevenLabs path is reused.
- **One core per page (2026-12-03).** `lib/rune/bindings.ts` (`installRuneBindings`) adopts a
  `CoreClient` over the shell's `rune_dispatch` as the page's core client (`adoptCoreClient` in
  `core-client/client.ts`) *before* any Svelte store loads, then installs the `onspot*` globals.
  Before this, `/rune/` booted a second Svelte core over the same OPFS database (languageData's
  import-time settings subscription, read-back's speech cache, stored recordings, usage records).
  Commands wait for `onspotCoreReady`; `web.rs` forwards every core event to `onspotCoreEvent`, and
  the Svelte settings store reloads on `settings_changed`, so web capture/STT and read-back follow
  the learner's Rune settings (they used the defaults before).
- **Keys and usage.** The page returns key hashes (`onspotKeyIds`, `keyIdOf`) and whether a slot
  holds a key; web practice configure uses them (`practice_config::EndpointKey`), and
  `onspotReadAccount` runs the ElevenLabs/DeepSeek probes, so the web usage monitor is complete.
  Native now uses the core's `onspot_app::key_id` (its own copy filed keyless calls under `none`,
  the core and Svelte under `no-key`).
- **Settings follow-through.** `State::follow_settings(previous)` re-derives the language-data check
  (the Svelte store's six choices), usage and the offline badge from whatever changed — for Settings
  edits and for the core's stored copy arriving (the web shell boots on defaults). Native had the
  same gap: switching STT/TTS mode never re-planned the data. A failing settings read is retried
  once, not in a loop.
- **PWA/fallback.** `/rune/` runs inside the existing PWA: shell files are kept out of the precache
  but cached on first use, so it opens offline after one visit; the layout registers the worker on
  `/rune/` too. `rune-web.sh` drops the shell's standalone `index.html` (it shadowed the SvelteKit
  route on a static host). The Svelte app at `/` stays the no-WebGPU fallback; Rune itself also
  draws on the CPU without WebGPU.
- **Browser checks.** `bun run test:rune-web` (dev server, fresh profile): one core, no failed shell
  command, a mocked DeepSeek balance in Settings, and a full take through Rune's controls (Space,
  Chrome's fake mic, cloud STT, Groq mocked and key-checked, other outside requests refused).
  `RUNE_CHECK_WEBGPU=1` runs it on the GPU (WebGPU over Vulkan) and passes on this host's Intel GPU.
  `bun run test:rune-pwa` (production build via `vite preview`): worker registered on a first
  `/rune/` visit, installable per Chrome, offline open with the prompt loaded.

## R4 practice loop on Rune, slice 2 (merged as `dad9342`, 2026-12-02)

- **Language data downloads.** The bridge's `language.plan` is wired through the worker
  (`LanguagePlanInput`); the host answers `language.download_stt`, `language.download_voice` and
  `language.cancel` from `speech/language_data.rs` (`Disk` cache in the real app, `Network` fetcher,
  `MissingCache`/`InstantFetch` in tests). Progress folds into one `download_progress` event. Settings
  has an On this device row with size, progress, Cancel and Download; Practice holds Start
  until the required parts are installed and shows the download sheet. Explanation voices are
  not downloaded (`explanation_voice: false`), as in Svelte.
- **History actions.** Each History card now has Open, Rename and Delete. Rename edits the title
  inline and stores it through `practice.rename_session`; Delete asks inline, then calls
  `practice.delete_session` (its takes go with it). Both fold the core's `history_changed` reload.
- **Voice picker and playback.** Settings lists only Supertonic voices, which the native engine can
  speak; a Piper voice in the database reads with the language's Supertonic voice and says so (see
  the R1 decision). Takes gained Hear it, which plays the stored recording through the shared rodio
  player.
- **Usage monitor.** `core_host/usage.rs` builds the core's `UsageInput` (the chosen providers and
  models, key ids, local counts, settings) and probes the ElevenLabs subscription and DeepSeek
  balance with the stored keys through the configured `HttpClient`. `views/usage.rs` renders the
  Settings section (services, meters/gauge, estimate and warnings) and Practice's pre-take notice.
  It refreshes on boot, when Settings opens, on usage-setting changes, after a key save and on
  `usage_changed`.
- **Cloud read-back.** `host/tts.rs` routes `EngineMode::Cloud` to ElevenLabs
  (`mp3_44100_128`, `xi-api-key`) or an OpenAI-compatible `/audio/speech` endpoint (Bearer only when
  the server is OpenAI; WAV on a format refusal), mapped to rodio-decodable MP3/WAV. The host keeps
  the latest `AppSettings` (the worker updates it on Configure/Start/LoadUsage), so provider, model, voice
  and base URL stay driver-side, never in the core (I3). Both successful cloud transcriptions and
  syntheses are recorded in the core's usage ledger (audio seconds / UTF-16 characters, key id,
  host, headers) exactly as the Svelte adapters do.
- **Settings rows.** Processing now shows the cloud Provider segmented control, ElevenLabs
  Model/Voice id, or OpenAI Base URL/Model/Voice; typed fields commit on blur/Enter. Scenes
  `settings-cloud` and `settings-cloud-openai` snapshot these, and the usage section's fixture is
  applied.
- **Desktop installers.** `packaging/` holds native packaging per OS: Linux `.deb` (binary and the
  sherpa/onnxruntime shared libraries under `/usr/lib/onspot-rune`, `/usr/bin` symlink) and
  `.AppImage`; macOS ad-hoc-signed `.app` + `.dmg` with microphone usage text; Windows portable
  `.zip` + NSIS `-setup.exe` when `makensis` is present. Names are `onspot-rune_*` so they coexist with
  the Svelte-Tauri assets; the app id and DB path stay `app.onspot.desktop`. The manual
  `.github/workflows/rune-desktop.yml` builds them on all three OSes and uploads Actions artifacts;
  it does **not** publish or touch `release.yml` (maintainer gate).
- **Both versions stay available.** The maintainer chose side-by-side shipping (2026-12-02):
  desktop is the Rune driver, mobile remains the Svelte/Tauri APK, and the web build remains the
  no-WebGPU fallback. R6 may retire only the Svelte *desktop* installers; it does not retire mobile
  or web.
- **CI stays on GitHub-hosted runners.** Blacksmith is organization-only and this repo is on a
  personal account, so the variable-driven hybrid was removed. `rune-desktop.yml` now caches the
  Cargo target and the sherpa-onnx prebuilt folder separately, and repairs a partial prebuilt
  restore before building. Its macOS/Windows checks no longer launch the GUI headlessly.
- **Release wiring.** `release.yml` now calls the Rune preview workflow and publishes its
  `onspot-rune_*` installers beside the Svelte-Tauri bundles for one release; Android (`android.yml`)
  and the Svelte web fallback are untouched. The Rune job itself stays the manual preview workflow.
- **Run commands are grouped `action:ui:platform`.** `bun run ui:targets` prints the matrix:
  `dev:svelte:web`, `dev:svelte:desktop`, `dev:svelte:mobile`, `dev:rune:desktop`, plus the
  matching `build:*` commands. `dev`/`build` remain the Svelte web aliases; `rune:dev`/`rune:build`
  alias the Rune desktop. Rune web is R5 and deliberately has no command yet; mobile is Svelte only.
- **Merged.** PR #13 squashed as `dad9342` after Architecture and all five installer jobs passed
  (Linux x64/ARM, macOS ARM/Intel, Windows).
- **Verified.** 62 driver tests, clippy `--all-targets` clean, fmt, snapshot trees stable, shared
  workspace fmt/clippy/bridge language tests green. The Linux release binary and the 34 MB AppImage
  each pass `packaging/smoke-test.sh` on a throwaway XDG profile (DB appears after 4 s). The .deb
  path ran here only through `dpkg-deb`'s absence (the script skips it); macOS/Windows installers
  need their CI runners. Not yet verified: a real preview-workflow run (the file is pushed; dispatch it
  from Actions), a full take inside the packaged AppImage, fresh-profile runs on macOS/Windows.

## R4 practice loop on Rune, slice 1 (2026-12-01, branch `r4/practice-loop`)

- `src/host/`: answers the core's `HostRequest`s natively, each on its own thread (the core thread
  waits on them): `capture.*` (microphone), `stt.transcribe` (Whisper, or Groq with the stored key),
  `tts.synthesize`, `http.request` (host adds `Authorization: Bearer <key>`; every status returned).
  Live levels/progress go through one reporter thread (nested executors panic). A panicking engine
  still replies (`driver.host_panicked`).
- Keys: `host/keys.rs` in the system credential store (`rune::credentials`; in-memory for a
  throwaway DB); the core only sees `key_id` (FNV-1a hash, identical to the Svelte `hashText`).
  Device values: the CLI's `<config>/onspot/device.json` (memory for a throwaway DB).
- `core_host/practice.rs` builds `PracticeConfig` with the core's `resolve_endpoint`/`is_configured`.
  `onspot-app` practice view types now also derive `Deserialize` (round-trip test).
- Practice screen (first in the sidebar): prompt + New prompt, recorder (Record / Stop and check /
  Cancel, clock, live level, Space toggles), checking status, typed errors, takes with red pen,
  Better + Hear it (native Supertonic → rodio), explanation highlights via the core's
  `parse_explanation`, next question. Recording is held back until an LLM is configured (as Svelte).
  Settings gained an API keys section (Groq, DeepSeek).
- Verified: 52 tests (fake devices + fake LLM end to end, UI Space→take→feedback, resume), and a
  real take (`examples/take`: eval2 clip → native Whisper → live Groq → 3 corrections, 15.8 s for 42 s).
- Start-up (`Request::StartPractice`) configures, reopens the latest session when its languages
  match (`sessions.latest_setup` → `practice.open_session`), else asks for a prompt; a language
  change opens a new session first. History rows open their session in Practice.
- **Save point (2026-12-01, maintainer paused the run):** R1 merged (PR #11); R4 slice 1 is on
  PR #12, pushed, CI to check, not merged.

## R1 desktop speech ports (2026-12-01, branch `r1/desktop-speech-ports`)

- `drivers/rune/driver/src/speech/` implements the practice ports natively: `WhisperStt`
  (whisper-rs 0.16, the plugin's `ggml-small-q5_1.bin` in the Tauri app's `<data>/models/`,
  SHA-256 + atomic rename, `stt.code` language), `SupertonicTts` (official `sherpa-onnx` 2.0.3,
  **shared** prebuilt, the web's model files/steps/speed/0.95 peak), `MicrophoneCapture` and
  `SpeakerPlayback` (rodio 0.23 on cpal, each owning its device on its own thread; rubato FFT
  resampling to 16 kHz; WAV clips).
- `onspot-language::supertonic_model()` exposes the shared model files (role, URL, hash), steps
  and speed; nothing serialised changed.
- Harness: `examples/transcribe` (French eval clips, stt-bench scoring) **4.9% aggregate WER
  (17/345)** vs the plugin's 5.8%; `examples/speak` 4.5 s of French in 1.7 s; the clip round-trips
  through Whisper at 0.0% WER. No audio is ever played by the harness.
- Piper voices (French's default, Tom) are not native yet: a Piper choice reads with the language's
  Supertonic voice and logs it (see decisions).

## R3 Rune desktop skeleton, slice 1 (2026-12-01, branch `r3/rune-desktop-skeleton`, PR #10 merged as `eba83ca`)

- Go for R3 came from the maintainer's "keep working on this" after the R2 verdict, with the
  instruction to launch the app in debug mode, read its logs and fix what breaks in a loop.
- `drivers/rune/driver` is now a lib + `onspot-rune` bin (`src/bin/desktop.rs`); the hello screen,
  `src/main.rs` and `snapshots/hello.png` are gone. Package version is onspot's product version
  (0.2.4), so About and the core's `app_version` match the Tauri app.
- `src/core_host/`: boots the core in-process over the Tauri app's `onspot.db`
  (`<config dir>/app.onspot.desktop/onspot.db`, same as the CLI; `--db PATH` / `ONSPOT_DB` override;
  headless runs use an in-memory DB). Boot reads settings + `language.catalog`, then moves the core
  to an `onspot-core` thread: `Request` in, `Reply` out, `EventSink` events forwarded as replies,
  the Rune `Waker` wakes `poll`. History/insights load when their screen opens.
- Screens (rune-kit `Sidebar`, `Select`, `SegmentedControl`, `Switch`, `TextInput`): Settings
  (Language: studying, explanations in, level, default mode, part of speech; Processing: where
  STT/LLM/read-back run + offline badge; Reminders), History (list + search, `history.search`),
  Insights (totals, "Register and fillers" / "Grammar" groups, red-pen latest correction), About.
  Ctrl/Cmd+1–4 switch screens; Escape dismisses the failure notice.
- `src/theme.rs` ports app.css colours/radii and relief.css shadows into a rune-kit `Kit` + `Desk`;
  `src/copy.rs` is the error-code → learner-copy table; `src/languages.rs` mirrors the Svelte
  support-group picker grouping.
- I6: `drivers/rune/snapshots.sh` renders 9 scenes (light, 1x) + Settings dark to
  `driver/snapshots/*.png|json`; `--check` diffs the trees (stable across runs).
- Verified: 25 driver tests (headless runtime: press → core thread → reply; Ctrl+3; search typing;
  IME preedit/commit; interop file round-trip), clippy `-D warnings`, fmt, Rune pin checker.
  Live window opened against a copy of the real DB with clean logs. Interop gate met on that copy:
  a scripted tap wrote `showWordPos=true` which the CLI read back; the CLI wrote `level=C1` which
  the Rune tree showed selected.
- Shared workspace untouched (no file outside `drivers/rune/`, docs and handoff); SPDX, boundaries,
  coupling `--check` and root fmt green. PR #10's three checks passed on `8bba8c6`; merged as
  `eba83ca`.

## R2 Rune spike (2026-12-01, branch `r2/rune-spike`, PR #9 merged as `1e5198c`)

- Built the Plan A R2 spike per the maintainer's note ("build me a Rune app, check your work
  headlessly"). Proved the pre-release Rune framework (github.com/anomalyco/rune) builds and
  renders headlessly.
- **Isolated workspace** `drivers/rune/` (own Cargo.lock, own rust-toolchain 1.99.1). Rune needs
  the 2024 edition + a toolchain past onspot's MSRV (1.77.2), so it is NOT merged into the shared
  workspace (I1/I2 kept; core untouched).
- `RUNE_REV = 71add23e500d76f4fc62802b5b8203ed111c6c03` pinned with Rune's `[patch.crates-io]`
  list (9 entries incl. `accesskit_unix`) at the same rev; `check_rune_pins.py` copied in, passes.
- `drivers/rune/driver` hello screen (`src/main.rs`), headless PNG `snapshots/hello.png` (I6),
  `Runtime` unit test. Build ~2m21s; test 1 passed; `--snap --scene on` renders 640x400 PNG.
- `SPIKE-VERDICT.md`: framework viable; provisional go for R3 on desktop; D2/D3 (macOS/Windows
  packaging + wasm32/WebGPU web) need other hosts; D1 isolated-workspace decision recorded.
- `.gitignore` adds `drivers/rune/target/`; the nested 3.7 GB target was deleted (not committed).
- Committed; PR #9's three checks passed on `14c35e9` and it merged as `1e5198c`. The
  maintainer's go/no-go on SPIKE-VERDICT gates R3+.


## Language tracking L5 dashboard + cadence (2026-12-01, branch `l5/dashboard-cadence`, PR #8 merged as `2ebb662`)

- `scripts/language-report.mjs` (`language-report` / `--check`): regenerates
  `docs/generated/language-support.md` — the matrix of all 35 languages (tier, local STT,
  read-back, LLM decision, voice count) — from `catalog.json` plus the expanded `languages.json`
  for accurate default-voice and voice counts. Includes a maintainer-ritual note. `--check` gates
  staleness in CI.
- `.github/workflows/language-report.yml` (`report` check): on PRs touching the catalog it runs
  the dashboard as a gate and posts a comment; on push to main it regenerates the dashboard and
  commits any drift back.
- `plan.rs`: the `u32` byte clamp is now documented (4.29 GiB per-part cap; widen to `u64` with the
  driver's `number` fields if a part approaches it).
- Coverage invariants already replaced the snapshot tripwire (L1); `requestedLanguage`'s forced
  `local: true` was removed in L2.
- Gate met: `docs/generated/language-support.md` is the maintained dashboard; hand-written lists
  are gone. Committed; PR #8's four checks passed on `0f59b0b` and it merged as `2ebb662`. This
  completes the Plan B language-support tracking leg (L0-L5).

## Language tracking L4 per-language LLM decisions (2026-12-01, branch `l4/llm-decisions`, PR #7 merged as `a64d183`)

- New `scripts/eval-language-llm.mjs` (`bun run llm:eval`): a Groq-only harness (never reads
  another key under `~/.keys/`) that runs a fixed ~10-prompt set per language through Groq
  `openai/gpt-oss-120b`, scores deterministically (language adherence, non-empty, in-script for
  non-Latin), retries 429/5xx with backoff, and writes `docs/benchmarks/llm/<lang>.md`
  (date, model, score, transcript). Ran for the top-10 by web_text_percent (en, ru, de, ja, fr,
  es, zh, it, pt, pl); all scored 100/100.
- New `scripts/record-language-llm-decisions.mjs` (`bun run llm:record`): sets
  `llm.cloudDecision = { provider: groq, modelId: openai/gpt-oss-120b, evalEvidence:
  docs/benchmarks/llm/<id>.md }` for the top-10, and `llm.localServer` = `allowed` where local
  correction is offered, `not_recommended` for Persian (cloud-only correction).
- Catalog updated; `catalog.generated.ts` + `languages.json` regenerated. `localServer` is now
  34 `allowed` / 1 `not_recommended`; `cloudDecision` 10 decided / 25 undecided.
- Readiness test updated: French is now fully offline-ready (`complete: true`) since its LLM is
  decided; the Persian blocked-on-STT test is unchanged. L3's browser check still passes.
- Only the Groq key (`~/.keys/groq_api.txt`) was used; the DeepSeek key has no balance and no
  other key under `~/.keys/` was read (per the user's shared-account instruction).
- Gates green: `cargo test --workspace`, `catalog:verify` (35/330), `catalog:check`, svelte-check
  0/0, build, SPDX (487), boundaries, coupling `--check`, fmt, `test:readiness`. Committed; the readiness test needed a rustfmt pass (`3264db0`); all three checks green on
  `3264db0` and PR #7 merged as `a64d183`.

## Language tracking L3 offline-readiness verdict (2026-12-01, branch `l3/offline-readiness-badge`, PR #6 merged as `ca9e566`)

- New bridge command `language.readiness` (`bindings/onspot-bridge/src/language.rs`): takes
  `{ languageId }` and returns the core's `OfflineReadiness`. Adds `LanguageReadinessResponse`
  binding and two dispatch tests (French ready; Persian blocked on STT). The request struct needs
  `#[serde(rename_all = "camelCase")]` so it accepts the driver's `languageId`.
- Driver `languageReadinessCore` in `core-client/language.ts` calls the command and unwraps the
  `.readiness` field of the response.
- Badge in `ProcessingSection.svelte`: shows `Offline complete` when STT and read-back are ready,
  `Missing: local STT model` when STT is blocked (Persian), or `Missing: local read-back`. Uses the
  `Readiness` tagged enum (`status: 'ready' | 'blocked'`) from the core.
- Browser check `scripts/readiness-browser-check.mjs` (`bun run test:readiness`) boots the wasm
  bridge (rebuilt via `bun run bridge:wasm`), opens `/dev/readiness-check/`, and asserts the badges:
  French → "Offline complete", Persian → "Missing: local STT model". New dev route
  `routes/dev/readiness-check/`. Note the badge reflects STT+read-back (not `complete`, which needs
  the L4 LLM decisions).
- Gates green locally: `cargo test --workspace` (incl. new dispatch tests), `bun run test:readiness`,
  svelte-check 0/0, `catalog:check`, SPDX (485), boundaries, coupling `--check`, `cargo fmt`.
  Committed; PR #6's coupling matrix was refreshed (`c942e66`) after CI flagged it stale; all three
  checks passed on `c942e66` and PR #6 merged as `ca9e566`.

## Language tracking L2 catalog-driven registry (2026-12-01, branch `l2/catalog-driven-registry`, PR #5 merged as `a5f3c8e`)

- The TypeScript language registry is now generated from the Rust core
  (`crates/onspot-language/assets/catalog.json`) — the driver no longer hand-writes capability
  facts. New Rust bin `export-language-catalog` prints the expanded catalog (and `--legacy`
  view); `legacy_catalog_json()` is exposed. New `scripts/generate-language-catalog.mjs`
  (`catalog:export` / `catalog:check`) rewrites both `catalog.generated.ts` (35 languages, 330
  voices, shared model facts, cloud-language sets) and the legacy `languages.json`.
- `index.ts` and `voices.ts` re-export the generated data; `support.ts` uses the generated
  `STT_LANGUAGES` / `ELEVENLABS_LANGUAGES` / `OPENAI_SPEECH_LANGUAGES` sets instead of hand-maintained
  provider lists. `OFFERED_LANGUAGES` is approval-gated with an explicit dev opt-in list
  (`DEV_CANDIDATE_LANGUAGE_IDS`, empty) — all 35 stay offered per the standing override; none
  demoted or hidden. Old `scripts/export-language-catalog.mjs` removed; ADR-014 + provider script
  comments updated.
- L2 gates green locally: `catalog:check` (generated-TS + legacy diff), `catalog:verify` (35/330,
  1 full/33 hybrid/1 online), `bun run check` (svelte-check 0/0), `cargo test -p onspot-language`
  (21, incl. legacy parity), `bun run build`, `providers:check`, `endpoint:check`, `spdx:check`
  (482), `lint:boundaries`, coupling refreshed. Committed `aec1dd2`; coupling matrix refresh
  `6a50875`; PR #5 open.
- **CI note:** the first PR #5 typescript run failed only because the coupling matrix was stale
  (CI runs `coupling-audit.mjs --check`); refreshed via `bun run audit:coupling`. The rust run
  failed only on `cargo fmt` (the new binary lacked a trailing newline); fixed by `cargo fmt --all`.
  All three checks then passed on `e6c6ba7` and PR #5 merged as `a5f3c8e`.
- The maintainer's uncommitted Plan A note (`onspot-rune-ui-master-plan.md`) and its `~` backup
  were kept out of the commits.

## Disk (2026-12-01)
- Moved `dev-cache` (25G) from `/mnt/data/not_synced/dev-cache` to `/opt/onspot-dev-cache` on the
  root partition, left a symlink at the old path, and updated `scripts/android.local.env` and
  `tools/whisper-webgpu/build.sh` to the new path. Deleted the workspace `target/` (32G) — cargo
  rebuilds cold now. `/mnt/data` went from 96% (5.2G free) to 43% (61G free).

## Language tracking L1 truth gates (2026-12-01, branch `l1/truth-gates`)

- The maintainer's no-demotion decision still wins over the plan's L1 gate: all 35 languages stay
  offered, approved and selectable. L1 therefore adds truth checks without changing the candidate
  set or any support/options.
- New `catalog:verify` (`scripts/verify-language-catalog.mjs`) checks: schema; unique language and
  voice ids; identity fields; every approval's `decidedBy`/`decidedAt`/evidence paths; HTTPS hosts
  (Hugging Face, unpkg); 64-character hashes; shared STT/Supertonic/Piper facts; `local.stt` agrees
  with `stt.localModel`; `local.correction` needs local STT; every default voice resolves after
  Supertonic expansion; LLM decisions are in the provider catalog; and coverage assertions replace
  the old "exactly 35" tripwire. It reports 35 languages / 330 voices / 1 full / 33 hybrid / 1
  online.
- Evidence strings are now pure repo paths (the parenthetical prose was removed); all four
  distinct paths exist. The checked-in legacy `languages.json` was regenerated from the TypeScript
  registry so L0's strict parity test still passes.
- New `catalog:measure` (`scripts/measure-language-catalog.mjs`) asks the live hosts for real
  byte sizes (Hugging Face redirect-following HEAD, unpkg `?meta` plus its SHA-256 integrity),
  supports `--write` and `--check`, and now agrees with all 29 downloadable assets. 17 Piper/
  piper-plus sizes changed from round estimates to measured bytes; hashes and the shared Whisper/
  Supertonic/g2p sizes matched.
- **BUG-003 fixed**: the Settings voice library now says "Approved" for an approved decision
  instead of claiming every approved voice was "Listening-tested". No approval status, voice,
  language or offering data changed; the bug is recorded in `references/bugs.md`.
- CI: the Architecture TypeScript job runs `catalog:verify`; a new weekly `Language links` workflow
  runs `scripts/check-language-links.mjs` (29 URLs, HEAD with unpkg/range fallback). Network checks
  stay out of per-push CI.
- The Rust catalog test no longer asserts `languages.len() == 35`; it asserts unique ids, one
  instruction row per language, a fully local default language with approved STT/default voice,
  every language has voices/default/STT code, and both local and cloud-only languages exist.
- Gates green: `catalog:verify`, `catalog:check`, `providers:check`, `endpoint:check`,
  `catalog:measure --check`, link check, `bun run check` 0/0, build, boundaries, SPDX (480),
  coupling `--check`, `cargo fmt`, clippy on `onspot-language`, and `cargo test --workspace`
  (after clearing 5.6 GB of incremental artifacts for disk space). Committed as `e619c10`;
  PR #4 passed all three checks and merged as `8f2b1c3`.

## Language support grouping (2026-12-01, branch `l1/language-support-groups`)

- The maintainer overrode L1's demotion gate: every language stays selectable (including all 32
  generated ones); only the Studying picker's classification changes. Support and options are
  unchanged. The earlier "keep French/Japanese/Persian, demote 32" approval is superseded.
- Added one derived classifier in `drivers/mobile/app/lib/languages/index.ts`:
  `languageSupportTier()` returns `full` (fully local and reviewed), `hybrid` (local STT available,
  reviews pending) or `online` (no local STT). It reads existing flags/approvals; it changes no
  language, voice or approval data. Current split: 1 full (`fr`), 33 hybrid (the generated 32 plus
  `ja`), 1 online (`fa`).
- `SelectOption` now accepts an optional `group`, and `ui/Select.svelte` renders labelled
  `Select.ItemGroup`s when any option carries one (`groupOrder` sets section order). Settings'
  Studying picker uses `LANGUAGE_SUPPORT_GROUP_ORDER`; the instruction picker is unchanged.
- Browser-verified against a dev server: the open picker shows `Full support` (1), `Offline +
  online support` (33), `Only online support` (Persian, 1), 35 total, 0 disabled. The flat Level
  picker still renders its 4 options without groups. `bun run check` 0/0 and `bun run build` pass.
  PR #3 passed all three checks on `f6507a0` and merged as `998fcfe`. Main workflows on
  `998fcfe` were still in progress at handoff (Architecture, Android APK, GitHub Pages,
  Cloudflare); the previous `cd2e3d2` Architecture run is green.

## Language tracking L0 (2026-12-01, PR #2 merged as `ba63d1c`)

- Added the pure `crates/onspot-language` crate and `assets/catalog.json`
  (`language-catalog.v1`). The hand-authored catalog is 76 KB against the legacy 752 KB
  `languages.json`: 35 languages, 51 voice specs, shared Whisper weights once, shared Supertonic
  files/styles once. One Supertonic spec per language expands to the ten F1–F5/M1–M5 voices;
  Persian (`fa`) keeps `localModel: null`.
- The crate owns the catalog types/loader, `plan_language_data()` and its planner types (moved
  behaviour-identically), `offline_readiness()`, and the legacy exporter. `onspot-app::language`
  is now a re-export; `onspot_app` also re-exports the readiness types.
- `catalog.json` stores shared `sttModels["whisper-small"]` plus a per-language `localModel`
  reference; the public `LanguageStt.models` is still filled for legacy parity and `local` is the
  resolved model (absent for cloud-only Persian).
- ADR-014 records the core-owned catalog. Deleted the stale
  `docs/architecture/models_lang_support_list.md`. `onspot-language` is in `CORE_CRATES` and the
  blueprint target tree.
- `bridge:types` now runs `-p onspot-language`; the generated `Readiness`, `LlmReadiness` and
  `OfflineReadiness` binding files are present, while `types.gen.ts` only has the documented
  comment change (they are not bridge commands yet).
- The L0 parity test rebuilds the old `languages.json` from the expanded catalog and compares it
  recursively. Strict comparison caught a missing/extra-key loophole in the first helper; the
  earlier `500.0` vs `500` mismatch is fixed by a private whole-number `f64` serializer.
- Gates green: `cargo fmt --check`, clippy `-D warnings`, `cargo test --workspace`,
  `bun run check` (0/0), `bun run build`, boundaries (five core crates), SPDX 477,
  catalog/providers/endpoint checks, coupling matrix (348 files), `golden:capture` unchanged,
  `bridge:wasm`, `test:storage` (v9→13) and `test:practice`.
- Committed as `48caac3`; PR #2 (https://github.com/khizardevelops/onspot/pull/2) passed all
  three checks and merged as `ba63d1c`. The maintainer's uncommitted Plan A note and its `~`
  backup remain untouched.

## R0 mobile restructure (2026-12-01, branch `r0/mobile-restructure`)

- Moved the mobile app under `drivers/mobile/`: `src` → `drivers/mobile/app`, `src-tauri` →
  `drivers/mobile/tauri` with `git mv` (history preserved). No Rune code yet; this is the
  prerequisite for `drivers/rune/`.
- SvelteKit: `vite.config.ts` uses `files: { src: 'drivers/mobile/app' }` (SvelteKit 3
  deprecated-but-supported source root) and ignores `**/drivers/mobile/tauri/**` in the watcher.
  `package.json` `#lib`/`#lib/*` imports point at `./drivers/mobile/app/lib/*`; `tsconfig`
  include/exclude, `.gitignore` and `.gitattributes` updated.
- Tauri: `tauri.conf.json` `$schema`/`frontendDist` use `../../../...`;
  `beforeDevCommand`/`beforeBuildCommand` are objects with `cwd: "../../.."` because Tauri
  resolves hook `cwd` after `set_current_dir(tauri_dir)`. `gen/android` regenerated; its
  `rootDirRel` stays `../../../`. The CLI auto-discovers `drivers/mobile/tauri` from the repo
  root (lookup depth 3; one tracked `tauri.conf.json`), so `bun run tauri ...` needs no path.
- Rust: workspace members updated; `[workspace.dependencies]` added for `onspot-bridge`,
  `onspot-adapter-repo-sql` and `onspot-ports`; ts-rs `export_to` in 22 files →
  `../../../drivers/mobile/app/lib/core-client/bindings/`; `cargo fmt` rewrapped the attributes.
- Scripts/CI: `check-boundaries.mjs` and `coupling-audit.mjs` `SOURCE_ROOT` → `drivers/mobile/app`;
  `repomix/bundle.mjs`, `scripts/**`, `.github/**`, `.cargo/**` path rewrites. Regenerated the
  coupling matrix, `languages.json`, `providers.json`, `prompts.json` (only `capturedFrom` paths
  changed) and `types.gen.ts`.
- Two stale gates fixed while verifying: `StorageCheck.svelte`'s fixture import needed two more
  `../`, and it now expects schema 13 (migrations reached 13; it still asserted 12);
  `PermissionsPrompt.svelte`'s `allowButton` starts `null` so `bind:ref` is legal with
  `Button`'s `$bindable(null)`.
- Verified locally: svelte-check 0/0; production build; boundaries; SPDX 473; catalog/providers/
  endpoint checks; coupling `--check`; `test:storage` (v9→13), `test:sync`, `test:portability`,
  `test:practice`; `cargo fmt --check`, clippy `-D warnings`, `cargo test --workspace`; release
  `tauri build --no-bundle`; `test:sync:desktop` and `test:portability:desktop` under Xvfb;
  Android release APK at
  `drivers/mobile/tauri/gen/android/app/build/outputs/apk/universal/release/app-universal-release.apk`.
- PR #1 (https://github.com/khizardevelops/onspot/pull/1) merged as `5737cca`. Its 3 PR checks
  were green at `75e4a86`, and main's push workflows are green on `5737cca`: Architecture,
  Android APK, GitHub Pages, Cloudflare. `Release` is tag-only and was not triggered.
- The typescript check first failed on stale golden `source` paths; regenerating the five
  fixtures fixed it. The previous main `Architecture` failure (schema 13 + stale coupling) is
  also fixed by this merge.
- Not verified here: real-phone install, Workers staging deploy, WebKit/Safari/Android WebView.
  The maintainer's added R2 note in
  `docs/prompts/.../onspot-rune-ui-master-plan.md` (and its `~` backup) is intentionally left
  out of the R0 commit.

## Ark UI migration and hardware redesign (2026-11-23, branch `unslop`, uncommitted)

- **neo-svelte is gone.** Every interactive part is on Ark UI (`@ark-ui/svelte` 5.25):
  `src/lib/components/ui/` holds Button, ToggleButton, TextField, Switch, RadioGroup, Checkbox,
  Slider, FileButton, Select, Menu, Tooltip, Dialog, Tabs, SegmentedControl, Collapsible, Progress
  and `positioning.ts` (Zag placement corrected for the CSS-zoom interface scale). Deleted:
  `src/lib/neo.ts`, `src/neo-depth.css`, `NeoThemeSync.svelte`, `PopMenu.svelte`,
  `PaperSegmentedControl.svelte`, `settings/SettingToggle.svelte`, the `app.css` neo bridge, and
  the packages `@dvcol/neo-svelte`, `sass-embedded`, `@skeletonlabs/floating-ui-svelte`.
- **New tokens**: `src/relief.css` (`--relief-*`, the card-stock scale), `--motion-*` pop/tooltip/
  dialog/collapse timings (0ms under reduced motion), `--dialog-backdrop`, and the material
  textures `--tex-grain/-mottle/-brushed/-spun` (`src/lib/textures/hw-*`, `scripts/textures.sh`).
- **Look**: the `ui/` parts carry placeholder styling (the maintainer hates the old look). The
  hardware redesign is open: designs A–D at `/dev/hardware/` (dev only), waiting for their pick.
  The attempt cards are pixel-identical to before.
- **About** is the maintainer's own pre-unslop page again, with the GitHub card's flicker, hard
  shine line and sticky phone hover fixed.
- **Verified**: svelte-check 0/0 (6643 files), boundaries, SPDX, coupling matrix regenerated,
  production build; selects at zoom 0.8–1.5 desktop and phone; menus, dialogs, tooltips, toasts,
  tabs, collapses, sliders, switches by keyboard and touch (agents' reports in the session
  scratchpad `ark/`). Not checked: a real phone, WebKit/Safari, the Tauri builds.


## Unslop pass (2026-11-22, branch `unslop`, uncommitted)

- **Branch `unslop`** was cut from `refactor/hex-arch-p0` with the phone-audit work still
  uncommitted in the tree. `refs/unslop/baseline` is a snapshot of the tree before the pass:
  `git diff refs/unslop/baseline -- src docs` shows only the unslop changes.
- **System (app-wide)**: `src/neo-depth.css` is a hand-written card-stock relief scale (no
  neumorphic pillows); `src/app.css` has radius tokens (`--radius-tag/-control/-dialog`, `--radius`
  8px), no neo blur anywhere, opaque cards, paper-toned light controls, an ink focus ring, a darker
  Exam error red, a readable `NeoSwitch`, one menu/select/tooltip/toast look, and the shared classes
  `.sheet`, `.section-label`, `.meta`, `.ink-link`, `.menu-check`, `.masking-tape`, `.primary-action`.
- **New pieces**: `ConfirmDialog.svelte` (every confirm/rename), `AppLogo.svelte` (one-ink mark),
  `NotebookSheet.svelte` (History/Insights ruled sheet), `settings/SettingTextField.svelte`,
  `settings/settings.css` (shared Settings styles), `navigation/appBar.svelte.ts` (bar height for the
  overlay dock), `practice/modes.ts` (Exam / Casual / Free Flow names), `utils/plural.ts`
  (`countLabel`), `utils/days.ts`, `utils/dateTime.ts`, `utils/slipInContext.ts`.
- **Deleted**: `LanguagePicker.svelte` (unreachable: the core always returns a target language),
  `settings/WhatOnspotDoes.svelte` (its list now lives on About), `src/routes/dummy/`,
  `isCloudOnly`, `.logo-tile`/`.logo-ink`, the dead `--neu-*`/`--glow-*`/`--shadow-card*` tokens.
  Older notes below that mention these describe the past.
- **Pages**: History is a taped exercise-book index; Insights is one taped sheet of the teacher's
  notes with each pattern's last red-pen correction; About has one hero card with a real correction;
  Welcome is one taped sheet of numbered steps with radio rows; Settings is a quiet form with
  underline tabs; Practice's chrome is quiet (mode switch only in a new session, one setup call to
  action, solid record button). The attempt card and stack are unchanged (pixel-compared).
- **Verified**: svelte-check 0/0, `lint:boundaries`, `spdx:check`, `providers:check`,
  `catalog:check`, coupling matrix regenerated; every page and its menus/dialogs/expanders at 1440
  and 390 touch, light and dark, Casual and Exam, against a :5199 dev server. Not checked on the
  phone or in the desktop/Android builds.

## Phone audit fixed (2026-11-22, uncommitted)

- The Android audit's list is fixed in the working tree (bugs.md Fixed → Android phone audit),
  with schema 13 (hyphen folding), `CorrectionView` in the practice snapshot, a `wordSpans` field
  on `glosses.ensure`, `LlmProvider::gloss(GlossSection { text, words }, …)`, `MainActivity.SystemBars` and
  `platform/systemBars.ts`, `practice/layout.ts`, `utils/clock.ts`, `SettingToggle.svelte`.
- Verified: svelte-check 0/0, clippy `-D warnings`, Rust tests (dsp, llm-openai, onspot-app,
  bridge, repo-sql), boundaries, SPDX, catalogs, providers, endpoint parity, coupling; wasm core
  and a debug APK rebuilt. Not yet re-checked on the phone.

## Driver closeout and word-gloss sections (2026-11-20)

- **Last migration checkbox done.** `onspot-dsp::gloss` restores the ~90-word sections from the
  archived TS glossary: whole sentences share a section up to 90 words, a sentence over 180 words
  is cut into 90-word windows, and `section_text` runs from the first word start to the last word
  end. `GlossesRequest.word_index` is now carried over the bridge (it used to be silently ignored),
  and `onspot-app::enrichment` fetches and merges only the hovered section. Legacy whole-text gloss
  sets still cover every word and are upgraded in place.
- **POS bug fixed in passing.** `EnrichTake::glosses` returned saved meanings before checking
  `with_pos`, so turning on word POS never fetched labels for a text that already had glosses.
  Readiness now treats a POS request with no saved labels as not-ready and refetches the section.
- **Driver leftovers verified closed.** `adapters/db/index.ts` exports only the view types plus the
  browser SQLite engine; every former view shim is a core command in
  `src/lib/core-client/records.ts` (`sessions.latest_setup`/`open_setup`/`save_setup`,
  `reminders.last_practised`, `audio.get`/`put`, `sync.metadata`). The usage ledger's persistence
  was already the `DeviceStore` port (`device.read`/`device.write` → `localStorage`, key
  `onspot.usage.v1`, `onspot.` prefix guarded); a new restart test pins it.
- **Verified 2026-11-20:** `cargo fmt`/`clippy --workspace --all-targets --offline -D warnings`/
  `test --workspace` green; `bun run check` 0 errors; build; `test:practice` (now two 50-word
  sections, 3 gloss calls: shared cache holds), `test:storage`; boundaries/SPDX/couplings/catalogs/
  providers/endpoints; `bridge:types` regenerated; wasm bridge rebuilt. No P8 commit (not asked).

## On main, previewed as v0.2.4-rust.3 (2026-11-16)

- `refactor/hex-arch-p0` fast-forwarded into `main` (it now equals `main`). CI on `main` is green:
  Architecture (Rust fmt/clippy/tests, bindings, boundaries, coupling, goldens, browser storage),
  GitHub Pages, Cloudflare (the live web app runs the Rust core) and Android.
- **Pre-release `v0.2.4-rust.3`** (version unchanged, 0.2.4): all 15 installers. Suffixed tags
  publish as GitHub pre-releases (`prerelease: contains(ref_name, '-')`), so the README's
  `releases/latest` link still points at 0.2.4. `v0.2.4-rust.1`/`.2` are earlier, broken previews
  (missing desktop files / fresh-install crash) and should be deleted once the maintainer agrees.
- Nothing depends on `deprecated/`; `.gitattributes` keeps it (and generated files) out of
  GitHub's language bar, where Rust is now the largest language.

## Migration completed (2026-11-16, commits `a8ad303`, `71dd15c`, `8b895e3` + the closeout commit)

- **Review → fixes.** An independent review of P0–P8 found the core real and tested but the cutover
  incomplete and several silent regressions. All fixed and verified this session:
  - **LLM usage, pacing, options (ADR-011).** `onspot-app` owns the usage ledger (`UsageLedger`,
    `DeviceStore` port, same `onspot.usage.v1` record) and the rate-limit pacing (`RequestPacer`, a
    port of `pacing.ts`), one per `Core`. The LLM client honours per-caller temperature/JSON/budget/
    patience/timeout, splits long takes (260 words) and translations (60 words) with the
    golden-pinned `onspot-dsp::segments::sentence_chunks`, uses the frozen connection-test prompt
    and model labels in error copy. Driver-side cloud STT/TTS report via `usage.record_call`/
    `usage.record_refusal`. `pacing_wait_changed` restores the Practice "per-minute limit" notice.
  - **Key slots.** `LlmEndpoint.provider` is the key slot (`local`, `groq`, `deepseek`, `custom`) and
    `keyId` the key hash; one rule (`llmKeySlotFor` / `resolve_endpoint`), pinned by
    `request-endpoints.json`. A local server no longer receives the custom provider's key. The setup
    guide tests an unsaved key through a transient `candidate` slot.
  - **One database connection (ADR-012).** `tauri-plugin-sql`/`@tauri-apps/plugin-sql`, the TS
    adapters and the TS migration chain are gone. Every query is the core's; new thin commands
    (`sessions.latest_setup/open_setup/save_setup`, `reminders.last_practised`, `audio.get/put`,
    `sync.metadata`; `insights.build` returns `takeNumbers`). The web keeps only the sqlite-wasm
    worker (`adapters/db/browserDatabase.ts`); the core migrates at boot and after a host import.
  - **Sync data-loss path fixed.** The content revision moved into the core
    (`onspot-app::content_revision`, repositories wrapped); takes written by the core now count, so
    sync no longer treats a changed device as unchanged.
  - **Bridge thinned.** Translations/glosses/phrases are `onspot-app::enrichment::EnrichTake`;
    prompt seeding is `practice.next_prompt` in the core; duplicate `HostDatabaseFile` and hash code
    removed. Earlier phrase selections survive a later word-gloss fetch (TS behaviour).
  - **Removed:** unused `native-stt` stub (ADR-013; desktop STT is whisper.cpp in Rust behind the
    host); TS explanation composer, client, pacer, ledger, rate-limit tables, prompt seeding,
    session-setup inference wrappers (archived under `deprecated/`).
  - **Hygiene:** `golden:capture` works again (archived imports fixed); every test browser runs with
    `--mute-audio`; dev harnesses moved from the product layout to `/dev/bridge/` and
    `/dev/storage-check/`; boundary allowlists name exact files.
- **Verified 2026-11-16:** `cargo fmt --check`, clippy `-D warnings`, `cargo test --workspace`
  **308 passed**; `bun run check` 0 errors; production build; `test:storage`, `test:practice`
  (asserts every LLM/STT call is in the ledger), `test:portability`, `test:sync`; desktop release
  build (no plugin-sql), `test:portability:desktop`, `test:sync:desktop`; boundaries, SPDX, coupling,
  endpoint parity, golden capture reproduces every fixture.
- **Still driver-side by design:** speech engines and audio (host ports), OAuth, API keys, the
  browser's SQLite engine, reminders' scheduler, the language/provider catalog sources (TS, exported
  to JSON and CI-checked), `stores/llm.ts` endpoint composition (pinned by the parity fixture).
- **Known deviation:** word glosses are fetched for a whole text in one request (the TS store fetched
  ~90-word sections); takes are capped at 60 s, so this is at most two sections.

## Hexagonal migration: P8 acceptance gates closed (2026-11-16, uncommitted)

- **CLI driver done:** `drivers/cli` implements `settings get/set`, `sessions list/show`, `evaluate`,
  `insights`, `export session --format md` and `export database --out` over `onspot-app`; manual
  parser (no network for `clap`), SIGINT → `CancelToken`, env/keyfile secrets, blocking rustls HTTP,
  and 7 integration tests including stub-HTTP evaluate and Ctrl-C.
- **Toggle removed:** `VITE_CORE_BACKEND`, `backend.ts`, `useCore(...)`, `coreBackend` and the
  test-script env are gone. `backend.ts` and the old stores are archived under `deprecated/`.
- **Practice store collapsed:** `src/lib/stores/practice.ts` (2,304 → ~1,380 lines) now always boots
  the core; the legacy recorder/transcriber/evaluator/prompt/persistence bodies and their imports
  are gone. Driver-side code left is the core host wiring, P5 view updates for translations/glosses/
  phrases, audio playback/queueing, and session setup restore/save.
- **Settings store collapsed:** `stores/settings.ts` no longer has `coreStorageBroken` or the
  legacy row-reader/writer, defaults/merge/normalisation, Automatic migration or retired-voice
  rewrite. `initSettings` is now one `settings.load`; writes are one `settings.patch`.
- **Boundaries:** `scripts/check-boundaries.mjs` errors on (1) live imports of `deprecated/`,
  (2) `svelte/store` outside view-state stores/host shims, and (3) `@tauri-apps/*`/`plugin:speech`
  outside documented host shims. All rules are green.
- **Archived after the collapse:** `adapters/llm/translate.ts`, `glossary.ts` (LLM gloss calls) and
  `translationPrompt.ts` moved to `deprecated/`; the pure hover-intent checks moved to
  `components/transcriptGlosses.ts`. `lib/insights.ts` (`computeInsights`) moved to `deprecated/`;
  `/insights/` imports generated core types and keeps only `SEVERITY_RANK` (bigint counts handled).
- **Host-shim cleanup:** `utils/sessionTranscript.ts` saves through the new
  `platform/saveDocument.ts`; dead `exportDatabaseFile`/`importSqliteBackup`/`importSqliteBytes`
  were removed from `utils/export.ts` and the pre-edit file is archived at
  `deprecated/src/lib/utils/export.ts`. `service.ts`/`core-client/sync.ts` no longer carry
  `decideSync`; `adapters/sync/webdav.ts` and `google/drive.ts` are account/connect/disconnect
  providers only (whole-database transfer is Rust `sync.now`). `sync/http.ts` remains for
  `google/oauth.ts`.
- **Prompt-topic moved:** `promptTopic.ts` is archived; `llm-openai::prompt_topic` renders the
  same system/user messages, parses/validates title/text/word caps, checks scripts from the
  exported language catalog, and rejects recent topics. The bridge uses an LLM-backed
  `PromptSource`; host `prompt.write` and the unused host `evaluation.evaluate` case are gone.
  `PracticeConfig.llmConfigured` lets the core skip a doomed request and pick a catalogue prompt.
- **Legacy JSON import moved:** `onspot-app::legacy_import` merges format-1 backups through the
  Rust repositories (sessions, prompts, attempts, corrections, recordings, `onspot.setting.*`)
  without clearing unrelated rows; bridge `restore.legacy_json`; the TS function now reads the
  file and asks the core, then reloads settings only when a setting was imported.
- **Dead LLM TS archived:** `adapters/llm/evaluate.ts`, `prompt.ts`, `languageGuidance.ts` and
  `promptTopic.ts` moved under mirrored `deprecated/`; `capture-golden.mjs` imports the archived
  copies so fixture regeneration survives. Live `client.ts` still uses `jsonRepair`/`pacing`
  for model listing/connection tests, so those stay.
- **Still live by design:** the browser SQLite engine in `adapters/db` (the core calls it through
  host commands), and `usage/ledger` + `usage/coreMonitor` host-side meter/account probes. The
  former CRUD view shims are now core commands (2026-11-20).
- **Verified 2026-11-15:** `bun run check` 0 errors/9 warnings; production build;
  `test:storage`, `test:practice`, `test:sync`, `test:portability`; boundaries 0 violations; SPDX
  416; catalogs/providers checks; coupling regenerated and `--check` current (306 files, 81 Svelte,
  17 Tauri, 217 browser globals, 0 cross-layer); `cargo fmt --check`,
  `cargo clippy --workspace --all-targets --offline -D warnings`, `cargo test --workspace --offline`
  green; bridge types regenerated (52 types).
- **Environment (2026-11-15):** cargo network access works again (`cargo search` succeeds; crates.io
  downloads return 200). `--offline` remains in local gate commands only as a deterministic choice.

### P8 acceptance gates (2026-11-16)

- **Cross-driver golden test:** `drivers/cli/tests/cross_driver_endpoint.rs` proves the GUI practice
  endpoint and `onspot_cli::evaluation::build_request` agree for groq Automatic, custom local and
  ja/fa (less-resourced language decides), and pins the wire keys. The CLI now delegates to
  `providers::resolve_endpoint`; `EndpointSettings` takes language ids, not a precomputed level.
- **Fresh-clone bug fixed:** the v0.2.4 SQLite fixture was gitignored but hard-required by
  `repo-sql` tests, so `git clone && cargo test` failed. `tests/fixtures/ensure.rs` rebuilds it from
  the tracked `v9.sql` (lock file + atomic rename, parallel-safe); `scripts/make-fixture.sh` is the
  manual path. Rebuilt `.dump` matches `sqlite3 < v9.sql`; a clean clone with no `.sqlite`
  passes all repo-sql binaries.
- **Android:** rustup + aarch64/x86_64 targets installed locally; JDK 21, NDK 28.2. x86_64 **debug
  APK built and installed on the `dev_api36` emulator**; activity resumed, WebView devtools showed
  `http://tauri.localhost/welcome/` ("Set up onspot") with 16 stylesheets / 9 buttons — the real
  Svelte UI. arm64 release APK left to CI (no local arm64 device).
- **Desktop:** release build produced `.deb` and `.rpm` (32 MB each) plus a 42 MB binary; binary
  launches under Xvfb and keeps running (benign GTK titlebar warning only). **AppImage fails
  locally** (`linuxdeploy` on CachyOS/Arch); release.yml builds it on Ubuntu — host limitation, not
  a regression.
- **Fresh clone:** `bun install --frozen-lockfile` and `bun run build` pass. Full `cargo test
  --workspace` in the clone compiled every crate then hit the 112 GB filesystem limit at the final
  link; the repo-tree run is green at **281 passed / 0 failed**.
- **Version:** left at **0.2.4** — the maintainer bumps it by hand. `docs/releases/v0.2.5.md` was
  drafted and then removed on request; no tag was pushed.
- **Remaining:** wire `stores/llm.ts` to the Rust resolver (needs the BYOK key synchronously, so it is
  a permanent `SecretStore` adapter today; the cross-driver test pins its rule), the P8 commit, and
  the unavailable smokes (live keys, real Drive, Windows/macOS, real arm64 device, AppImage locally).

- **Still open:** the P8 commit (the maintainer did not ask for one). Android arm64 / live-key /
  real Drive / large-download / physical-device smokes remain blocked here. The direct
  `adapters/db` view shims and device-local usage-ledger persistence were closed on 2026-11-20
  (see the top section).

## Hexagonal migration: P7 closeout ports landed (2026-11-14, uncommitted)

- **Typed settings moved to the core.** `crates/onspot-app/src/settings.rs` now owns `AppSettings`
  (all 32 fields), `VoiceTuning`, defaults, row merge, language/voice normalisation, choice
  validation, the Automatic-model migration, the retired ElevenLabs-voice rewrite, and
  `SettingsService::{load_document, patch_document}`. `settings.load` returns `{ settings, rows }`;
  `settings.patch` takes `{ patch: Record<string, string> }` (JSON-encoded fields), writes only
  changed rows and returns `{ settings, changed }`. `stores/settings.ts` keeps the optimistic
  store and delegates hydration/writes under `useCore('settings')`; legacy remains the fallback.
- **Provider catalog moved to the core.** `crates/onspot-app/src/providers.rs` reads the generated
  `assets/providers.json` (from `src/lib/adapters/llm/providers.ts` via
  `scripts/export-provider-catalog.mjs`) and owns `provider`, `modelOptions`, `automaticModel`,
  `automaticModels`, `modelLabel`, `providerNameFor`, `isChatModel`. `bun run providers:check`
  guards it and `architecture.yml` now checks both catalogs. `providers.ts` remains the Settings
  view catalog.
- **Bridge/types:** `settings.load`/`settings.patch` wire types; `bridge:types` now assembles
  `VoiceTuning`, `AppSettings`, `SettingsLoadResponse`, `SettingsPatchResponse` (51 types). The
  store has a compile-time coverage guard against the generated document.
- **Verified:** `cargo test --workspace` (app 108 tests incl. settings/provider), clippy `-D
  warnings`, `cargo fmt --check`, svelte-check 0 errors/9 warnings, `test:storage` (now also calls
  `settings.load`/`settings.patch` and restores the toggled field), `test:practice`, `test:sync`,
  `test:portability` (export → wipe → restore), boundaries (0 warnings), SPDX (385), catalog/
  providers checks, coupling `--check`, wasm rebuild.
- **Still open:** P5 legacy→core gloss/translation fixture assertion; Android APK build; Drive,
  live-key, real download and physical-device smokes. P8 cutover can now start without the two
  ADR promises blocking it.

## Hexagonal migration: P7 complete in code, web and desktop sync (2026-11-14, commit `c11ca8c`, branch `refactor/hex-arch-p0`)

- **Audit (2026-11-14):** P0-P7 gates re-run here and green except for the deferred work below.
  The P7 commit shipped a stale `coupling-matrix.md` (architecture CI would fail); regenerated and
  `--check` now passes. Two P7 promises from earlier ADRs are still unported: typed `AppSettings`
  defaults/merge/normalise (ADR-008) in `stores/settings.ts`, and the provider/model catalog plus
  automatic-model policy (ADR-010) in `adapters/llm/providers.ts`. P8's deletion list covers both,
  so they are cutover blockers. Gloss coalescing remains in `stores/practice.ts` (driver-side
  deviation, behaviour correct). P5's phrase entry was stale; its remaining gap is a legacy→core
  gloss/translation fixture assertion. Android builds remain unverified here (SDK/NDK present, no
  rustup Android targets); credential/device smokes unchanged.
- **Done:** session Markdown export (core builder, bridge command, UI route), backup format guards,
  sync decision policy + `sync.decide` (used by `syncNow`), checked-in language catalog with Rust
  lookup, prompt catalogue + seeding, pure reminder/onboarding decision helpers, the core
  reminder route used by the store, the onboarding decision used by the layout redirect, and now
  the whole-database export/restore flow.
- **Database backups:** `FileSystemSink` and `DatabaseFile` ports; `export.database` (dated name,
  format checks, `fs.save`), two-step `restore.pick`/`restore.confirm`/`restore.cancel` with the
  staged backup held in `Core`; bytes cross as base64 host calls. Native rusqlite import uses
  SQLite's online backup (no replaced file under open connections) and migrates old snapshots;
  the web host reuses `restoreSqliteBytes`. Data Settings use the core path under `useCore('export')`.
- **Verified:** 8 portability unit tests (secrets boundary, foreign-file rejection, staging and
  counts), 3 native snapshot tests (release v9 fixture → schema 12, export → fresh DB → re-export
  round trip), `cargo test --workspace`, clippy, svelte-check (0 errors), production build,
  boundaries and SPDX.
- **Language data:** `LanguageDataInstaller` port + `RunLanguageDownload` sequence the missing
  STT/voice/explanation-voice parts, fold worker progress into one figure and emit
  `download_progress`; `language.download`, `language.cancel_download` and
  `language.download_progress` are wired, the driver host calls keep bytes/workers local, and the
  existing progress bar reads the same store. `refreshLanguageData` now takes pending/readiness
  from `language.plan`; byte fields are `u32` so wasm never hands the driver a `bigint`. The
  checked-in catalog carries per-voice assets, so the planner sums them, dedupes URLs shared by the
  target and explanation voices, and keeps `transfer` below `storage` for compressed files
  (Japanese G2P). `voiceAssets` moved into `languages/voices.ts`; `assets.ts` is gone.
- **Verified:** the asset-level planner tests (shared model counted once, installed target still
  shares, Japanese transfer < storage), 3 download session tests (order/weights, skip installed,
  failure state), `catalog:check`, the browser storage check asserts `language.plan` bytes; all P7
  gates above plus wasm rebuild, `test:storage`, `test:practice`, workspace tests/clippy,
  svelte-check, build and boundaries.
- **Sync ports (P7):** `onspot-ports::sync` defines `RemoteSnapshot`, `SyncAccount`, `SyncProvider`
  (native/wasm variants), `OAuthBroker` and a narrow `SyncStore`; `HttpClient::send_bytes` carries
  binary bodies. `onspot-app::sync::run_sync` owns probe → compare → decide → upload/download, rejects a
  foreign/corrupt remote before importing it, and returns `completed`/`replaced_local`.
  `onspot-adapter-sync-webdav` (PROPFIND/MKCOL/PUT/GET, Basic auth, etag normalization) and
  `onspot-adapter-sync-drive` (appDataFolder, resumable upload, 401 refresh-retry) are behind the
  port. The bridge adds `sync.connect/account/disconnect/now`, `http.sync` (base64 binary HTTP),
  `oauth.access_token/connect/account/disconnect` shims, and a `RecordsStore`-backed `SyncStore`.
  `syncNow` and the WebDAV/Drive providers' connect/disconnect run through the core under
  `useCore('sync')`; `connectSyncCore`/`accountSyncCore`/`disconnectSyncCore` are in
  `core-client/sync.ts`.
- **Verified:** 9-case `syncDecisions.json` golden (decision table incl. both explicit choices),
  6 core `run_sync` tests, 8 WebDAV + 8 Drive adapter tests, `bun run test:sync` (Chrome + an
  in-memory WebDAV server with CORS: connect, upload, no-op, local edit + touched remote → needs-choice,
  explicit download restores, corrupt remote rejected before replacement), and
  `bun run test:sync:desktop` (release Tauri app under Xvfb + WebKitWebDriver against the same
  fixture: native SQLite export, plugin-HTTP WebDAV, rusqlite online-backup restore, foreign
  remote refused). `bun run test:portability` covers export → fresh context (wipe) → restore →
  history/Markdown intact, the fresh-database setup guide skip, and a due reminder reaching a
  stubbed system notification. `bun run test:portability:desktop` drives the real Tauri buttons and
  native GTK Save/Open dialogs under Xvfb/xdotool and verifies an exported setting returns. The
  web sync check now forces a real divergence (local write plus touched remote). Workspace tests,
  clippy, svelte-check 0 errors, build, boundaries, SPDX.
- **Driver host wiring fixed:** `getCoreClient` now installs the one `createCoreHost` and answers
  every `host_request` (`http.sync`, `fs.*`, `db.*`, `oauth.*`, language downloads, practice).
  Before this, only the practice store installed it, so sync/export/language could hang on a
  screen that had not booted Practice. The Tauri/Android shell also boots the core at startup so
  the host is ready before the first feature screen.
- **Desktop capability fixed:** the default capability granted `dialog:allow-save` but not
  `dialog:allow-open`, so **Restore .sqlite** was rejected before a picker appeared. Added the
  permission; the dialog's dynamic scope then lets `fs.readFile` read the chosen path.
- **Planner partial caches fixed:** `LanguagePlanInput.cachedAssets` carries the cached asset
  URLs, so the core prices only the missing files instead of the whole part. This closes the last
  known language-planner parity gap; a Rust test covers a voice whose shared model is cached.
- **Still open:** only the Drive smoke (needs real Google credentials; explicitly out of scope
  here).
- **Deviation recorded in `decisions.md`:** OAuth stays driver-side behind the `OAuthBroker` shim
  (client ids remain `VITE_GOOGLE_CLIENT_ID_*`), and reminders keep the current driver scheduler;
  the core carries the decision logic, not the platform I/O.
- **Environment:** `/mnt/data` hit 100% during the workspace test; removed the stale duplicate
  `src-tauri/target` (14 GB) and `target/debug/incremental`. Commit `e0515ed` holds P5/P6;
  P7 is uncommitted.

## Hexagonal migration: P6 complete (2026-11-12, branch `refactor/hex-arch-p0`)

- **P6 is implemented end-to-end:** device-local ledger math, live-header/refusal parsing,
  published Groq tables, display formatting, deterministic monitor, bridge snapshot/warning event,
  and the Settings/practice rewire behind `useCore('usage')`.
- **Coverage:** 48 captured goldens/interop/unit assertions across rate limits, limits, format,
  ledger and monitor behavior; browser gate now asserts `usage.snapshot` and the core-backed
  monitor store produce LLM meters.
- **Formatting decision:** grouped/compact/relative strings still use the driver's `Intl`; the
  core owns duration/quantity/portion/reset text. No locale package was added in P6.
- **External gaps:** live-key meter comparison and a desktop-webview usage-page smoke need a real
  provider key/device; physical Android remains unavailable. Core and web paths are verified.
- **Next:** run the external smoke when a key/device is available, then P7 (sync/export).
- **P5 status:** code-complete except the same live-key hover/restart smoke; P5/P6 work is
  uncommitted.

## Hexagonal migration: P5 started## Hexagonal migration: P5 started — insights aggregation ported (2026-11-12, branch `refactor/hex-arch-p0`)

- **Committed:** P4 is `74db35c` (`P4: port the LLM evaluation pipeline to the Rust core`).
- **P5 start:** `onspot-app::insights` now ports `src/lib/insights.ts` (`computeInsights`) with the
  same grouping (`category|normalized label`), worst-severity promotion, style exclusion, orphan
  filtering and newest-first occurrences. A captured golden passes.
- **Translation prompt:** `llm-openai::translation_prompt` ports the v3 schema, rules, French
  contrastive example, language guidance and chat messages; six language-pair goldens pass.
- **Translations path:** `llm-openai::translation` parses/validates the v3 reply; the bridge
  `translations.ensure` persists the set and emits `translations_ready`; the practice store uses it.
- **Insights path:** `insights.build` aggregates through `HistoryStore`/`RecordsStore` and the
  Insights page consumes it behind `useCore('insights')`.
- **Glosses/phrases:** `llm-openai::gloss` ports word-meaning and selected-phrase prompts/parsing
  (including optional POS); `glosses.ensure` and `phrases.ensure` persist with the legacy cache key
  and emit readiness events. The practice store coalesces identical in-flight jobs; the browser
  check verifies two identical requests make one provider call.
- **Smoke:** `test:practice` now also generates translations and builds insights on the core path.
- **Next:** translation prompt v3/parsing and the translation use case; glossary prompts/parsing
  with coalescing; phrase meanings; bridge commands/events; rewire the hover/translation/Insights
  data paths; cache interop and smoke.
- **Gates:** cargo fmt/clippy/test workspace green after the insights slice. P5 work is uncommitted.

## Hexagonal migration: P4 complete in code (superseded; committed `74db35c`) (2026-11-12, branch `refactor/hex-arch-p0`, uncommitted)

- **LLM pipeline:** `llm-openai` now holds byte-identical prompt rendering, JSON repair,
  `stripThinking`, extraction, evaluation parsing, explanation composition/markup and the
  Japanese/Persian guidance. The prompt matrix golden covers 3 modes × 6 levels × 3 languages ×
  2 instruction languages.
- **Ports:** `HttpClient` and `LlmProvider`; `OpenAiEvaluator` performs the OpenAI-compatible call,
  validates/repairs JSON and owns the token-bucket pacing over `Clock`. The host adds the API key
  and performs HTTP; the core never sees it (ADR-010).
- **Use cases:** `EvaluateAttempt`, `TestLlmConnection` and `EvaluatorPort` in
  `onspot-app::evaluation`; `RunPracticeSession` uses the Rust evaluator. The bridge exposes
  `evaluation.test_connection`; Settings' connection test branches to it.
- **Events:** `evaluation_finished { ok }` joins the P3 catalog.
- **Deliberate boundaries:** provider/model catalogs and DeepSeek balance stay driver-side until
  P6/P7; pacing learns only the configured per-minute bucket here (header learning belongs to the
  P6 ledger). Desktop uses the Tauri HTTP plugin, web uses `fetch`.
- **Verified:** 109 prompt-matrix cases, parse/explanation/repair/extract goldens, pacing and
  evaluator tests; cargo fmt/clippy/test workspace; `bun run check`/build; boundaries; SPDX 337;
  `test:practice` full loop + connection test; `test:storage`; Tauri build; desktop connection test
  via WebKitWebDriver; Android `cargo check`.
- **Not verified:** a live provider key/reply (only stubbed) and physical Android. No commit.

## Hexagonal migration: P3 complete in code## Hexagonal migration: P3 complete in code; media smoke needs models (2026-11-12, branch `refactor/hex-arch-p0`, uncommitted)

- **Core loop:** `RunPracticeSession` owns the full state machine, prompt choice/generation,
  persistence, resume/open, session writes, playback intents and the event snapshot. Ports are in
  `onspot-ports`; DSP is in `onspot-dsp`; ADR-009 records the decisions.
- **Bridge:** `practice.*` commands, `core.host_reply`, and a request/response host channel let the
  same Rust ports call capture/STT/evaluation/prompt code on wasm and Tauri. The driver owns the
  250 ms interval and calls `practice.tick`; the core owns the 60 s deadline.
- **Adapters:** `onspot-adapter-native-stt` wraps the plugin's whisper.cpp engine. The Tauri host
  shim still uses the existing plugin path, so one model cache is kept.
- **Svelte:** `stores/practice.ts` branches on `useCore('practice')`, maps snapshots into the existing
  view shape, and keeps P5 translation/gloss fields while they remain driver-side.
- **Fixed:** dev probe/storage check each booted a second wasm core and replaced the event sink;
  both now share `getCoreClient` (the fixture check uses a separate module instance).
- **Verified:** cargo fmt/clippy/test workspace (28 app tests including four races + event stream);
  `bun run check` 0 errors (9 pre-existing About warnings), production build, boundaries, SPDX 324,
  `bridge:types`, `bun run test:practice` in Chrome, `bun run test:storage`, `tauri build
  --no-bundle`, 15 s Xvfb launch, Android `cargo check --target aarch64-linux-android`.
- **Smoke detail:** the web check stubs Groq STT/chat and persists a real attempt. The desktop
  release recorded 4.1 s through a PipeWire null source, ran native whisper.cpp + a local LLM stub,
  and persisted attempt `attempt-…` with its correction. Not verified: human-quality transcription/
  TTS listening and a physical Android run. Committed as `baa6f5f`.

## Hexagonal migration: P3 started; P2 complete (2026-11-12, branch `refactor/hex-arch-p0`, uncommitted)

- **P3 map:** `docs/architecture/practice-loop-map.md` maps every `practice.ts` export/caller/state
  write to a P3 use case, port, view adapter, P5 or P7 destination; proposes
  `RunPracticeSession`, the event snapshot, stable error codes and the four race tests. Posted for
  phase re-approval; proceeding unless the owner objects. `practiceSession.ts` stays as the
  sample/live view context.
- **P3 DSP done:** `onspot-dsp::speech` now owns `is_silent`, `cap_words` and
  `MAX_ATTEMPT_WORDS`; `crates/onspot-dsp/tests/golden.rs` passes every P0 silence/cap fixture.
- **Records:** `RecordsStore` in `onspot-ports` and `SqlRecordsStore` in repo-sql cover the rest of
  `SqlDatabaseAdapter`: prompt filtering/CRUD, full sessions and attempts (JSON translations,
  follow-up and word glosses with the legacy tolerant parse), corrections replacement, audio,
  prompt submissions and sync metadata. Domain records live in `onspot-domain/src/records.rs`.
  Round-trip and v9-fixture reads are in `crates/adapters/repo-sql/tests/repositories.rs`.
- **Hosts:** `HostAdapters.records` is populated by both the wasm bridge and Tauri setup, ready for
  P3; this adds no bridge commands, which stay in the phases that own those use cases.
- **Web fixture gate:** `CoreStorageCheck` reads `onspot-v0.2.4.sqlite` through Vite's `?url`, opens
  it in an in-memory sqlite-wasm DB, passes a JS SQL host to `init_core_wasm`, and asserts the Rust
  migration reaches schema 12 with 2 sessions / 3 attempts / 1 correction. Then it re-inits over OPFS
  for the existing browser contract. `bun run test:storage` passes and still checks reload
  persistence, history writes and the secret-leak regression.
- **Typed settings:** deferred to P7 by ADR-008 because defaults/merge depend on the language,
  provider and voice catalogs. P2 owns the persisted rows; the store calls `settings.*`.
- **Deploy provisioning:** `.github/workflows/pages.yml` and `cloudflare.yml` install the locked
  wasm-bindgen CLI and run `bun run bridge:wasm` before Vite; `scripts/cf-deploy.sh` does the same
  when the package is missing. Desktop/Android keep using the Tauri transport.
- **Verified:** cargo fmt/clippy/test (including the new repositories tests), `bun run check` 0
  errors (9 pre-existing About warnings), `bun run build` with no fixture/probe in `build/`,
  boundaries, SPDX 306. `bun run test:storage` passed.
- **Tauri build:** npm `@tauri-apps/*` aligned to the resolved crates; `bunx tauri build
  --no-bundle` succeeds and produced `target/release/onspot`. Android/NDK and the wasm target are
  absent here, so the bridge package was not rebuilt locally. Committed as `baa6f5f`.


## Hexagonal migration: P2 completed on both drivers (2026-11-12, branch `refactor/hex-arch-p0`, uncommitted)

- **Web SQL host:** `init_core_wasm` takes an optional `{ execute, select, batch, close }` host built by
  `core-client/sqlHost.ts` over `getDatabaseAdapter().driver()`; `WasmSqlDriver` awaits the JS promises
  and runs the same Rust migration/stores. `dispatch` is async; Tauri's `core_command` and both wasm
  exports return promises. Ports and stores have native `Send + Sync` and wasm `?Send` flavours
  (ADR-007); repo-sql's rusqlite driver is behind the default `native` feature.
- **Browser proof:** `bun run test:storage` starts the dev server with `VITE_CORE_BACKEND=core`, drives
  real Chrome with `playwright-core`, and waits for the dev-only `CoreStorageCheck`: Rust migration,
  `settings.set/get/list`, `history.list/search`, a rename+delete cycle, a secret that must not appear
  in `settings.get` or a whole-db export, then a reload where the setting is still present. Passes.
- **Screens:** Settings reads/writes its rows through `settings.*` (with a logged legacy fallback if
  the bridge is unavailable); History loads, searches, renames and deletes through `history.*`.
  `FEATURES_WITH_CORE` now includes `settings`/`history`, and an unset `VITE_CORE_BACKEND` defaults to
  `core`; `legacy` is still selectable. Secrets moved behind `core-client/secrets.ts`
  (`localStorage`, same key names) with the store API unchanged.
- **Not ported:** the typed `AppSettings` defaults/merge document still lives in `stores/settings.ts`
  (it now calls the bridge for rows); language/voice normalisation stays with the language registry.
  The schema-9 fixture is migrated on rusqlite but not separately through the web shim; the browser
  check uses a fresh OPFS database. `tauri build` and Android were not run.

## Hexagonal migration: P2 storage foundation (2026-11-12, branch `refactor/hex-arch-p0`, uncommitted)

- **Schema:** `crates/adapters/repo-sql/src/schema.rs` holds migrations 1–12 verbatim (`SCHEMA_VERSION`
  12); `migrate.rs` creates `schema_migrations`, applies each missing version with its row in one
  `batch` transaction (sequential fallback when a driver has none) and reuses the legacy quote-aware
  splitter.
- **Driver:** `RusqliteDriver` (rusqlite 0.32 `bundled`, one mutexed connection, 5 s busy timeout,
  `foreign_keys = ON`, transactional `batch`). ADR-005 records why 0.32: `libsqlite3-sys` is
  `links`-pinned and plugin-sql locks 0.30; 0.37 would have downgraded sqlx. The plugin stays
  registered until P8 and both paths open the same file.
- **Ports/stores:** `SqlDriver`, `HistoryStore`, `SettingsStore` in `onspot-ports`;
  `SqlHistoryStore`/`SqlSettingsStore` in repo-sql; session setup JSON parsed with the legacy
  completeness rule; delete cascades through the FK. BYOK keys are filtered from
  `settings.list`/`get` even if a restored file contains the prefix.
- **Commands/events:** `history.{list,search,rename,delete}`, `settings.{list,get,set}` with ts-rs
  types, `settings_changed`/`history_changed` events, and `BridgeState` booted with the native
  stores in `src-tauri` setup (host `onspot.db`). The dispatcher stays sync and drains the async
  services with `futures::executor::block_on`.
- **Fixture/tests:** `crates/adapters/repo-sql/tests/fixtures/onspot-v0.2.4.sqlite` (synthetic
  schema 9: 2 sessions, 3 takes, prompt, correction, audio, settings, sync row; source `v9.sql`).
  Tests cover fresh install, v9 → 12 with row counts and pre-10 `setup NULL`, `integrity_check`,
  `foreign_key_check`, settings/history round trips and cascade. Search: 10 captured cases from the
  extracted `src/lib/utils/historySearch.ts`, replayed in Rust; ADR-006 lists the JS-vs-Rust regex
  gaps (lookaround/backrefs, Unicode `\b`).
- **Verified:** cargo fmt/clippy/test (repo-sql 4 integration + 5 unit, app search golden + settings
  filter), `bun run check` 0 errors (9 pre-existing About warnings), build, boundaries, SPDX 298,
  golden + typegen byte-identical over two runs.
- **Not done (honest gaps):** the web host SQL shim and a browser test harness; typed
  `AppSettings` defaults/merge; `SecretStore`; the Settings/History Svelte stores still use the
  legacy adapter (default unchanged); prompt/gloss/translation/usage repositories; Android build;
  no commits.

## Hexagonal migration: P1 bridge spine complete (2026-11-12, branch `refactor/hex-arch-p0`, uncommitted)

- **Core:** `onspot-app` owns `Core` (config, sinks, sequence), `UiEvent` (`pong`, `error`) and the
  `EventSink` trait; `onspot-bridge` re-exports them (ADR-004) and owns the dispatcher, `BridgeError`
  (`bridge.unknown_command`, `bridge.invalid_payload`, `bridge.serialize_failed`) and the
  `bridge.v1` handshake (`InitResponse`). `core.ping` echoes `note` and emits `Pong`.
- **Transports:** wasm-bindgen exports (`init_core_wasm`, `dispatch_wasm`) with JSON-compatible
  serialization, and a Tauri `Channel<Value>` sink; `src-tauri` registers pass-through
  `core_init`/`core_command` and manages `BridgeState`. Same response shapes on both sides.
- **Driver:** `src/lib/core-client/{backend,transport}.ts`, generated `types.gen.ts` +
  `bindings/` (ts-rs), and `CoreBridgeProbe.svelte` mounted only when `import.meta.env.DEV`.
  `bun run bridge:types` regenerates (byte-identical); `bun run bridge:wasm` builds the gitignored
  `static/core-bridge/` package (wasm32 + wasm-bindgen 0.2.130).
- **Verified:** web probe in headless Chrome (`init bridge.v1 · app 0.2.4 · seq 1`; `ping … seq 2 ·
  note dev probe`; `events pong → pong`); desktop probe through Xvfb + WebKitWebDriver
  (`core bridge · tauri`, same values); the probe is absent from `build/`; bridge type exports are
  byte-identical over two runs; cargo fmt/clippy/test, bun check 0 errors (9 pre-existing About
  warnings), build, SPDX 284, boundaries, coupling matrix 232 files.
- **Not verified:** an Android build (no target/NDK pass here; the bridge's Tauri feature uses only
  `Channel`, which is cross-platform); a clean clone's dev probe reports the wasm package missing
  until `bun run bridge:wasm`. No commit yet.

## Hexagonal migration: P0 complete (2026-11-12, branch `refactor/hex-arch-p0`, uncommitted)

- **Workspace:** the root `Cargo.toml` (resolver 2) joins `crates/onspot-{domain,ports,app,dsp}`,
  `crates/adapters/{llm-openai,repo-sql,sync-drive,sync-webdav,native-stt}` (packages
  `onspot-adapter-*`), `bindings/onspot-bridge`, `src-tauri` and `src-tauri/plugins/speech`. The
  release profile moved to the root (Cargo ignores a member's), the host linker pin moved to
  `.cargo/config.toml`, the nested `src-tauri/Cargo.lock` was deleted, and `src-tauri` was
  rustfmt-normalised once (10 files, wrapping/indentation only). Every crate has SPDX, a smoke test
  (verified: 1 passed each) and path dependencies that encode the allowed direction.
- **Docs:** `docs/architecture/{hexagonal-blueprint,PORTS,BRIDGE,DRIVER-GUIDE,coupling-matrix}.md`
  and `adr/001-crate-layout.md`, `adr/002-core-backend-toggle.md`, `adr/003-golden-fixtures.md`.
- **Guards:** `scripts/check-boundaries.mjs` (cargo tree for the four core crates + TypeScript layer
  warnings, `--strict` ready), `scripts/coupling-audit.mjs` (222 files; top offenders
  `sync/google/oauth.ts` 18, `platform/pwa.ts` 17, `FeedbackPanel.svelte` 13; 0 adapter→component
  imports), `scripts/capture-golden.mjs` (5 modules, 33 cases under `crates/**/tests/golden/`).
- **Scripts:** `bun run lint:boundaries`, `bun run audit:coupling`, `bun run golden:capture`; new CI
  job `.github/workflows/architecture.yml` (boundaries, stale matrix, fixture diff, fmt, clippy, test).
- **Audit corrections:** `stores/practice.ts` is 1,757 lines (not ~1,453); `practiceSession.ts` is a
  39-line Svelte context helper, not orchestration; `prompt.ts` owns the schema/messages and
  `languageGuidance.ts` only language rule text; `processing.ts` is the shared requirement source for
  Settings and the Practice gate; the schema is at 12 while v0.2.4 ships 9 (the fixture must cover
  both); `src/` is ~49,400 lines across 222 files; Rust is 783. Details: blueprint "P0 audit corrections".
- **Verified:** `cargo check --workspace`, `cargo fmt --all -- --check`, `cargo clippy --workspace
  --all-targets -- -D warnings`, `cargo test --workspace`; `bun run check` 0 errors (9 pre-existing
  warnings in the uncommitted `routes/about/+page.svelte`), `bun run build`, `bun run spdx:check`
  (271), boundaries, coupling `--check`, fixtures byte-identical over two runs. `bun run tauri dev`
  was not launched (no display here); `cargo check -p onspot` covers the shell.
- **Not done:** no commit yet on the new branch; `VITE_CORE_BACKEND` is documented and typed only
  (no runtime reader until P1); the SQLite fixture databases at schema 9 and 12 are P2 work.

## About page replacement (2026-11-11, uncommitted)

- `/about` now uses the paper/stationery prototype; the separate `/about-preview` route was deleted.
  The page has one internal scroll container under `AppHeader`, with the phone bar at the bottom.
  The reveal observer is rooted to that scroller and marks the initial viewport before hiding
  anything; the footer uses a `-2%` bottom margin so it can still reveal.
- **Copy corrected:** audio is transcribed on-device **or** by the cloud speech provider the learner
  chooses; the transcript goes to the chosen LLM, not the recording. The page says generated prompts
  are shared by default and can be turned off in Settings → Data, and names AGPL-3.0-or-later.
- **Paper and dark mode:** large sheets use `--card` plus the published `--paper-key` texture (not
  the lighter raised-key brown); small taped cards and the repo card use `--key`. Tapes use the
  existing `tape-crepe.webp` / `tape-grain.webp` textures. Dark mode follows the app's surface ladder.
- **Type:** Source Serif 4 for the hero, headings, body, steps, scope lists and notes; mono for
  labels, numbers, tape tags and the colophon.
- **Motion:** all transitions are transform/opacity only. Box-shadow, background, border and colour
  transitions were removed; the hero tilt is compositor-promoted. Steady headless scroll at 60 Hz
  measured ~58 fps with no long frames after the reveal; 120 Hz hardware was not available here.
- **Verified:** `bun run check` 0/0, build, SPDX 257, `git diff --check`; Chromium at 1280×900 and
  390×844 in light/dark: one scroller, no horizontal overflow, header above/below correctly, all six
  reveals reached, no console errors. The light/dark hero and lower dark card sections were inspected
  in screenshots.

## Prompt contributions, Russian fallback, short prompts (2026-11-11, uncommitted)

- **Russian prompts without a model:** `promptCatalogue.ts` now carries 8 `ru` entries beside the
  English ones, so choosing Russian shows a real Russian prompt even when no LLM is configured.
  Verified in the app: `ru-morning-routine` appeared with no English-fallback note. Other
  instruction languages still depend on generation (or show English).
- **Short generation:** `promptTopic.ts` asks for a 5–6 word task, rejects more than 6 words, caps
  the task at 140 characters (title 50), and still rejects wrong-script/repeat answers. Existing
  stored prompts are untouched.
- **Visible failures:** when a model is configured but prompt generation fails, `requestPrompt()`
  shows a toast with the reason before falling back. Without a model the English note remains.
- **Outbox + opt-out sharing:** migration 12 adds `prompt_submissions` (prompt-only payload: title,
  text, both language codes, level, mode, createdAt, attempts/error). `practice/promptSubmissions.ts`
  queues every generated prompt unless the learner turns **Settings → Data → Share generated
  prompts** off (it is on by default), uploads up to 20 at a time, retries with backoff, and forces
  a retry on `online`. Prompts generated while it is off stay local; re-enabling drains the outbox
  but does not backfill them. Queueing and flushing also wait for `settingsReady`, so a stored
  opt-out is applied before any upload. No transcripts, recordings, corrections, keys or device ids
  leave.
- **Server: deployed.** `server/prompt-submissions/` is a Cloudflare Worker + D1 ingest service
  (`POST /`, `GET /health`) with validation, CORS and SHA-256 content dedupe, storing no IP. Live at
  **https://onspot-prompt-submissions.khizardevelops.workers.dev**; D1 `onspot-prompts`
  (`0f2fd610-3719-4fb6-bdc7-9db4191a1a65`, APAC). The folder was migrated from `wrangler.toml` to
  `cloudflare.config.ts` (`cf`, Wrangler bundler); `cf deploy` works. The app defaults to that URL and
  `VITE_PROMPT_SUBMISSIONS_URL` overrides it. Rows are `pending` for review and never served.
- **Retrospective POS:** historical glosses now gain part-of-speech labels without losing their
  translations. The DB parser preserves `pos`/`posSections` (it used to drop both on reload); when
  `showWordPos` is on and a section has no labels, `ensureWordGlosses` re-requests only the hovered
  section with POS and merges it. It never gloses a whole session or the history. `posSections`
  remembers a blank answer so it is not paid for again. The tooltip only shows POS while the setting
  is on, and `AttemptCard` no longer gates it on `llmConfigured`.
- **Verified:** check 0/0, build, SPDX clean; migration 12 on a pre-12 DB and a fresh DB; Russian
  catalogue count 8; no-model Russian prompt; generated-Spanish/English behaviour unchanged;
  Worker handler (valid, duplicate, no-consent, overlong, bad level, health, preflight); live Worker
  health, ingest and duplicate against production D1 (test row deleted); app outbox (off = 0 queued,
  blocked ingest left 1 pending, online event flushed it) and the Settings toggle persisted;
  historical gloss `Je mange...` gained `verb`, tooltip read `eat / verb`, and both survived reload.
  Payloads contained only the listed fields. After the opt-out default and 6-word cap: check 0/0,
  build and SPDX clean; no browser run.

## Instruction-language prompt catalogue + generation (2026-11-10, uncommitted)

Prompts are no longer English text translated at session start. They are written in the language of
instruction from the start, by one of two sources:

- **Catalogue:** `src/lib/practice/promptCatalogue.ts` holds the bundled English and Russian
  prompts keyed by `instructionLanguage`; the Japanese- and Persian-specific topics are tagged with
  `targetLanguages`. `LanguageDefinition.prompts` and `LanguagePrompt` are gone.
- **Generation:** `adapters/llm/promptTopic.ts` asks the learner's LLM for `{ title, text }` in the
  instruction language, with the target language, level, mode and recent titles to avoid. It
  validates length, rejects a wrong-script answer (`couldBeWrittenIn`) and exact repeats.
- **Selection:** `stores/practice.ts` `requestPrompt()` (async, guarded by a request counter) tries
  generation first when an LLM is configured, stores the result with `category: 'generated'`, then
  falls back to stored prompts for the pair, then English catalogue entries with
  `promptEnglishFallback: true` (the bar says "Shown in English: …"). Prompts only change between
  takes. `nextPrompt()` and `newSession()` start a request; a late answer cannot replace a newer
  prompt or one from a session opened meanwhile.
- **Storage:** migration 11 adds `prompts.instruction_language TEXT NOT NULL DEFAULT 'en'` (backfills
  legacy English rows). `Prompt.instructionLanguage`, `listPrompts(language?, instructionLanguage?)`,
  the SQL selects/upserts and the legacy JSON import are updated. Seeding is per target **and**
  instruction language; catalogue ids are the row ids, so seeding is idempotent.
- **Instruction-language change:** a draft asks for a new prompt in the new language; a session with
  takes keeps its recorded prompt and uses the new language from the next prompt on.
- **Removed:** `promptDisplayText`, `translateCurrentPrompt`, `translatePromptText`, the sample
  session field.
- **Verified:** check 0/0, build, SPDX 254; migration 11 on a pre-11 SQLite DB; catalogue seeding
  (at the time: es 0, en 8, ja 11, fa 11; Russian added later); generation through the real adapter against a local
  OpenAI-compatible stub; in the app: generated Spanish prompt, stored-Spanish reuse with no model,
  English fallback with its note, and the generated row still present after reload. No live Groq
  call (no key configured).

## Current State

**Six planning ideas build again, with the batch's defects fixed (2026-11-10, uncommitted):**
`@lucide/svelte` v1 no longer exports brand icons, so `/about` now draws the GitHub and X marks
as inline SVG snippets; the optimizer failure that broke `/about` preloading and `/welcome/` HMR is
gone. The `theme`, `zoom` and `textSize` stores read their initial value through a plain const, so
the four `state_referenced_locally` warnings are gone. Prompt translation resets to the source
language when no translation is needed, also runs when a session is opened or the app starts, and
ignores a late answer; JSON backup restore keeps `freeflow` sessions; Settings' About link follows
the app's base path. `check` 0/0, build, SPDX 252. Prompt translation verified live against
Groq: English→Spanish on instruction-language change, reset to English, and startup translation
after reload all work.

**Six planning ideas implemented (2026-11-10, uncommitted):** all ideas requested by the user
from `docs/planning/ideas.md` are now shipped and archived in `docs/planning/archive/ideas.md`
under the 2026-11-10 heading.

1. **About page (`/about`):** dedicated route at `src/routes/about/+page.svelte` with the
   app's aims, what it can/cannot do, an AGPL-3.0 note, GitHub repo link and
   `x.com/khizardevelops` link. Added to the top-nav (Info icon) and hamburger menu. The old
   `WhatOnspotDoes` block was removed from Settings and replaced with a link row to `/about`.
   `+page.ts` marks the route as `prerender = true`. `pageHref('/about')` builds the href from
   `resolve('/')` without calling `resolve('/about')` to avoid SvelteKit typed-route constraint.

2. **Language-aware prompts:** (superseded 2026-11-10 by the catalogue + generation work above)
   `PracticeState` carried `promptDisplayText` (the prompt text
   translated into the instruction language). `nextPrompt()` calls `translateCurrentPrompt()`
   in the background; a new `setInstructionLanguage()` export (used by Settings instead of raw
   `setSetting`) re-translates when the language changes. `PracticeScreen` shows
   `promptDisplayText || prompt.text`. English is the seed language (no-op). Falls back silently.
   `translatePromptText()` is a new export from `adapters/llm/glossary.ts`.

3. **Dynamic follow-up font size:** `ExplanationText.svelte` uses `fitFontSize` to compute a
   length-based scale clamped between 12 px and 22 px and stored as `--follow-up-font-scale`.

4. **Part-of-speech in word tooltips:** `showWordPos` boolean setting (default `false`). When on,
   `generateSectionGlosses` requests a `pos` object from the LLM alongside glosses. POS is stored
   in a new optional `pos` array in `TextGlosses` and shown as the detail line in the hover label
   (`transcriptMeanings.svelte.ts` `#wordLabel`). The toggle sits in Settings → Language →
   Show part of speech in word tooltips. `CHOICES.mode` and the Settings mode selector now include
   `'freeflow'`.

5. **Free-flow speaking mode:** `RunMode` gains `'freeflow'`. The mode selector bar and Settings
   Default mode dropdown include the new option. In free-flow: the prompt area shows "Speak freely
   — say anything you like" (muted italic); the evaluation LLM prompt omits the topic line and
   instead asks the model to assess coherence and substance; the follow-up is an open question
   about what they said. History shows "Free Flow" for such sessions.

6. **TypeScript:** `tsc --noEmit` is clean (0 errors) after all changes.

## Current State

**Native Supertonic is measured and planned, not built (2026-11-10):** on identical sentences at
8 steps, native sherpa-onnx at 2 threads needs 0.33 s of computing per second of speech on the laptop
(WASM 1.68) and 0.51 s on the S24 FE (WASM 1.87). The Tauri apps still run Supertonic as WASM. The
plan, results and traps are in `docs/prompts/native-supertonic-voices.md`; no app code changed.

**Floating surfaces and sheet motion fixed (2026-11-08, uncommitted):** neo's menus, select lists and
tooltips open in place at every interface scale (`utils/floatingZoom.ts`, `.neo-tooltip` in
`app.css`); the Feedback sheet rises in 420 ms and settles from the finger's speed; the Practice
page no longer freezes at fractional widths. Details in `decisions.md`.

**Voice loudness is leveled (2026-11-08, uncommitted):** every on-device clip (read-backs, long
texts and explanations piece by piece, voice samples, the Settings preview) is brought to −20 LUFS
(BS.1770) and peak-limited at −1 dBFS when it is made, in `processPcm`. Cloud clips are not.
Details in `decisions.md`; numbers in `docs/benchmarks/tts.md#loudness`.

**Every on-device-voice language offered (2026-11-08, uncommitted):** 35 study languages and 35
languages of instruction (every code in `VOICES_BY_LANGUAGE`; Urdu and Bengali got Piper voices:
Fasih, Aegis, Google — voice check 3/3), built
from one table, `LANGUAGE_FACTS` in `languages/index.ts` (names, CC-MAIN-2026-43 web share,
Whisper name, writing, direction). French, Japanese and Persian keep hand-written definitions;
the rest come from `requestedLanguage()` (Whisper small, general prompts, sample sentence as
preview, Supertonic F1 or the first voice as default). Japanese is now offered; Persian read-back
can run on the device (Piper Amir default). `defaultInstructionLanguageFor` (English, or Russian for
learners of English) is used on load and on language change. `languages/support.ts` +
`LanguageSupportNotice.svelte` warn in Settings (Language, and Text-to-speech) when the configured
engines cannot handle a selected language. `segments.ts` ends sentences at `।`/`॥`, Urdu `۔` and the Greek
question mark (U+037E); `words.ts` splits Chinese with a `zh` segmenter. The first-run picker
got search and scrolling (but it never opens: settings always load a language). Verified in
Chromium on the dev server (lists, notices for four configurations, the phone select, Korean and
English switches); check 0/0; SPDX.

**Sessions keep their setup; voices remembered per language; popup under zoom (2026-11-08, uncommitted):**
- `Session.setup` (schema migration 10, `sessions.setup` JSON): studied + instruction language,
  `ttsMode`, read-back and explanation voice, pace. `practice/sessionSetup.ts`
  (`setupFromSettings`, `parseSessionSetup`, `usableSetup`, `inferSessionSetup` for sessions from
  before: take voice → language, transcript letters, translations/gloss keys → instruction).
  `practice.ts`: new sessions record it; `openSession` puts it back into Settings (toast when the
  languages change) and stores an inferred one; `keepOpenSessionSetupCurrent` saves later changes
  (800 ms debounce); `hydrateLatestSession` reopens the newest session only when its languages
  equal Settings' (startup never changes languages). Backups carry it (`export.ts`).
- `settings.ts` `targetVoiceByLanguage` / `explanationVoiceByLanguage`, kept by `setSetting`
  (`withRememberedVoices`): a language change brings back that language's last voice; read-back
  falls back to the language's default, an explanation voice stays empty for a by-ear choice.
- `WordGloss.svelte`: floating-ui under CSS `zoom` (`zoomedPlatform`): label size in zoomed px,
  gap/padding × zoom, result ÷ zoom. Was up to 63 px off at 125 %.
- Verified in Chromium (`tools/session-setup-check.mjs`, `tools/hover-check.mjs` at 80/100/125/150 %,
  390 and 1280 px); check 0/0.

**Arabic-script text and the follow-up's language (2026-11-08, uncommitted):** Noto Naskh Arabic is
bundled (`@fontsource/noto-naskh-arabic`, 400/700, Arabic subset) and backs `--font-sans`,
`--font-serif`, `--font-mono` and `--neo-font-family`; `--font-persian` became
`--font-arabic-script` (the same face, no Vazirmatn). `segments.ts` exports `SENTENCE_END_MARKS`,
`CLAUSE_END_MARKS` and `endsSentence`, used by `explanation.ts` (`asSentence`),
`correctedPassages.ts` and `speechPieces.ts`. `languages/textLanguage.ts` `couldBeWrittenIn`
(scripts per language in `LANGUAGE_FACTS.scripts`); `evaluate.ts` drops a follow-up whose question
is not in the studied language; the prompt says "never in <instruction language>". Verified in
Chromium: a seeded card (Persian studied, Urdu instruction) renders every Urdu word joined; logic
13/13; check 0/0.

**Take card voice menu (2026-11-08, uncommitted):** the card's actions menu lists the voices
inline under "Voice · <model>" headings (no hover submenu, which opened at the far edge). Menus are
capped to the window: `onScreen` (`neo.ts`) now also caps the menu list, because neo rewrites the
floating element's style attribute and dropped the cap (the list ran 90 px past the window).
Verified at 1280×800 (scrolls inside, last voice reachable with the wheel) and 390×844.

**Speaking pace (2026-11-08, uncommitted):** `targetSpeechPace` (default 0.9) slows the target-language
voice at generation for both engines; one `pace` travels service → `LocalVoiceWorker` → worker →
adapter. Prepared words now come right after the explanation in the background queue.

**Word taps prepared ahead (2026-11-08, uncommitted):** the take being read gets each distinct
word of its correct version and follow-up question made in the background, with the options a tap
uses (`wordSpeechOptions`), so a tap plays from storage in ~3 ms instead of 3–5 s.

**Voice library in Settings (2026-11-08, uncommitted):** the on-device voice rows open a library
(`components/settings/VoiceLibraryPanel.svelte`, `stores/voiceLibrary.ts`) beside the settings on
wide pages and as a sheet on narrow ones; voices grouped by model with download (shared for
Supertonic), Try/Sample, approval and install tags. `VoiceTrigger.svelte` is the shared trigger
(also used by the cloud `VoicePicker`). Service gained `synthesizeVoiceSample` and a shared
`speakOnDevice`. French Piper voices gained hosted samples. Supertonic files are checksum-verified;
runtime C++ exceptions are made readable. Verified in Chromium at 1440/900/390 px (download, try,
sample, choose, Escape focus return, explanation role, no overflow, 36 px buttons), check, build.

**On-device voices for any language: Supertonic 3 + Piper (2026-11-08, uncommitted on `main`,
alongside the 2026-11-07 work):** any instruction language and any target language can now have
an on-device voice. Decision and evidence: `decisions.md` (2026-11-08), `docs/benchmarks/tts.md`.
- **Voice table:** `src/lib/languages/voices.ts` lists every voice by ISO 639-1 code
  (`VOICES_BY_LANGUAGE`, `ALL_VOICES`); one voice serves both roles. Supertonic voices for 31 codes
  (10 styles each, `supertonic-<code>-<f1…m5>`), the existing Piper fr/en voices, Piper Persian ×5
  and Chinese Huayan, piper-plus Japanese ×3. `LanguageVoice` is a union by `engine`
  (`piper` | `piper-plus` | `supertonic`); `LanguageDefinition.voices` and `EXPLANATION_VOICES`
  are gone. `voicesFor` (target; empty unless `local.tts`) and `explanationVoicesFor` read the table.
- **Engine:** `speech/tts/supertonic/` runs Supertonic 3 int8 on the official prebuilt sherpa-onnx
  v2.0.1 WASM (unmodified, from `static/sherpa-onnx/`, filled by `scripts/sherpa-tts-assets.sh`;
  four CI workflows run it). The glue is evaluated with `globalThis.eval` inside the existing
  module worker; one shared model (`supertonicModel.ts`, held/released by voices, `free()` on the
  last); Supertone's reference 8 steps / speed 1.05 (3 sounded watery; cache keys include both); piece trimming relative (−40 dB); peaks above 0.95 scaled down. Model files: Hugging Face mirror pinned
  to a revision, cached in `onspot-tts-cache`.
- **Layout:** the shared worker pieces moved from `tts/piper/` to `tts/local/` (`tts.worker.ts`,
  `LocalVoiceWorker.ts` — renamed from `WorkerPiperAdapter` —, `registry.ts`, `cachedFetch.ts`,
  `assets.ts`). `tts/voices.ts` was folded into `service.listLocalVoices`. Dead registry methods
  removed. Piper/piper-plus behaviour unchanged.
- **Downloads:** `languageData.ts` counts a download shared by the target and explanation voices
  once (Supertonic model). Settings labels are engine-neutral; the explanation "Play sample" button
  shows only for voices with a hosted sample.
- **Dev tool:** `/model-lab/voices/` checks every voice loads and speaks (pass/fail, load, rtf, clip).
- **Verified:** check 0/0, SPDX, build; 48/48 voices pass on the dev server; production build
  re-checked (es Supertonic, zh Piper); product read-back + SQLite replay + Supertonic pair
  explanation; Settings 1280/390 px. **Not verified:** phones, Safari, Tauri webviews, a live take.
- **Open:** user to confirm 3 vs 5 steps by ear; Persian `local.tts` stays off until a voice is
  approved by listening; Supertonic has no hosted samples to audition before download.

**Persian, cloud-only, and right-to-left text (2026-11-07, branch `fix/dark-mode-visual-depth`,
uncommitted):** Persian (`fa`) is offered everywhere from Settings → Language and the first-run
picker, but needs no download: Groq Whisper (`language=fa`) for STT, any configured cloud LLM, and
ElevenLabs/OpenAI-compatible read-back.
- **Registry:** `LanguageDefinition` gained `direction` and `local: { stt, tts, correction }`.
  Persian sets `direction: 'rtl'`, `voices: []`, `defaultVoice: ''` and all three `local` flags
  `false`; `isCloudOnly()` lives beside `LANGUAGES`. French and Japanese are `ltr` with all three
  local engines on, so their behaviour is unchanged.
- **Cloud-only enforcement:** the first-run language picker and `setTargetLanguage` switch Local →
  Cloud and disable the Local options with a hint; `initSettings` repairs stale/restored settings;
  `processing.ts`, `languageData.ts` and the three Settings sub-panels
  (`Transcription`/`Correction`/`Readback`) treat `local.* === false` as Cloud; `CapabilityRow`
  takes `localAllowed` and locks its segmented control.
- **RTL:** `directionForText()` (Arabic/Hebrew script → `rtl`, else `auto`) drives `dir` on
  `Transcript` (new `direction`/`locale` props), follow-up questions, inline `<mark>` highlights in
  explanations, correction original/replacement/alternatives, word-pair source/target, the Practice
  prompt and History snippets. Arabic-script text uses a new `--font-persian` stack; **inline
  highlights and word-pair source words must use it too**, or the UI serif/sans fallback shapes
  Persian badly (joined forms and detached dots). The Feedback correction line is `dir=rtl` for
  Persian text and its arrow rotates, so it reads said → fix right-to-left. `؟`, `،`, `؛` are
  sentence/clause boundaries; word tokens keep U+200C. Persian LLM rules are in
  `languageGuidance.ts`.
- **Text size sample:** `sampleSession(instructionLanguage, targetLanguageId)` has a Persian
  sample; the preview now waits for `settingsReady`, so it reflects the studied language.
- **Onboarding:** `/welcome/` disables the on-device voice card for cloud-only languages and forces
  `sttMode: 'cloud'` when applying the coach choice.
- **Docs:** `docs/architecture/languages.md`, `supported-languages.md` (new Persian section and RTL
  notes), README language table, a decisions entry. `docs/planning/ideas.md` moved the PWA and
  Persian to `archive/ideas.md` under 2026-11-07; the local-model follow-up stays active.
- **Verified:** `bun run check` 0/0, production build; Playwright: Persian persists across reload,
  all three Processing rows show "Cloud only for this language…" with Cloud active and Local
  disabled, Practice has no install gate and names Persian, the Text size sample renders `dir=rtl`
  with the Persian font for transcript/question/vocab/inline marks, the Feedback correction line is
  RTL with a flipped arrow, no horizontal overflow at 390 px, no page errors.
- **Not verified:** a live Groq/LLM/ElevenLabs run in Persian, a real iPhone/Safari, model quality
  for Persian, and Persian fonts on a device without Noto Naskh (the stack falls back to Tahoma).

**Global interface scale (2026-11-07, branch `fix/dark-mode-visual-depth`, uncommitted):** Settings
→ Learning → **Interface scale** resizes the whole app from 80% to 150% in 5% steps, separate from
the existing per-part Text size settings. It is not deployed yet; the live Worker still has the
previous build.
- **Store:** `src/lib/stores/zoom.svelte.ts` (`onspot.ui-zoom.v1`, device-local, snapped 80–150 by
  5%, applied at module load; 100% removes the key). `app.html` also applies the remembered value
  before first paint, so there is no flash.
- **Mechanism:** `zoom` on `:root` plus `--ui-vw: calc(100vw / var(--ui-zoom))` and
  `--ui-vh: calc(100dvh / var(--ui-zoom))`. `html`/`main` use `--ui-vh`; `main.under-window-bar`
  subtracts the window bar after the division so the zoomed Tauri frame still fits. The page and
  key paper sizes use the divided viewport helpers.
- **Fixed overlays:** replaced `100vw`/`100dvh` with `--ui-vw`/`--ui-vh` in `PwaUpdate`,
  `WordGloss`, `VoicePreview`, `VoicePicker`, `LanguagePicker`, `PermissionsPrompt`,
  `SyncConflictDialog`, `RestoreDatabaseButton` and `TextSizeEditor`. The install card is capped at
  `--ui-vh - 84px` with a scrolling body so 150% on a phone cannot push it off the top.
- **Control:** `ZoomSettings.svelte` uses NeoRange (5% steps), zoom-out/zoom-in keys, a live
  percentage and Reset; on phones the track takes its own row. Slider handle is exposed as a named
  slider for assistive technology. Settings hash `#interface-scale`/`#zoom` opens the Learning tab.
- **Verified:** `bun run check` 0/0, build, SPDX; Playwright desktop 80/100/125/150 (main and
  document exactly the viewport, no horizontal scroll), iPhone 100/125/150 (main/header fit,
  install card capped, Settings slider full width), dark 125; plus/minus, arrow key and reset update
  the root and localStorage; text-size editor and practice screen fit at 150. No page errors.
- **Not verified:** real iOS Safari/WebKit, Firefox, Android WebView, the Tauri window bar at
  150%, slider dragging while the layout resizes, every dialog at 150%, and a deployed live build.

**iOS PWA live (2026-11-06, branch `fix/dark-mode-visual-depth`, uncommitted):** the installable
web app is deployed at **https://onspot.khizardevelops.workers.dev** and has not been run on an
Apple device. The user has no iPhone/iPad; a macOS virtual machine on an external drive is the
only Apple hardware available.
- **Host:** Cloudflare **Workers static assets**, not legacy Pages. `cf deploy` cannot build
  SvelteKit, so `scripts/cf-deploy.sh` builds, assembles a Build Output Specification, drops the
  Pages-only `_redirects` and the 26.5 MiB WebGPU ORT binary, and runs `cf deploy --prebuilt`.
  `.github/workflows/cloudflare.yml` runs the same script; the empty legacy Pages project
  `onspot-4k1.pages.dev` was created while probing and is unused. `wrangler.toml` and
  `static/_redirects` were removed because the Worker uses
  `notFoundHandling: single-page-application`; `static/_headers` is live and supplies COOP
  `same-origin-allow-popups` + COEP `credentialless`, so production is **not** cross-origin
  isolated and local WASM is single-threaded. Switching to `same-origin` needs a live Drive test.
- **Installable app:** `static/manifest.webmanifest` (root-relative id/start/scope, 192/512/
  maskable icons), `src/app.html` (manifest, 180 px apple-touch-icon, iOS meta, 28 launch images,
  theme-color light/dark, pre-paint status-bar style), `scripts/pwa-assets.sh` (generates icons and
  portrait/landscape splash from `src-tauri/icons/ios/AppIcon-512@2x.png` for 14 current devices).
- **Service worker:** `src/service-worker/index.ts` with SvelteKit 3's `$app/service-worker`,
  `$app/manifest` and `$app/env` (the old `$service-worker` module is gone). It registers only in
  production web builds via `src/lib/platform/pwa.ts` (`resolve('/')`, not `import.meta.env`
  `BASE_URL`, which is `./` and broke deep links; reuses an existing registration and uses an
  absolute script/scope URL). It precaches the small shell, excludes
  `piper-wasm`, launch images, sample audio, MP3s and ORT, caches each WASM runtime on first use
  (SQLite is confirmed), replaces any host-rewritten relative `<base>` with the app root in the
  cached shell, and never caches cross-origin API/model traffic. The SQLite worker reads the
  cached WASM itself and passes it as `wasmBinary`, because a dedicated worker's XHR is not
  reliably handed to the service worker offline; the database now opens offline in a single tab.
- **Updates:** the worker never calls `skipWaiting` on its own. `PwaUpdate.svelte` shows a fixed
  "A new version of onspot is ready" card with Later/Reload; Reload posts `SKIP_WAITING`, waits for
  `controllerchange`, then reloads. First install does not prompt.
- **Install guide:** `PwaInstallPrompt.svelte` appears only on an Apple touch browser tab, not on
  `/welcome/` or `/settings`; dismissible, with the localStorage flag. Settings → Learning →
  **iPhone and iPad** (`IosInstallSection.svelte`) keeps the steps permanently and shows Installed
  when `navigator.standalone`/display-mode says so. Copy names Safari/Chrome/Firefox/Edge, explains
  storage clearing and export/restore, and recommends cloud speech as lighter while leaving local
  STT/voice downloads available (the user's explicit choice). `notificationsSupported()` returns
  false on Apple touch devices, so Reminder Settings offers only the in-app nudge and never asks
  for a system permission it cannot deliver.
- **Status bar and safe area:** a pre-paint script sets `data-theme` and
  `apple-mobile-web-app-status-bar-style` from the remembered theme (dark →
  `black-translucent`, light → `default`); `applyTheme` keeps the meta in sync. `main.app-page`
  now applies `padding-top: env(safe-area-inset-top)` at every width, not only phones.
- **Verified:** `bun run check` 0/0, `bun run build`, `bunx tsc -p src/service-worker --noEmit`,
  `bun run spdx:check` (230); `scripts/cf-deploy.sh` dry-run; live HTTP root/`/history/` both 200,
  manifest `application/manifest+json`, service worker `text/javascript` with `no-cache`, live
  `_headers` (COOP/COEP/nosniff/referrer) applied. Playwright live: manifest/28 launch links,
  service-worker activation, 133 shell entries, SQLite WASM cached, offline `History · onspot`
  with no wasm/SQLite errors, iPhone 14 install card visible. Earlier local checks covered update
  banner + Reload, dark card/settings, iPhone SE and iPad Pro.
- **Not verified:** real iPhone/iPad or Safari/WebKit, Google Drive popup in an installed app
  (the build has no `VITE_GOOGLE_CLIENT_ID_WEB`), WebDAV CORS, local Piper/Whisper on device,
  downloads in the background, the silent switch, actual iOS launch images/status-bar appearance,
  and local WebGPU (its 26.5 MiB ORT binary is omitted from the Worker). Vite preview dies when a
  rebuild replaces `.svelte-kit/output`, so the update test used a small static server; do not
  treat that as a product bug.

**First-run onboarding + mode glare (2026-11-06, branch `fix/dark-mode-visual-depth`,
uncommitted):** the two active product/UI ideas from `docs/planning/ideas.md` are now shipped and
archived.
- **`/welcome/` setup guide** (`routes/welcome/+page.svelte`): three steps. Coach key = Groq
  (free, recommended), DeepSeek, ChatGPT/OpenAI, or a Claude/OpenAI-compatible gateway; links to
  each key page, endpoint/model fields for compatible options, and a Groq-for-speech-to-text
  checkbox. `Test key` builds a temporary endpoint and calls `testConnection` before saving, so a
  failed key is never written; `Skip the check` applies without a live call. Voice step = on-device
  Piper vs ElevenLabs, with the ElevenLabs key shown only for cloud and the honest note that cloud
  TTS sounds better. Summary shows the final coach, speech, voice and language, plus a Settings link
  for the one-time local download.
- **First-run state** (`lib/onboarding.ts`, `onspot.onboarding.v1`): `done` or `skipped`. The root
  layout redirects after settings + Practice when the flag is null and `llmConfigured` is false. The
  guide's top action marks skipped only if it was never completed. Settings → Learning →
  **Setup guide** (`settings/SetupSection.svelte`) reopens it; Practice's LLM gate now points to
  `/welcome/`. The guide has its own minimal bar, paper/card styling, and works light/dark/390 px.
- **Mode-coloured glare** (`PracticeScreen.svelte`): `data-glare` follows the live practice mode —
  `casual` (brand + brand-2 + brand-3, blue-green) or `exam` (error + destructive, red). The switch
  is only available in a draft, so it changes the glare immediately; once a session has takes the
  mode is locked. Three large soft blobs sit low where the page shows beneath the card and drift on
  transform-only animations (38s/46s/52s, out of phase, `will-change: transform`), stopped by
  `prefers-reduced-motion`. Exam strength is boosted (22/18/16%) over casual (14/12/10%) to correct
  the red reading dimmer than cyan. `--glare-one/two/three/soft` and their strength vars drive the
  blobs and the stage's top-left wash; the old "accent outside a session" state is superseded.
- **Verified:** `bun run check` 0/0, `bun run build`, `bun run spdx:check` (224). Playwright
  onboarding/glare suite 29/29: first-run redirect, provider cards, key input, conditional
  ElevenLabs key, summary, completion flag, install gate, live mode-switch glare, boosted exam
  strength, drift animation and reduced-motion stop, seeded casual/exam sessions, Settings reopen,
  and no repeat redirect. Light, dark and phone screenshots. Existing tests keep a
  seeded Groq key, so `llmConfigured` bypasses the guide.
- **Not verified:** live key tests per provider, a real ElevenLabs key, and the guide on real
  phone/desktop WebKit.

**Dark-mode depth and translation-note header (2026-11-06, branch `fix/dark-mode-visual-depth`,
uncommitted):** the light theme was the reference; dark mode looked like one fogged surface because
the page texture rendered around `#2c2823` (its shadow colour lifted it) and every card, sheet and
control sat within two or three lightness steps once the black shadows disappeared.
- **Dark surface ladder** (`src/app.css`): page `#12110f`, sheet/card `#24211d`, inset `#1a1815`,
  raised key `#332e27`, key hover `#3e3830`, well `#0d0c0b`, border `#3d372f`, input `#4a433a`.
  Text lifted to `#f1ece2`, muted `#b6ad9f`, faint `#a29a8d`. `--sheet-frost` is 90% card, so the
  blurred paper cannot flatten the sheet towards the page. `--shade-light` 0.20 and
  `--glass-shade-light` 0.18 add a subtle white catchlight to raised keys and wells.
- **Dark paper texture** (`routes/+layout.svelte`): `PAGE.dark` is now `#12110f / #141210 / #26231f`
  (was `#151412 / #171613 / #3d3830`), so the rendered page lands near `#1b1815`; the key paper's
  dark shadow is `#211d18`. The page is no longer brighter than the cards.
- **Cards and panels:** glass cards get a lit top border in dark (`#fff5e1` at 0.16); attempt cards
  use `#2b2721` with a 0.13 hairline and a 0.10 top highlight; the Feedback notebook is `#24211d`
  with lighter correction stock, a 0.14 hairline and a 0.10 paper-top light; the header's dark
  bottom/top seams are `#fff5e1` at 0.07/0.04.
- **Translation note** (`AttemptCard.svelte`), restyled from the user's sticky-note reference:
  pastel paper, washi tape, folded corner and a slight tilt; a dashed tool header; the active
  variant as a dark ink tab; the translation in regular-weight Courier Prime (the 400 face is now
  imported); handwritten blue wavy toggles. The close X leads the header, so "Each word" is the
  rightmost control for a Word-for-word note. Word pairs are a wrapping row joined by one clean
  1.5px connector that fades at both ends (the dashed line with dots was removed as it looked
  corrupted at small sizes).
- **Translation variants page** (`AttemptCard.svelte`): when the idiomatic translation has
  alternatives, all renderings are pages — page 1 is the primary translation, pages 2+ are the
  alternatives, shown one at a time with a compact `‹ 1 / 4 ›` pager in the note header's right
  edge. The default is page 1; the pager resets on a view change or regeneration, wraps at both
  ends, and the note height stays constant. Alternatives after the first carry a small "or"; a single rendering has no pager.
  Controls are 24px on desktop and the 36px touch floor on coarse pointers. The translation line is
  `aria-live="polite"`.
- **Verified:** `bun run check` 0/0, `bun run build`, `bun run spdx:check` (221). Playwright:
  feature suite 18/18, phone word-list suite, translation-header phone check (closed and open, tag
  and toggle on one line, text below, no overflow), and the variant-pages suite 10/10 (pager in the
  header, default 1/4 = primary, next 2/4 and 3/4, previous returns, no height change, phone fits). Seeded light/dark
  screenshots for Practice, History, Insights, Settings, the translation note and the pager. Key
  dark contrast pairs: foreground/card 13.6:1, muted/card 7.2:1, faint/card 5.8:1, brand/card
  6.2:1, error 6.0:1, warn 8.3:1, good 7.4:1.
- **Not verified:** a real phone/desktop WebKit render, a full-page automated contrast scan, and
  reduced-motion/screenshot parity on hardware.

**Planning ideas shipped (2026-11-06, uncommitted):** five items from `docs/planning/ideas.md`
landed, now archived:
- Settings → Learning gained **What onspot can and cannot improve**
  (`settings/WhatOnspotDoes.svelte`): helps with spontaneous speaking, grammar, vocabulary and
  register; does not judge accent, score pronunciation or certify exams.
- **Export a session transcript** as Markdown from History's row action or Practice's session menu
  (`utils/sessionTranscript.ts`): title/date/mode, each take's prompt, both texts, explanation
  (tags stripped), follow-up, stored translation variants and corrections. Desktop uses the save
  dialog, the browser a download.
- **Download notifications** (`stores/languageData.ts`, `platform/notifications.ts`): a 6 s toast
  on success ("…ready. You can practise offline now.") and on failure; the same message goes to a
  system notification when the app is in the background and permission was already granted. The
  existing global progress bar is unchanged.
- **Practice reminders** (`stores/reminders.ts`, `settings/ReminderSettings.svelte`): off by
  default; Frequent ≈ daily, Infrequent ≈ three days; a completed take or **Not now** restarts the
  clock. Checked on launch, on return to view and every 5 minutes; a best-effort system
  notification fires once per due period while the app is hidden. In-app banner in Practice's
  notice strip with Start speaking / dismiss.
- **Word-for-word breakdown as horizontal pairs** (`AttemptCard.svelte`): each pair is its own
  column, source word above a short rule and its translation below, reading left to right. The row
  wraps when a take has more or longer words.
- Settings has new fields `practiceReminders` (boolean) and `reminderFrequency`
  (`frequent` | `infrequent`); no DB migration (settings are key/value, defaults fill gaps).
- Verified: `bun run check` 0/0, `bun run build`, `bun run spdx:check` (221). Playwright 18/18 on
  the :5173 dev server with a fresh profile: guide + reminder settings render, reminders become due
  after a seeded 3-day gap, the banner appears and can be put off, word columns read left to right
  with each pair stacked source/rule/translation, and a real History export downloaded a `.md`
  containing both texts, corrections, translations and no explanation tags. The word list was also
  checked at 390 px: all five pairs fit in one row, each source sits above its rule and translation,
  and neither the page nor the stage overflows horizontally. Not verified: a real 363 MB language
  download's completion toast/system notification, a real device notification, and the Tauri
  save-dialog path.

**Launch prep / README (2026-11-03, uncommitted):** `README.md` now leads with the speaking hook
and a Download CTA, separates ready-to-use downloads from build-from-source, states French-first
honestly, and corrects the "up to five minutes" claim (`MAX_RECORDING_SEC` is 60). Every README
image is now a Markdown image with an absolute raw GitHub URL (the title uses
`src-tauri/icons/64x64.png`), so previews no longer show raw `<img>` tags or broken relative
paths. The author's original tagline is restored. An `[!IMPORTANT]` API-key banner now sits above
the hero screenshot, with a two-minute Groq walkthrough and optional ElevenLabs steps; the
download and first-run sections repeat the requirement. Contributor scaffolding is now present
locally: `CONTRIBUTING.md`, `CODE_OF_CONDUCT.md`,
`SECURITY.md`, issue templates, PR template and `docs/releases/v0.2.3.md`. All new docs use British
English. Still needed on GitHub: description fix (keep "inturn", fix "langugae"), topics,
Discussions and labels. (Release notes for v0.2.0–v0.2.3 were published 2026-11-06; the files are
committed and pushed.) The launch
verdict was a soft launch to French/privacy niches first; see `last-session.md`.

**120 fps pass on the phone (2026-11-02, committed 37d2c0d; user: "no less than 120 fps … the whole app,
on all platforms"):** measured on the user's Galaxy S24 FE (Android 17, 120 Hz) with a debuggable
build (`scripts/android.sh build --apk --debug --target aarch64`, installs as
`app.onspot.desktop.debug`), Playwright `connectOverCDP` through `adb forward tcp:9333
localabstract:webview_devtools_remote_<pid>`, real touch via `adb shell input swipe`, and traces
counting `Display::DrawAndSwap` (frames shown), `RasterTask` and `Paint`. Takes for it: a backup
exported from the :5173 test profile (`long-takes.sqlite`) restored through Settings → Data
(DataTransfer into the hidden file input). Scripts: session scratchpad `device/` (audit.mjs,
experiment.mjs, inject.mjs, restore.mjs, cdp.mjs). Causes found and fixed:
- Inline SVG `feTurbulence` backgrounds re-rendered on every frame their surface moved (sheet drag
  33–37 fps, 1,400 raster tasks per drag). The two all-over grains (Feedback panel `--grain`,
  timeline paper) measured under 1 grey level on their papers and were dropped; the tape and
  bookmark textures are WebP tiles now (`src/lib/textures/`, rendered by `scripts/textures.sh` from
  their SVG sources with resvg, 2x). No `data:image/svg+xml` noise is left in `src/`.
- `background-attachment: fixed` (`.paper-surface` on main/AppHeader/WindowBar, neo keys and wells,
  `.paper-grain`) repainted the page on every scroll frame (Settings 500+ raster tasks per fling).
  Paper surfaces are transparent now (the layout's fixed `.paper-page` shows through); keys and
  wells draw `--paper-key` at `--paper-key-size: 100vw 100vh`, attached normally.
- The phone shade fades with swipes: `will-change: opacity`. The phone Feedback sheet stays laid out
  below the screen when closed (`translate: 0 calc(100% + 24px)`, `will-change: translate`), slid
  by a transition; from `display: none` its first frame stalled 70–110 ms.
- `will-change: translate` (what SheetMover sets) measured best: 120 fps, 24 ms GPU per drag.
Results (before → after the textures; sheet/bg-fixed changes measured by injection): sheet slow drag
37 → 119 fps, swipe dismiss 69 → 120, pull-up 62 → 116–119, Settings fling 111 (6 missed) → 120
(0 missed, 0 repaints), takes and Feedback list ~120 before and after. Menu opening was 83–93 fps
(neo keys and the bar repainting under it); the neo-snappy merge below and the bar's transparency
address it; not re-measured on the phone yet (phone disconnected; final debug build pending).
Desktop engines (WebView2, WebKitGTK, WKWebView) not measured; the causes are engine-independent.
Merged build on the phone: takes slow scroll, Feedback list, sheet drag/dismiss, timeline swipe,
Settings scroll all 119–120 fps with 0–2 late frames; pull-up 115–118. Remaining "gaps" were idle,
not work (no thread busy): the menu's first frame after a tap (~22 ms, then steady 7–8 ms frames),
and the "takes fling", which scrolls inside the long card (`.stack-card-body`, not the stage): scroll
events every ~8 ms in steady 17–22 px steps until the card's end, then Android's edge stretch, where
the 35/75 ms present gaps are (nothing scrolls). Separately, `AttemptStream` now settles the stack
on `scrollend` where the engine reports it (Chromium, Android WebView, WebView2), its 120 ms
no-scroll timer only as a fallback; checked on :5173 (a 200 px nudge was gliding by 120 ms, locked
on a card by ~290 ms). The audit's "missed" count includes idle gaps: read them with `gaps.py` or
`fling-log.mjs` (session scratchpad `device/`) before calling them jank. The display is adaptive
(60 Hz idle, 120 Hz in motion); 120 Hz is the ceiling on this phone.

**Merged from helper worktrees (2026-11-02, committed 37d2c0d):** `textsize-v2` (2476ca3: Settings → Text
size is a live preview card, real AttemptCard with a `preview` prop, sizes per layout × take length,
store `onspot.text-size.v2` migrating the old key; 41 checks) and `neo-snappy` (4af1e6e: neo
transitions limited to opacity/transforms, motion tokens in app.css and neo.ts, instant press under a
finger via `gestures/pressFeedback.ts`, no sticky hover/focus look on touch, so the bar's Feedback key
no longer looks pressed after its sheet is swiped away; dialogs 300 → 160 ms). Merged with `git
merge-file` per file (base ddafa30); worktrees and branches removed.

**Text size live preview (2026-11-02, committed 37d2c0d; helper branch `textsize-canvas` 835bd77,
merged with `git merge-file` per file onto the main tree; user: "a dummy canvas which is an exact
replica as if the user is doing a session … i dont like … all the cards … in a tight box"):**
Settings → Text size is one line, "Open live preview", the sizes not at 100% and two resets. The
preview (`/settings/text-size/`) is the real Practice screen: Practice's body is now
`components/PracticeScreen.svelte` (`routes/+page.svelte` only renders it) taking a session through
`stores/practiceSession.ts` (the learner's, or `textSize/sampleSession.ts` with `live: false`, which
turns off recording, playback, providers and the database); AttemptStream, AttemptCard and
FeedbackPanel read it from context; AppHeader has `preview`. Tap a part → ring + floating control
(`textSize/TextSizeEditor.svelte`: part menu, A− % A+, reset, Done), per layout × take length, live
and app-wide; Done/Back/Escape behave. Helper's checks 122/122 on its server (layout matched a real
seeded Practice page to the pixel; DB counts unchanged). The bookmark textures' relative paths were
corrected for the move. Not on a phone yet.

**Insights rows ran off the right edge on phones (user, on the debug copy):** the pattern columns'
grid had no column definition below `sm`, so its one implicit `auto` column grew to the longest
one-line (`truncate`) pattern title (414 px in a 384 px window on the long test takes), pushing every
row's count and chevron and the section header off screen. `grid-cols-1` (minmax(0, 1fr)) fixes it;
checked at 360/390/700/1280 px on :5173 (no element past the edge, titles truncate) and on the phone
by injecting the same rule. Existing bug, shown by longer titles; the user's release data is short.

**Selects (user: language of instruction list "too big … clips … under some component"):**
`quickSelect` (neo.ts) renders the list as a portal with `height: { max: 'min(320px, 50dvh)' }`
(neo's own prop; a floating-ui size middleware was overridden by neo's inline max-height), and
`SettingSelect` closes the list on a pick (neo kept it open while focus was on the option) and
returns focus to the field. Checked at 390 and 1280 px: 320 px, scrolls, on top, closes on pick.

**Word meanings shifted by one (user: "à : university", "suis : in"):** meanings were a plain list
matched by position; one word skipped by the model moved every later meaning. The prompt asks for
`{"glosses": {"1": …}}` and `alignedGlosses` places them by number (a list only if its length is
exact). Saved meanings move to a new key (`glossKey` prefix `numbered:`), so old, possibly shifted
ones are fetched again. Real Groq calls (gpt-oss-120b and 20b) on two takes: every word aligned.

**APK icon cause (2026-11-02):** the phone uses a Samsung Theme Park icon theme
(`current_sec_appicon_theme_package=com.samsung.android.themedesigner_2026-10-08…`), which drew and
kept its own icon for `app.onspot.desktop` from the first install (Tauri's default icon). Settings →
App info shows it too; new versionCodes and reinstalls don't change it. The APK is right (every
density checked). Fix is on the device (re-apply/refresh the icon theme or switch icons to
default); not changed without the user.

**Phone bar, pull-up, stats pin, smooth sheet drag, one speed button, text sizes, pop-up under
covers (2026-11-02, committed 37d2c0d; the user's list after 0.2.2):**
- Phone bar in two rows (`AppHeader`: with `below`, the navigation menu starts the second row, so
  row 1 is the heading alone). Practice: the prompt full width on top; menu, New prompt, Takes,
  Feedback, Session and the main action (`mainAction` snippet; record/stop/setup/cancel) last.
  Desktop unchanged (`desktopActions`).
- Swipe up on the bar pulls Feedback up with the finger (`gestures/swipeToOpen.ts`, mirror of
  SwipeToDismiss; `onPullStart` sets `coachOpen` + `flushSync()` so the sheet is measured and
  placed at `100%` before it paints; `.pulled-open` turns off the sheet's rise and the scrim's
  fade-in). Starting on a button does not press it; sideways does nothing.
- Slow-drag flicker: the sheet waited 10 px then jumped (now moves from where the drag began);
  the browser's own scroll threshold (~8 px) beat ours (10 px), so a slow drag scrolled/stretched
  the list too (now every move heading out is cancelled from the first one, and the sheet's list
  has `overscroll-behavior: none` below 1024 px); every move repainted the textured sheet (now
  `will-change: translate` while moving, placed once per frame). Shared by both swipes in
  `gestures/sheetMotion.ts` (`SheetMover`, settle constants). Headless can't show the device's
  rendering; not yet checked on a phone.
- Session stats: a tap elsewhere in the panel puts them away (`onclickcapture`; on the cards it
  only does that, toolbar controls still act). Pin button in the stats header
  (`stores/statsPin.svelte.ts`, localStorage `onspot.feedback.statsPinned`): pinned = docked under
  the list (position relative), open from the start, kept open by taps elsewhere.
- Playback speed (by a parallel agent): `PlaybackSpeed.svelte`, one button showing the speed with
  three ticks; tap cycles 0.75 → 1 → 1.25, arrows/wheel step without wrapping, number rolls.
- Text size per section (parallel agent): Settings → Learning → Text size
  (`settings/TextSizeSettings.svelte`, `stores/textSize.svelte.ts`, localStorage
  `onspot.text-size`, per device like the theme): Prompt, You said, Did you mean to say?,
  Explanation, Translation, Feedback; 85–160 %; `--text-scale-<id>` on :root, used as
  `calc(size * var(--text-scale-x, 1))`; AttemptCard's peek heights read `textScaleOf`.
- Word pop-up stayed over a buried card (parallel agent): it was a held selection's label;
  floating-ui `hide` only sees clipping, and a buried card is covered, not clipped. `WordGloss`
  now hides while `elementFromPoint` at the anchor's first line is not the anchor (inert pile
  cards never hit) and places again in the next frame (the stack poses cards a frame after the
  scroll). Selection anchors carry their line boxes (`rangeAnchor`).
- Verified on :5173 with everything merged (CDP touch at 390 px, desktop 1280 px, light/dark):
  bar/pull-up/drag/stats 32/32, the earlier gesture suite 34/34, speed button 36/36, text size
  25/25, pop-up repro 25/25 and selection behaviours 11/11; `bun run check` 0 errors; SPDX ok.
  Test gotcha: on the user's long-running :5173 server, hot-reloaded modules carry `?t=` URLs, so
  a script's `import('/src/lib/…')` gets a second, empty instance (empty stores; a second DB that
  reports "already open in another tab"); import the URL from
  `performance.getEntriesByType('resource')` instead.
- Noticed, unchanged: on phones a tap on the faded last line of a folded "You said" excerpt does
  not put a held selection away (same before).

**Release v0.2.2 (2026-11-02):** `93518c8 Release 0.2.2`; `main` fast-forwarded to it and both
branches pushed with the tag. A test run on the feature branch first (Desktop release 41363245612,
all 9 jobs; Android 41363248479) and its Windows artifacts checked: the setup.exe's NSIS
header/sidebar BMPs, the MSI's WiX banner/dialog and product icon are byte-identical to the repo's,
the exe's 256 px icon is icon.ico's. Then Desktop release 41383490174, Android (tag 41383490173,
main 41383490333) and Pages 41383490350 all green; the release has all 15 files (x64 + arm64 exe/
msi, x64/aarch64 dmg, amd64/arm64 deb, x86_64/aarch64 rpm, AppImage, flatpak, and
`onspot-0.2.2-93518c8-arm64.apk`, versionCode 10017).
**APK icon (user, after installing: "still doesn't have the app icon"):** the released APK is right:
aapt2 shows `mipmap-anydpi-v26/ic_launcher.xml` = background `#151412`, foreground and monochrome
mipmaps, and their PNGs are pixel-identical to the repo's (legacy ic_launcher too). Not seen on the
device (no adb connection). Likely device-side: Android 13+ themed icons on (the launcher then
draws the monochrome mark tinted, new in 0.2.2), a launcher icon cache, or an older debug build
(`app.onspot.desktop.debug`, Tauri's default icon) beside the release app. Waiting on a screenshot.
**Branches (2026-11-03):** GitHub has only `main` (user: "the github page should only have one main
branch"); `feature/language-delivery-mode` was identical to main and is deleted locally and on
GitHub. Work happens on `main`. The four older local branches (`feature/byoc-sync`,
`feature/native-speech`, `migration`, `spike/whisper-webgpu`) were never on GitHub and are all
contained in main; still local.

**Installers branded (2026-11-02, committed a1900cf, released in 0.2.2; user: "make sure all of
these installers use the app icon and brand assets"):** v0.2.1's setup .exe still had NSIS's own icon and blue sidebar, the
MSI WiX's stock images, the DMG a plain window, the .deb/.rpm/AppImage menu entry the old
"Learn to speak French… desktop-first" comment (Cargo description), and the Flatpak metainfo the
old teal brand colours. Now: `scripts/brand-assets.sh` renders everything from `brand-assets/`
(tauri icon; Android adaptive foreground = the mark alone at m = 2.5 dp inside the 66 dp safe
circle, plus a monochrome themed-icon layer; installer images `src-tauri/icons/installer/` from
`brand-assets/installer/*.svg`). tauri.conf.json: NSIS installer/uninstaller icon = icon.ico,
header/sidebar BMPs; WiX banner/dialog BMPs; DMG background + positions; shortDescription,
longDescription, homepage; bundle.icon starts with the 512 px icon.png (Tauri takes the first PNG
as the Linux window icon, which was 32 px) and adds 64x64. Flatpak installs 32–512 px + the
scalable SVG; metainfo branding Light #FFC24D / #714D1D. Verified locally: config passes Tauri's
schema; a real `tauri build --bundles deb` has 32/64/128/256/512 icons, the new Comment,
Description and Homepage; the Flatpak build commands run against it; appstreamcli and
desktop-file-validate pass; aapt2 compiles and links the adaptive icon (minSdk 24). NSIS/WiX
verified in the built installers (see Release v0.2.2); the DMG window and the icon on a phone not.
**APK on releases:** Android signing secrets set 2026-11-02 (see below).

**Phone gestures and Back (2026-11-02, committed a44b657, released in 0.2.2; user: Feedback sheet "collapsable via swiping
it down", "supports all of these touch swips and mobile gestures", "the setting page and other page
also needs a back button"):** touch-only gesture classes in `src/lib/gestures/` (touch events,
following `TouchWordSelection`; no library: neo's NeoDrawer handles only its dialog with handle
drags, and a pull-down from a list at its top needs the first touchmove cancelled).
`SwipeToDismiss`: Feedback sheet below 1024 px (grip, drag from the toolbar or from the list at
scrollTop 0, closes past 30% or a 0.4 px/ms flick, shade fades), the stats sheet (down) and the
timeline paper (right). `SwipeBetweenTabs`: Feedback severity filters and the Settings tabs
(passive; ≥56 px, 2:1 sideways, ≤600 ms; skips inputs, sliders, sideways scrollers and
`[data-swipe-ignore]`). Back: `navigation/back.svelte.ts` counts onspot pages behind via
`afterNavigate` (a reload restarts at 0). The AppHeader Back key on every page but Practice, and
Android Back, both close the topmost `closeOnBack` entry (`closeTopmost()` skips closed ones), then
go back in history, or go to Practice with `replaceState` when nothing is behind. Insights' open
pattern and the stats sheet close on Back. Left out on purpose: swipe on centred dialogs/menus
(Back closes them), swiping between main sections (clashes with Android's edge Back), swipe actions
on History rows (accidental deletes); dev pages have no shared header. Verified with Playwright and
CDP touch, 34/34, on the worktree's server and again on :5173 after merging; `bun run check` 0
errors. Real Android device not yet checked.

**Every installer for x64 and ARM64 (2026-11-01, feature branch 94f072e..5b1ca79, not on main):**
release.yml builds `windows` + `windows-arm` (.exe/.msi; ARM cross-built on windows-latest),
`macos` (Apple Silicon) + `macos-intel` (macos-15-intel), `linux` + `linux-arm` (ubuntu-22.04-arm:
.deb/.rpm/.AppImage with the AppImage checks; the Arch start is x64 only), and a Flatpak matrix
(x86_64 on ubuntu-latest, aarch64 on ubuntu-24.04-arm). Windows ARM C toolchain: ggml refuses MSVC
on ARM, and the VS generator rejected ClangCL (cmake crate adds -T host=x64), so it uses
msvc-dev-cmd amd64_arm64 + `CC/CXX_aarch64_pc_windows_msvc=clang-cl`, `CMAKE_GENERATOR=Ninja`,
`CMAKE_SYSTEM_NAME/PROCESSOR`, and `CXXFLAGS_aarch64_pc_windows_msvc=/EHsc` (Ninja drops CMake's
MSVC defaults). Verified: run 41335725335 all 9 jobs green, artifacts onspot_0.2.0_{x64,arm64}
-setup.exe / _en-US.msi, _{aarch64,x64}.dmg, _{amd64,arm64}.deb, -1.{x86_64,aarch64}.rpm,
_{amd64,aarch64}.AppImage, _{x86_64,aarch64}.flatpak. Not run on real ARM/Intel hardware.

**Hear a selection (2026-11-01, uncommitted):** a selection's meaning bubble (`WordGloss`) has a
speaker button that reads the selected words aloud with `speakText` (target voice). Only the
studied-language tracks pass `speak` (`AttemptCard.meaningsOf` → `Transcript`/`CorrectedPassages`);
`MeaningLabel.words` carries the selection as written. The button keeps the selection (mouse:
`mousedown` preventDefault; touch: taps inside `.word-gloss` don't put the finger's selection
away). Verified: desktop drag-select → ElevenLabs request "allé à la plage", selection kept;
phone long-press select → "mes amis. Il" played, selection kept; light and dark.
A held selection is one unit until put away (user, 2026-11-01): hovering its words shows its meaning
(again, after the other track's label took over), other words of that text show nothing, and a
click/tap on its words keeps it and shows its meaning without playing a word
(`TranscriptMeanings.holdsWord`/`reshowSelectionAt`, `WordDragSelection` `keepsSelection`, the
touch put-away skips its words). Speaker is a 13 px icon in a 20 px button (36 px invisible tap
area on touch), so the bubble is only as wide as the meaning plus the icon. Verified desktop and
phone step by step (unit-check.mjs in the old readme-shots scratch folder).
The selection's bubble takes the pointer (`holds-pointer`) with an invisible bridge over the 6 px
gap on the side it opened, and pressing it keeps the selection (mousedown preventDefault on the
bubble), so the pointer can travel from the words to the speaker (checked in Chromium and Firefox
by a 1 px mouse walk; could not reproduce a despawn in either before the change).
Feedback bookmark, dark mode: darker kraft (`#4f412b`), faint glow/crease, icon at full opacity;
worst-spot contrast 2.7:1 → 5.8:1 (pixels at 4x, glyph edges excluded). Light unchanged.

**Automatic model choice (2026-11-01, committed 699079b):** Settings → LLM → Model defaults to
Automatic (`AUTOMATIC_MODEL = 'auto'`); `stores/llm.ts` resolves it to `automaticModels(provider,
level)` (fallbacks = the rest), `pacing.ts` picks by preference + room (`hasExpectedRoom`:
known Groq limits for the detected plan, live/ledger daily use). `groqPlanOf`/`GROQ_HOST`/
`groqKnownLimits` now live in `usage/publishedLimits.ts`. Monitor: `candidateWarnings` (only a
problem every candidate shares). "When a model is busy" and `GROQ_ROTATION_MODELS` are gone.
Verified: candidate lists and levels; choice under simulated daily spend (120B spent → 20B for
evaluations, phrases still fit 120B); migration (safeguard → auto; an explicit 120B survives
reload); one real Groq call through Automatic (120B, 102 tokens); no banner; Settings light/dark,
390 px. "Did you mean" Show/Hide changes toggle done by a parallel agent (verified light/dark,
1280/390, all four states).

**Desktop title bar + AppImage resize fix (2026-11-01, committed 30d0070):** the system title bar is off
on Windows/Linux (`decorations: false`); `components/WindowBar.svelte` (only when `currentRuntime()`
is `desktop`) is a 28 px bar of page paper with minimise/maximise-restore/close, a drag region and
double-click to maximise; `main.under-window-bar` is `100dvh - --window-bar-height`. macOS:
`src-tauri/tauri.macos.conf.json` keeps native traffic lights (overlay, hidden title; the bar pads
72 px). Window permissions added to `capabilities/default.json`. `src-tauri/src/display_backend.rs`
runs the AppImage on X11. Verified on KDE Plasma 6 (debug build against the dev server): native
Wayland and the AppImage/X11 path both maximise and restore with the page filling the window;
close-up of the bar in dark mode. Not verified: button clicks, drag and edge resize by real input
(KDE's Remote Control prompt blocked xdotool), light mode on the desktop, Windows, macOS.

**Release v0.2.0 (2026-11-01):** tag pushed; Desktop release (Windows .exe/.msi, macOS .dmg,
Linux .AppImage/.deb/.rpm, Flatpak), Android (tag and main) and Pages all green. The APK was not
on the release then: android.yml only publishes a signed APK and the repo had no signing secrets.
**Signing secrets set (2026-11-02, user's choice):** `ANDROID_KEYSTORE_BASE64`/`_KEY_ALIAS`/
`_KEY_PASSWORD` from the local keystore; the v0.2.1 Android run was re-run and published
`onspot-0.2.1-12d6176-arm64.apk` (43 MB), signer CN=onspot SHA-256 9556…5cbf = the local key, so
it installs over the existing app. Every `v*` tag now publishes the signed APK. iOS
skipped (user's choice; no Apple signing). The Flatpak installs fine; Bazaar's UI hung after a
successful install (its own bug), Discover started a redundant second install.

**Brand v2 (2026-11-06, uncommitted):** `brand-assets/v1/` holds every v1 asset (still the one in
use); `brand-assets/v2/` holds the tile-less monochrome redesign (white for dark mode, black for
light mode; squircle and circle outlines; plus a one-shape glyph whose ground dips around the tallest bar; every SVG is `currentColor`, finished by `source/finish_svgs.py`; see its README). v2 is applied everywhere: the in-app logo (circle, masked over the mode accent) and every platform icon (`brand-assets/v2/platform/`, rendered by `scripts/brand-assets.sh`).

**Brand (2026-11-01; files now in `brand-assets/v1/`):** logo and app icon rebuilt from the
user's AI draft (`brand-assets/ai-generated-logo.png`) on exact geometry in VectorCraft
(`brand-assets/onspot-brand.vectorcraft`; artboards App icon, Logo, Construction). Exports:
`app-icon.svg`/`app-icon-1024.png` (mark only, macOS 1024/824 grid, continuous corner r 185.4),
`logo.svg`/`logo-1024.png` (mark + monoline "on spot" wordmark on the tile), `construction.png`.
All ratios and the palette (Ink/Cream/Light/Amber/Paper, tied to app.css tokens) are in
`brand-assets/README.md`. **In use (user's choice: the macOS-grid master on every platform):**
`src-tauri/icons/` and the Android launcher icons regenerated with `tauri icon … --ios-color
'#151412'` (Ink fills the margin on Android/iOS; new: `icons/64x64.png`, `icons/ios/`, Android
`mipmap-anydpi-v26/` + `values/ic_launcher_background.xml`); favicon and `AppHeader` brand mark
(36 px, the header row's height) are `static/app-icon.svg` = `brand-assets/app-icon-tile.svg`, the icon cropped to its tile
(the user found the margined favicon too small); the Vite `favicon.svg` and the teal "o" are gone. The project README
shows `brand-assets/app-icon-tile.svg` above the title (renders on GitHub only once `brand-assets/`
is committed). The header mark
lives in the navigation group, so on phones it folds away with the navigation, as the "o" did.

**Long-take testing (2026-11-01):** visiting `/dev/long-takes/` (dev builds only) opens the
simulated session in Practice, adding it on first visit (found again by its `session-long-takes-`
id prefix, so no duplicates). It holds two simulated takes from `src/lib/dev/longTakes.json` (generated by `scripts/simulate-long-takes.py`:
3 min/436 words/10 mistakes, 5 min/697 words/12 mistakes, `{wrong|right}` marks keep transcript,
correct version and corrections consistent). Measured before the long-take work: desktop 5-min
card 2469px of content in a 791px card (explanation at 2294px), phone 4630px (6.3 screens),
"You said" and "Did you mean" each 44 lines (desktop) / 95 lines (phone) at the 15px floor.
Done since (uncommitted, 2026-11-01):
- **Cards:** one fold button per section cycles hidden → part → full ("part" = 6 lines of transcript,
  5 of explanation; only offered when the text is ≥1.4× that). "You said" starts at part; the
  explanation and "Did you mean" start full. "Did you mean" shows only the fixes in their sentence
  (`utils/correctedPassages.ts`: word diff of transcript vs correct version, clause-trimmed context,
  nearby passages merged, `[…]` between them), with a "Whole text" / "Fixes only" toggle. Words the
  correct version drops are shown struck through where they were said (`<del class="dropped-words">`
  in Transcript.svelte; was a bare caret the user found cryptic). The follow-up question has hover,
  tap and selection meanings. 5-min take: desktop content 2469 → 951px, phone 6.3 → 1.85 screens.
  Open questions for the user: keep the fold on "Did you mean"? Short takes default to fixes only?
  Fold state isn't remembered. A feedback-panel click doesn't scroll to its mark.
- **Feedback panel width:** desktop panel narrows to the narrowest width that keeps every card and
  the header laid out as at full width (`utils/narrowestWidth.ts`, binary search on min/max-width
  in one frame); today's `clamp(330px, 31vw, 440px)` is the max, 330 the min, shrinks only by ≥12px.
  The header toolbar sets a ~385px floor. Checked in Chromium only, not WebKitGTK.
- **Linux packaging:** `@tauri-apps/cli` 2.12.4 (fixes the AppImage EGL abort: tauri#15976, bundled
  libwayland 1.20), `bundleMediaFramework: true` (no audio at all without it), category Education.
  Flatpak: `packaging/flatpak/` repackages the release .deb on GNOME 51 (app id
  `app.onspot.desktop`, not Flathub-valid); new `flatpak` job in release.yml; `packaging/smoke-test.sh`
  and `packaging/appimage/check.sh` (keep mode 755). AppImage tested on Arch/Fedora/Ubuntu 22.04
  containers and here. In progress: MediaRecorder can't record WebM/Ogg with GStreamer < 1.24.9
  (AppImage, Ubuntu 22.04/24.04 .deb), so a WebCodecs Opus recording fallback in `utils/recorder.ts`.
  Build release AppImages on Ubuntu 22.04, not Arch. Test artefacts in
  `/mnt/data/not_synced/dev-cache/linux-packaging/`.
- **Hover/selection meanings:** the bubble shows meanings only (no French); the word's own meaning
  is a second line only when it differs from the expression's. Selections are always translated
  as selected (only `origin: 'selection'` phrases are reused), never with an expression gloss.

**Rate limits and long takes (2026-11-01, uncommitted):** every LLM call goes through
`adapters/llm/pacing.ts` (see decisions.md). Measured live on a free Groq key: the 3-minute take
evaluated in 2 parts (6 corrections, ~13 s); 6 translation parts paced across models. Qwen 3.8
has a free-plan OTPM of 1,000 (only in refusals), so it only takes small requests. `allam-2-7b` is
on the key but not a fit; Qwen 3.6 404s. Hover meanings: `TextGlosses.sections` records fetched
sections (absent = saved whole, covers all words); `SqlDatabaseAdapter.parseWordGlosses` keeps it.
Selections send only their sentence ±1 as context (`phraseContext`).

**UI follow-ups (2026-11-01, uncommitted):** "Fixes only" is a numbered list; the partial view is a
scroll window without a scrollbar (fades at the edges with more text); the translation note has a
✕; hover meanings close when the text scrolls (selection labels hide off-screen via floating-ui
`hide`); feedback cards are compact, one header row, no severity icons, on aged index stock per
severity (rose/straw/sage oklch, low chroma) with the take cards' paper texture and worn edges.
Dropped words show struck through in "Did you mean" (Transcript `dropped-words`).

**Recording fallback (2026-11-01, agent):** `utils/recorder.ts` records through WebCodecs Opus
(mediabunny) when MediaRecorder can't record WebM/Ogg (WebKitGTK 2.50 + GStreamer 1.20 in the
AppImage). Open question from that agent: with system WebKit 2.54 + GStreamer 1.28 (Arch, the
user's desktop app) MediaRecorder WebM takes decoded short (0.8–1.0 s of 3 s) with a container sine
source; check one real take in the desktop app, and prefer WebCodecs on WebKitGTK if it reproduces.

**On-device speech of long texts (2026-11-01, agent, uncommitted):** Piper ran a whole 700-word
text in one ONNX run (`std::bad_alloc`). Now `speech/tts/textPieces.ts` splits it (sentences;
clauses/word runs past 250 chars, 100 for Japanese; ~28 MB of WASM memory per second of speech in
one run) and `speechPieces.ts` speaks the pieces (shared with the two-voice explanation), streamed
after the first piece; stored as before. `phonemize.ts` reuses one compiled eSpeak program
(120–250 ms → 15–35 ms per call). OOM maps to "This text is too long for the on-device voice."
Fixed after (same day): `WorkerPiperAdapter` sends requests one at a time, listened ones first
(`SpeechPriority`; background holds back 1.2 s after each listened piece; tapping a clip being
prepared makes it listened via `LivePieces.markListened`/`join`), and ends the worker after 90 s
idle (WASM memory only grows; the worker's own idle release and `disposeAll` are gone).
Preparation waits for `settingsReady` (it used to start on the default on-device mode before the
learner's settings loaded) and stops at the next piece when no longer allowed (`signal`,
`isStoppedClip`). Settings chosen while loading are saved (`persistChosenWhileLoading`).
`processPcm` caps clips at -1 dBFS (`PEAK_CEILING`): the compressor-based limiter let stored
clips peak ~1.2; now ~0.85–0.88.

**Pushed 2026-11-01 (user request):** `main` = `feature/language-delivery-mode` at 73cda9e. CI all
green: GitHub Pages (build + deploy), Android APK, and a manual Desktop release run on main
(41289629260: verify, Linux incl. the AppImage checks on Ubuntu and Arch, macOS with the 10.15
minimum, Windows, Flatpak). No tag, so nothing was published; the next `v*` tag publishes all of it.

**README screenshots (2026-11-01, user request):** `docs/screenshots/` holds practice, phone (two
screens side by side, transparent gap) and History, dark and light; the old-UI French and Japanese
shots were removed. Made from real takes through the app (on-device French voice reading French with
deliberate mistakes into a fake microphone → Groq Whisper → evaluation), in a scratch profile with
ElevenLabs answered by a silent clip. Script: scratchpad `readme-shots/` (`gen-audio.mjs`,
`record.mjs`, `shoot.mjs`); desktop 1440×900 @2x downsized to 2160 px, phone 390×844 @2x,
pngquant. Regenerate them after visible UI changes.

**UI speed (2026-11-01, user request "make this app the fastest", done by an agent):** page
switches froze 0.3–0.8 s in production while the new page was built. Fixes: neo menus exist only
while open (`quickMenu.unmountOnClose`, `neo.ts`); Settings capability rows build their contents on
first open (`CapabilityRow.svelte`; the LLM row's model refresh now runs then too); the stack builds
only cards within reach (`isWithinReach` in `cardStack.ts`) and the rest one per idle moment, newest
first (`AttemptStream.svelte`), and shows the newest card without measuring (its scroll offset is
0); `PaperTimeline` tracks its size with `bind:contentRect` + scroll events instead of reading
layout, slide 220 ms; the page fade is a CSS animation (`+layout.svelte`). Desktop Feedback panel:
absolutely placed, slides by transform in 180 ms while its grid column changes in one step;
`--feedback-content-width` is a non-inheriting `@property` set only on the grid, the panel and the
bookmark (inherited, each change restyled 7,760 elements). Measured (production, click → page shown):
Chromium Settings 311 → 201 ms, Practice 347 → 210; Firefox 637 → 316, 652 → 325; Feedback toggle
drops 1–3 frames (was 4–11). Looks unchanged (≤0.04% pixels). Not measured on WebKitGTK, Android or
a real phone. Scripts/results: scratchpad `agent-perf/`.

**Released v0.1.0 (2026-11-01):** https://github.com/khizardevelops/onspot/releases/tag/v0.1.0 —
signed arm64 APK (built locally from the tag, uploaded with `gh release upload`), Linux .deb/.rpm/
.AppImage and Windows .exe/.msi from release.yml; macOS bundle job failed (not investigated). The CI
.deb binary runs on Arch with system WebKit; the AppImage aborts here with "Could not create default
EGL display: EGL_BAD_PARAMETER" (bundled Ubuntu 22.04 WebKit; known Tauri AppImage issue on rolling
distros), noted in the release. Pages live at https://khizardevelops.github.io/onspot/. Push over
SSH (`git@github.com:khizardevelops/onspot.git`): the gh token lacks the `workflow` scope, so HTTPS
pushes of workflow changes are refused. CI was broken by the gitignored model-lab vendor import
(now an `import.meta.glob`).
**Published (2026-11-01, user request):** the app builds for GitHub Pages at
`https://khizardevelops.github.io/onspot/` (`.github/workflows/pages.yml`, on push to main):
`BASE_PATH=/onspot` (vite.config.ts → SvelteKit `paths.base`, and `__BASE_PATH__` for the
phonemizer in the worker); links/`goto` use `pageHref()` (`src/lib/pages.ts`: base + trailing slash,
`trailingSlash: 'always'`); 404.html = index.html for deep links. Pages cannot send COOP/COEP, so it
is not cross-origin isolated (cloud mode unaffected; on-device models single-threaded). Verified
locally with a Pages-like server: first visit, deep link, cloud setup, a real take. Releases: tag
`v*` → release.yml (Linux .deb/.AppImage/.rpm on ubuntu-22.04, `GGML_NATIVE=OFF`; also Windows,
macOS) and android.yml (publishes only when signing secrets exist; they are set since 2026-11-02,
so a tag publishes the signed APK itself).

**Language of instruction (2026-11-01, user request):** Settings → Language → "Language of
instruction" (`settings.instructionLanguage`, default `en`; `INSTRUCTION_LANGUAGES` in
`languages/index.ts`, 21 languages, never the studied one). It replaced the per-target
`translationTarget` field: every LLM prompt gets the name via `teachingLanguages(settings)` in
practice.ts; the prompts' English worked examples get a note to answer in the chosen language.
Translation sets carry `instructionLanguage` (missing = English; `translationsCurrent` regenerates
on a change); hover meanings are keyed per language (`glossKey`: English keeps the plain hash, so
saved meanings stay). Explanation voices are keyed by instruction language (only `en` has voices);
other languages get "No on-device <X> voice yet" and cloud explanation audio. Instruction-language
text uses `dir="auto"` (Arabic/Persian/Urdu). Verified with Spanish: explanation, follow-up
translation, correction explanation, translation and hover meaning all in Spanish.
**Install fixes:** the explanation-voice row has its own Install button (the footer one only showed
while practice was blocked), the download bar names what it installs, Install skips parts already
installed, and `cachedFetch` now awaits the cache write and stores from memory when Chromium refuses
the streamed `Cache.put` ("encountered a network error", seen for Lessac every time).

**On-device explanation audio, two voices (2026-11-01, user decision):** explanations are spoken on
the device by the English voice the learner picks (Settings → Text-to-speech → "English voice";
candidates Ryan/Lessac US, Alan/Alba UK, `approval: candidate`, auditioned from hosted
`samples/speaker_0.mp3`, nothing downloaded to compare) for the English, and the selected target
voice (`settings.ttsVoice`, or the attempt's) for every tagged target-language span and the
follow-up question. `explanationSpeech.ts` splits (`parseExplanation` highlights → target voice),
runs each piece through its voice (English through the target voice's loudness chain without EQ),
trims edge silence, resamples to 48 kHz, pauses by the punctuation at each join, and feeds pieces
to `playPcmStream` (WebCodecs Opus → WebM appendOnly → MSE) as they finish; stored whole as Opus.
The worker keeps two voices resident (LRU). The English voice is its own language-data part
(`installed.explanationVoice`); practice does not wait for it. Measured in Chromium: first sound
4.5 s with both voices cold, 1.0 s warm; 15 s explanation stored as 60 KB.
**Prepared clips (on-device only):** after a take, when a card becomes active, and for the opened
session (newest first), every clip is made ahead: explanation → follow-up → correct version → what
was said → each correction's read-back; one at a time; never while the voice is not installed
(it would start a download). Play and prepare share option builders, so they hit the same stored
clip. Follow-up section centred.
A tap on an explanation that is being prepared joins it live (`LivePieces`; a tap that lands
while the preparation is still checking storage waits for it to start, `liveExplanation`). Voices are
warmed while the learner records (`warmLocalVoices`, installed voices only). During the start-up voice
check the explanation is not reported unavailable (it flickered "not installed").
Built apps, end to end (seeded take via `plugin:sql`, the app's own Install, the Explanation button):
Linux release (WebKitGTK, single-threaded WASM: Tom loads in 8.4 s, Ryan 4.6 s, Tom rtf ~0.8)
streamed, first sound 12 s cold, 0.8 s when already prepared; Android emulator streamed, first sound
13.6 s cold, Install 127 MB (64 + 63). Warm voices: 1.0 s (Chromium).
**Pending:** the learner picks the English voice by listening; then mark it `approved` in
`languages/index.ts` and record it in `docs/benchmarks/tts.md`.

**Streamed read-back + cheaper hover meanings (2026-10-31, user request):**
- Attempt tracks (`playAttemptText`, `stream: true`) stream from ElevenLabs `/stream` (opus_48000_32):
  `streamingPlayback.ts` tees the body; one copy is repackaged Ogg→WebM (Mediabunny,
  ReadableStreamSource → EncodedPacketSink → EncodedAudioPacketSource → WebM appendOnly,
  0.25 s clusters, no re-encode) into a MediaSource on the shared `<audio>` (speed/loop/seek kept;
  `durationchange` updates the length when the stream ends); the other copy is collected whole and
  stored even if playback stops or switches (credits are spent at request time). Pending entry stays
  until stored, so a second request waits for the file. Falls back to whole-file where MSE lacks
  WebM Opus. Measured: first sound 365 ms vs 1.7 s for the whole clip (stand-in server); the real
  `/stream` sent its first Ogg chunk at 1.1 s.
- Hover meanings: fetched only after the pointer rests 300 ms (a sweep costs nothing); per text
  (`ensureWordGlosses(attemptId, text)`), not both texts at once; a selection is translated
  directly (waits only for a word-meaning request already in flight), and selections survive the
  later word-meaning save (`hasWordMeanings` = words fetched, not just selections). Verified with
  mocked LLM replies.
- Tested in the built apps: Linux release (WebKitGTK 2.54: MSE WebM Opus yes, records WebM Opus,
  stand-in first sound 0.3–0.9 s, real ElevenLabs 1.1 s, stopped stream still stored) and the
  Android 16 emulator debug APK (WebView Chrome 133: same support; stand-in 0.9 s, real 1.8 s;
  the first run after install took 12.8 s, first-launch work). Not tested on a physical phone.

**Cost and speed pass (2026-10-31, user request; verified with real Groq calls):**
- Audio is Opus everywhere: recordings (24 kbps; an 11 s take = 26 KB, was ~350 KB as WAV upload),
  ElevenLabs `opus_48000_32` stored as it arrives ("Bonjour." 3.2 KB vs 16.8 KB MP3 vs ~90 KB WAV
  as stored before), OpenAI-compatible `opus` (WAV fallback per server), Piper/WAV clips encoded to
  Opus before storage (3 s: 129 KB → 12 KB). Playback no longer waits for the DB write.
- `synthesizeSpeech` registers each clip as pending before awaiting, so concurrent requests pay once.
- Evaluation: fixed system prompt first (cache hit of 256 tokens seen on Groq on a different take);
  translations only requested when `translationMode` ≠ off (default off), else null + on demand.
  Measured: 2,485 → 2,079 prompt tokens; visible output ~25% smaller on a short take; 7.4 s → 2.2 s.
- `preloadWords` (unused, one paid request per word with cloud TTS) deleted.
- Settings shows ElevenLabs credit cost per model (Multilingual v2 = 1/char, Turbo v2.5 = ½).
- Not done (offered): converting already-stored WAV clips; an explanation auto-play toggle;
  streaming TTS. Groq free tier is 8,000 TPM (~2–3 takes a minute).
- New dep: `mediabunny` 1.61.6 (MPL-2.0, exact pin; 96 KB lazy chunk).

**Touch screens: own word selection, no platform selection; no scrollbars on phones (2026-10-31,
user request):** Android's handles and Cut/Copy menu came up on every long-press meant to translate
words. On `(hover: none) and (pointer: coarse)` app.css sets `user-select: none` +
`-webkit-touch-callout: none` on html (inputs/textareas/contenteditable stay selectable).
`TouchWordSelection` (wordSelection.ts) replaces it in transcripts: long-press a word (400ms; >10px
movement first = scroll), drag to grow by words (touchmove non-passive, preventDefault while
selecting), lift → `meanings.showSelection` translates; touchend preventDefault stops the lift
playing the word; a tap anywhere (`click` capture) clears it; one finger selection across all
transcripts. The selection is app state (`marked` + `markedByTouch` in Transcript.svelte), never the
document selection. Correction buttons opt into `user-select: text` only off touch screens; a double
tap no longer selects on touch screens. Mouse selection unchanged (still the document's, copies).
Scrollbars: the global `::-webkit-scrollbar` styling made Chrome/WebView draw a solid 10px strip;
on touch screens and ≤640px every element gets `scrollbar-width: none !important` + hidden webkit
scrollbar. Desktop keeps its scrollbars. Verified with CDP touch events (long-press/drag/lift/tap/
swipe) in phone emulation; real-device check pending (needs a new APK).

**Edge-to-edge cards on phones (2026-10-31, user request):** at ≤640px the stack cards have no side
inset (only `env(safe-area-inset-*)`), square corners (`--attempt-radius: 0`) and no tilt
(`--card-tilt: 0`; `cardPose` now writes `rotate(calc(<tilt>deg * var(--card-tilt, 1)))`, so the
stage decides). The card's own 16px padding keeps the text off the edge; the tape, the drop and the
shrunken buried card tell the cards apart. Desktop unchanged (inset, ±0.4° tilt, 6px corners).

**Two-row Feedback header on phones (2026-10-31, user choice):** at ≤640px the header wraps: the
filter name (on its tape), stats and close on row one; the severity filter spans row two with four
equal segments (83px each at 390px). Every label fits ("All feedback", "Suggestions", …) at 390 and
360px. Desktop keeps one row; the icon-only name below a 340px panel now applies only above 640px.
Options considered: filters down the hole margin (rejected: re-widens the margin), name above the
cards.

**Narrower Feedback margin (2026-10-31, user request):** binder holes 7px at 4px from the edge, red
margin line at 20px, content from 28px (was 10px/12px holes, line at 32px, content at 44px), giving
the correction cards and header 16px more width.

**Phone bar without the session line (2026-10-31, user request):** the phone's second bar row no
longer shows "session · language · level · mode" (user: useless, takes space); it keeps the small
buttons on the right, and the level/progress while recording or processing. Desktop keeps the line.

**Android release APK built (2026-10-31):** `bun run android:build` → signed (CN=onspot, v2),
arm64-v8a, `app.onspot.desktop` 0.1.0 (versionCode 1000), 44.8 MB, at
`src-tauri/gen/android/app/build/outputs/apk/universal/release/app-universal-release.apk`. It first
failed in the Tauri CLI's version check: `@tauri-apps/plugin-http` 2.8.3 / `plugin-opener` 2.7.2 (npm)
vs the Rust crates 2.7.0 / 2.5.5 (crates.io had nothing newer). The npm packages are pinned to
`~2.7.0` / `~2.5.5` in package.json; the app's `@tauri-apps/api` stays 2.11.1 (matches `tauri`
2.11), the plugins carry their own nested 2.12.4. Unpin when newer Rust crates are published.

**Rejected JSON replies are repaired or retried (2026-10-31, user bug report):** Groq answered HTTP
400 `json_validate_failed` for a complete translation reply with one stray quote (`…}]"}}`) and the
raw error reached the user. `chatCompletion` (json mode) now reads `failed_generation`, repairs it
with `adapters/llm/jsonRepair.ts` (stray quote between closing brackets, trailing commas; only when
plain parsing fails, and only kept if the result parses) and returns it; if it cannot be repaired it
retries the request once, then throws "…'s reply wasn't valid JSON. Please try again.".
`extractJson` uses the same repair as its last resort (local servers do not validate).
`jsonrepair` (npm) was tried first and cannot fix this slip (it reads the quote as a new key).
The translation heading is just "Translation" (the "of what you meant to say" note was removed on request).

**Compact display type on phones (2026-10-31):** "You said" / "Did you mean to say?" use
`COMPACT_TRANSCRIPT_FIT` (max 19px, 120px fill target, line-height 1.45) when the text column is
under 480px, instead of 24px / 190px / 1.6, so one sentence takes ~140px instead of ~230px and a
typical take fits a phone screen without scrolling inside the card. Reading text (explanation,
translations, 15px) is deliberately not reduced: below that it gets harder to read for little gain.

**Translations are of the correct version (2026-10-31, user request):** idiomatic, literal,
word-for-word and the word breakdown translate `correctedText` ("Did you mean to say?"), never the raw
transcript (which can be nonsense); for an error-free take the two are the same text. The evaluation
prompt says so; `generateTranslations(text)` is given `correctedText || transcript`;
`TRANSLATION_SET_VERSION = 3` (db/types). Older (v2, transcript) sets are not shown: choosing a view
regenerates, and with translations on by default only the active card refreshes itself (one call,
not one per card).
Speak button: 34px round on phones, 32px on desktop.

**Phones: the bar is at the bottom (2026-10-31, user request):** at <=640px `AppHeader` takes
`order: 99` (every page is a flex column), with a top edge and upward shadow and
`env(safe-area-inset-bottom)` padding; `viewport-fit=cover` is set and `main.app-page` pads
`env(safe-area-inset-top)` on phones. Menus flip upward on their own (`onScreen`). Practice's notice
strip sits just above the bar; the phone timeline rises from just above it; toasts and the
language-download card are raised to clear it. Round icon buttons: neo gives `.neo-icon` a
`margin: 0 5px 0 -5px` and packs it left whenever the button has a children snippet (even an
empty one), so icon-only round buttons reset both (measured centred to 0px).

**One bar on Practice: the composer is gone (2026-10-31, user request):** the prompt and its
controls live in the top bar. The heading is the prompt (serif, up to two lines) with a session line
under it (session title · language · level · mode). Actions: idle → New prompt (icon) + Start
speaking (or the setup button); recording → live level + timer, Discard, Stop & analyze; processing
→ status + progress, Cancel. The prompt stays visible while recording. Then a divider, Exam/Casual
(hidden while recording/processing) and the session menu. `AppHeader` folds the navigation into ☰
whenever the bar is under 900px wide (`@container app-header`), so a window shared with the Feedback
panel gives the prompt room; it also takes a `below` snippet for a second row inside the bar, which
Practice uses on phones (row 1: prompt + round mic/stop + ☰; row 2: session line, or level/progress,
then New prompt, timeline, Feedback, menu). Setup, usage and error notices are a slim strip under
the bar (`.bar-notices`). Measured: bar 49px (one-line prompt) / 67px (two lines) on desktop, 85px
on phones (was header + composer ≈ 158px desktop, 108px phone); takes run to the bottom edge.

**Feedback header, stats, bookmark polish (2026-10-31, user critique):** the header is one toolbar:
filter name (serif, opens the by-type menu; becomes a filter icon below 340px of header width), a
neo `NeoTabs` segmented control with equal 34px segments of icon + inline count (no floating
badges; empty counts faded; active segment raised in its severity colour), a divider, then stats and
close as identical flat `NeoButton`s. All controls share `--toolbar-height` (32px, or the 36px touch
floor) and one centre line; nothing overflows at 1024px, 1280px or 390px. The session-stats sheet
is the darker notebook paper and its cards are white card stock with an edge, a lit top and a
layered shadow. The bookmark tab is manila card stock (SVG grain and fibres, crumple shading, a
crease, deckled outer edge, fold shade, paper drop shadow) with the error count in Caveat "red
pencil". The follow-up is framed by four teal corner marks (⛶) joined by a faint dotted line (1px, lighter teal, stopping short of the corners); all background gradients in `ExplanationText.svelte` (user request).
The filter name sits on a strip of light crepe masking tape (`.filter-name::before`: SVG crepe
creases across it + grain + sheen; the user found the first, flat version too dark and textureless; torn ends,
-1° tilt, overhanging into the gaps so it costs no width) so its text is not crossed by the ruled
lines. The paper timeline uses its own `--timeline-margin` (14px, or the page gutter if smaller)
instead of the 28px page gutter; cards keep 16px from it.

**Feedback panel follow-up (2026-10-31, superseding the first bookmark):** the bookmark is a **paper
index tab** (construction paper with `--paper-key` grain, cut outer corners, typewriter error count;
blush with errors, sage when clean) attached to the sidebar's left edge (`right: var(--feedback-width)`,
`z-index` under the sidebar). Open, it is tucked behind the sidebar (`translateX(105%)`, inert);
collapsed, it pokes out 30px. Desktop: the sidebar keeps its width and its grid column animates to
0, so it slides out whole (inert, shadow off) and the tab rides the edge then pops out (200ms delay,
slight overshoot); tucking is a quick 240ms. Tablets: the panel is hidden when closed and the tab
tucks off the right edge. Phones: no tab (top-bar button). The panel casts a shadow onto the takes
(left on desktop, upwards on tablets). The paperclip is gone. The severity filter is neo-svelte
`NeoTabs`/`NeoTab` (inset track, neo's raised active tab, 32px round keys) with `NeoBadge` counts
in the corners. neo puts `tabProps.class` on the tab wrapper and other props on the inner button;
passing `class` to `NeoBadge` replaces its positioning class (`neo-badge-pill`), so the badge is
styled through `.neo-badge-pill`; `slide`+`pill` drew no indicator at this size, so plain tabs.

**Feedback panel as a notebook page (2026-10-31, from the user's `feedback-bar.html` mockup + guide):**
`FeedbackPanel.svelte` rewritten (markup and styles; filtering, transcript linking, details, stats
logic kept). Notebook paper with grain, a red margin line at 32px and binder holes; content from
44px. A pinned card-stock header (blue rules, margin line, deep shadow, CSS paperclip) holds the
current filter's name (fades on change; it opens the by-type menu: All / Grammar / Register /
Fillers / Style), an inset icon-only filter track (All, Errors, Warnings, Suggestions; count badges;
`role="radio"`, aria-labels with counts), the stats toggle and close (rail icon on desktop, chevron
below 1024px). Corrections are white 4px cards with masking tape, one-line "wrong → right", gloss,
and an expandable details strip (explanation highlights rendered via `parseExplanation`, never raw
tags). Session stats are a bottom sheet inside the panel (`translateY(100%)` closed, zero layout
space) with one row of four white cards, Courier Prime values. Closed panel: a handle (rail on
desktop, 36px bar on tablets). The panel's own playback buttons were dropped (the take card has
them). Also fixed: the composer's prompt could not shrink at tablet widths (Start speaking ran off
the edge at 820px).

**Scroll direction, translations, tilt (2026-10-31, user requests):**
- *The pile scrolls the way text does.* Scroll top = newest take on top; scrolling down lifts the
  top card up into the slot and uncovers older takes, scrolling up drops newer ones back
  (`stackPosition` uses `1 - scrollTop/range`; `scrollTopForCard` mirrors it). Inside a long card
  the wheel first scrolls its text the same way, so one direction everywhere. The paper timeline is
  newest first (`rows`, `rowOf`), so its ink dot also moves down. A new take: the stage is put back
  on the previous newest card, then the new one drops onto it at scroll 0.
- *Translations* are a yellow sticky note on the card (`.card-translation`, see decisions.md), with a "Translation" label row like the other tracks, a
  definition grid with margin labels (stacked on phones), the idiomatic alternative as an "or …"
  line, `.pencil-link` text toggles (app.css; also the follow-up's Show English), and "Each word" as
  a dotted-leader vocabulary list in CSS columns. `.translation-surface` and `.inline-chip` are gone.
- *Tilt* within ±0.4° (`CARD_TILTS_DEG = [-0.3, 0.35, -0.2, 0.4]`).
- *Translation note rows (user follow-up):* each variant is a ruled row on the note (`ul.translation-rows`,
  CSS subgrid: tag | text | toggle), the label a solid amber tag, its toggle on the row's first line
  at the right ("+1 alternative", "Each word"), rows underlined so a toggle reads as its row's. Phones:
  tag and toggle share the first line, text below. The word list spans the note in up to 4 columns
  and skips punctuation-only entries. Follow-up: a dashed rule separates it from the explanation and
  "Show English" sits right after the "Follow-up" label.
- *Card gap* under the header: `clamp(24px, 5vh, 44px)` on desktop (was up to 80px), 16px on phones;
  the tape still has room above the card.

**Paper cards, page gutter, compact bar and the phone layout (2026-10-31, user requests):**
- *Index cards:* `AttemptCard` is paper (`elevation 0`, no glass): warm card stock + `--paper-key` grain,
  6px corners, aged inset edges, a red rule under the header (`.index-card-header`) and faint blue
  rules on the body (`.index-card-lines`, they scroll with a long take). `AttemptStream` splits each
  pile card into a shell (pose, shadow, tape) and `.stack-card-body` (clip + inner scroll), so the
  masking tape (`.card-tape`, torn `clip-path`, leans alternately) sits outside the clip.
- *Gutter:* `--page-gutter` (28px, 12px at <=640px, app.css) is the edge margin for the top bar, the
  cards, the timeline and the composer; their edges line up.
- *Compact bar:* AppHeader 48px desktop / 46px phone, 32px nav keys, 15–16px titles; Exam/Casual
  uses `size="sm"`.
- *Phones (<=640px):* top-bar buttons for the timeline (`Layers`, `data-timeline-toggle`, opens the
  paper hanging from the stage top, current take scrolled into view) and Feedback (count badge; the
  closed panel is `display: none`, no 36px handle); Exam/Casual moved into the ⋯ menu while the
  session can still change mode, and the subtitle always shows the mode; the composer is one row
  (prompt + round New-prompt and mic buttons, no eyebrow), recording is one row too. Measured: bar
  46px, composer 62px (was 158px), cards 368px wide, stage the full 844px.
- *Touch floor:* `--touch-target` 36px (was 44px) and 34px plain buttons, by user request ("buttons
  too big"); segmented controls follow it.
- *Feedback tabs:* labels had `line-height: 1` + `overflow: hidden`, cutting off descenders; now 1.35.

**Top bar instead of the navigation rail (2026-10-31, user request):** the 56px vertical rail is gone;
`components/AppHeader.svelte` is one bar each page renders at its top: logo, New session, Practice /
History / Insights / Settings keys and the light/dark toggle on the left, then the page's heading
(`title`, or a `heading` snippet) and its own controls (`actions` snippet). Practice renders it above
the attempt stack only (replacing the session header), so the Feedback panel keeps its full height;
History, Insights and Settings moved their h1 into it. At <=640px the keys fold into the ☰ menu at the
end of the bar (no floating overlay any more). The theme moved to `stores/theme.svelte.ts`
(`theme.current`, `applyTheme`, `toggleTheme`); the rail's paper texture, `--rail-bg` and
`--page-edge-shadow` are gone. Dev pages (model lab, STT bench, UI sandbox) have no bar.
**Timeline hover fixed + phones:** the hover area (`.timeline-sheet`) never moves, only
`.timeline-lift` inside it slides and scales, so the pointer can no longer fall off the moved
element and loop. Hover expansion only under `@media (hover: hover)`; touch opens it with a tap
(`open` state), a tap on a take jumps and closes, a tap outside closes. Phones show a 26px strip and
cards leave 38px for it.

**Attempt card stack + paper timeline (2026-10-31, user request from a stationery HTML demo):**
`AttemptStream.svelte` is no longer a scrolling list. The stage scrolls through a track one
stage-height per take while a sticky deck holds absolutely-positioned cards; `cardStack.ts` turns
the scroll offset into a stack position (`scrollProgress → position S → activeIndex + fraction F`,
the demo's math) and poses each card: the next take drops in from behind the header
(`translateY(-150%) → 0`, always sharp), the card it lands on stays crisp until F > 0.35, then sinks
to the buried pose (20% down, 0.92 scale, 8px blur, 0.8 brightness, 0.5 opacity). Cards tilt
-0.5/0.8/-0.3/1deg. Only the top card and three buried ones are painted. When scrolling stops (120 ms),
the stack **locks onto a card** in the direction of travel (a move over 10% of a card goes on, a
nudge falls back), so it never rests half-dropped and one wheel notch = one card; **the card on top
is the selected take** (Feedback follows it). A take taller than the stage is capped and scrolls
inside itself, only while resting on top. `PaperTimeline.svelte`: aged-paper strip (torn edge,
tape, red margin line, Caveat + Courier Prime via @fontsource) at the stage's right edge; ticks + a
red ink playhead that follows S; hover/keyboard expands it to take numbers and transcripts; click
jumps (`scrollTo smooth`). Hidden when the stage is under 560px wide (phones). Arrival drops the new
take over 1050 ms, animated in stack positions so a composer resize mid-drop cannot derail it.

**Spoken explanation + three-track attempt card (2026-10-30, branch `feature/language-delivery-mode`):**
each card has three tracks, each with a play button and its text: **You said** (the transcript,
spoken by the target voice), **Did you mean to say?** (`correctedText`: the learner's own sentence
with mistakes fixed, natural but faithful; the row is hidden and a "Correct" pill shown when it has
the same words) and **Explanation** (new `attempts.explanation`, migration 7: compact coaching in the
language of instruction with `<wrong>/<right>/<key>/<ask>` highlight tags, see
`adapters/llm/explanation.ts`). The explanation auto-plays after a take. The separate `naturalSpeech`
rewrite and the `summary` are retired (columns kept for older app versions; summaries copied into
`explanation`). **Explanation audio is cloud-only for now** (user decision: cloud-first; local voices
only speak the target language) — with Local TTS the button is dimmed and explains why. The Feedback
panel no longer shows the summary; its header plays the correct version.

**ElevenLabs voices (2026-10-30):** free plans cannot use Voice Library voices via the API (402). The
picker lists library-copied voices only when the plan is known to be paid (restricted keys cannot
read it); a 402 at speech time is remembered per key, the voice switches to premade Alice
`Xb7hH8MSUJpSbSDYk0k2` with a toast and the reply is retried; the stale hard-coded ids are gone.

**Word-granular selection (2026-10-31):** in "You said"/"Did you mean", a word is the smallest
selectable unit (`components/wordSelection.ts`). Mouse: press-and-drag selects whole words (the
browser's letter selection is prevented on mousedown; the native selection is set with
`setBaseAndExtent` on word boundaries, so it draws and copies normally), double-click selects one
word, Shift+click extends; the click that ends a selection doesn't play the word. Touch keeps the
platform long-press handles and snaps them out to whole words once dragging pauses.
The selection is drawn as a **highlighter stroke** (2026-10-31): `Transcript.svelte` tracks the selected
word range live on `selectionchange` (`selectedWordRange`), puts `marked`/`mark-start`/`mark-end` on
the word and gap tokens (gaps are now `<span>`s, always, so the DOM under a live selection never
changes), and hides the native `::selection` colour while marks show. Translucent yellow band with soft
edges and a faint streak, pooled ink at the start, chisel-slanted ends via `clip-path` inside a
margin/padding overrun that cancels out (no text moves); muted amber in dark theme.

**Phrases (2026-10-30):** the gloss call also returns *expressions* (words that only make sense
together: "pommes de terre", "tout à fait", "il y a"), validated (2–6 words, in range, no overlaps).
Hovering a word in one highlights the whole expression; the label shows the expression's meaning and
the word's own meaning on a second line. Any range can be selected with the browser's own selection
(drag, double-click, long-press handles) and is translated in context (`translatePhrase`), saved with
the take (`TextGlosses.phrases`, origin `selection`). Logic in `components/transcriptMeanings.svelte.ts`.

**Hover translations and follow-up audio (2026-10-30):** hovering (or tapping, on touch) a word in
"You said" / "Did you mean to say?" shows its in-context meaning. The first hover fetches meanings for
all of the take's words in one LLM call (`adapters/llm/glossary.ts`, aligned to `glossWords()` =
the transcript's word tokens), saved as `attempts.word_glosses` (migration 9, keyed by text hash),
so later hovers are instant and offline. One floating label app-wide (`WordGloss.svelte`, on
`<body>`, `@floating-ui/dom`). The follow-up question has its own play button (track `followUp`),
which also works with Local TTS since it is in the target language.

**Follow-up question (2026-10-30):** the LLM returns `followUp: { question, translation }` (migration 8,
`attempts.follow_up` JSON) instead of an `<ask>` tag in the explanation. The card shows a Follow-up
block under the explanation; the translation (language of instruction) is hidden behind a
"Show English" chip. The explanation audio ends with the question; the translation is not spoken.
Older takes' `<ask>` question is lifted into the same block (no translation).

**Usage monitor (2026-10-30):** Settings → **Usage** tab (`#usage`) shows, per step, what is left:
Groq per model (tokens/day, requests/day, tokens/minute; Whisper audio/day, /hour, requests/day),
ElevenLabs per account (characters, refill date), DeepSeek balance, OpenAI live headers, local =
no limits. Each meter names its source (account API / live headers / refusal / counted on this
device vs Groq's published limits) and turns into "≈ N takes / read-alouds / minutes left". Practice
shows one notice line when something is low or used up. Code: `src/lib/usage/`; design in
`docs/architecture/usage.md`. Browsers cannot read Groq/OpenAI rate-limit headers (CORS), so the web
build counts; Tauri reads them live (unverified at runtime).

**Per-step processing + ElevenLabs (2026-10-25, branch `feature/language-delivery-mode`):**
Settings has two tabs — **Learning** (language, level, mode and the three processing rows) and
**Data** (storage, export/restore, cloud sync). Speech-to-text, the LLM and text-to-speech each have
their own **Local / Cloud** switch and inline disclosure; there is no global preset:
- Speech-to-text: Local Whisper or Cloud Groq Whisper.
- LLM: a cloud LLM or a local OpenAI-compatible server (LM Studio/llama.cpp/Ollama); key optional;
  Tauri uses the HTTP plugin so local servers need no CORS.
- Text-to-speech: Local Piper, Cloud ElevenLabs, or an OpenAI-compatible speech API (OpenAI/local).
  Both cloud providers keep separate keys/models/voices.
`stores/processing.ts` is the single requirement model for the three row statuses, the footer and the
Practice gate; `languageData.ts` downloads only the required local parts (cloud-only = no speech
download). The first-run picker asks for the three Local/Cloud choices after the language; the old
Balanced/Cloud/Private presets are removed. Settings keeps tabs/details mounted (`class:hidden` or a
`0fr` grid) because neo 1.2.0's `NeoSelect` throws `state_unsafe_mutation` when it unmounts;
transient **model** lists use a text input + fetched chips, and voices use the `VoicePicker` modal.
Browser-verified: independent rows,
all-cloud vs all-local/mixed downloads, gate routing, ElevenLabs/OpenAI switching and persistence,
keyless local LLM (mock server), 390px layout. Not verified: a live ElevenLabs key, a real local LLM
server, and the Tauri desktop runtime for the local-server path.

**Voice pickers and row layout (2026-10-25 bug pass):** the three voice pickers open a dedicated
modal (`components/settings/VoicePicker.svelte`): compact trigger with the selected name and one
detail line, then a searchable, scrollable list with a pinned footer (Preview, Refresh, Done) that
fits a 390×600 viewport. Options carry a detail line (Piper size/rate, ElevenLabs
language/accent/gender/age/use case, OpenAI voice character); built-in ElevenLabs ids are named and
account voices load automatically when a key exists. Arrow keys/Home/End walk the list; the search
field focuses only on a fine pointer so phones do not open the keyboard unasked. Detail text uses a
foreground/muted mix so the 12px line clears AA on the tinted selected row (7.65–9.93:1).
`CapabilityRow` pins its controls (`flex: 0 0 auto`) and lets the text column shrink
(`min-width: 0`), so the chevron stays inside the card at every width from 320 to 1440.
`initSettings()` no longer reverts a choice made while the database was still loading.

**BYOC sync (2026-10-25, branch `feature/byoc-sync`):** Phase 3 is implemented. Settings →
Cloud sync supports **Google Drive** (app-private `appDataFolder`; desktop loopback PKCE, web
Google Identity Services) and **WebDAV** (browser `webdav` package with server CORS, native
Tauri HTTP otherwise). Sync is manual and whole-database: both sides are compared first, upload is
safe, and using the cloud copy always asks because it replaces local data. Change detection uses a
device-local monotonic revision (`src/lib/adapters/db/revision.ts`) bumped by every adapter write,
not file hashing — SQLite images are not byte-stable. Downloads go through
`importSqliteBytes()`, so the existing header/schema checks, quota pre-check and rollback apply;
Tauri additionally gets a schema-text check. Desktop OAuth callback parsing has Rust tests.
Web-verified against a local WebDAV server: upload, no-op, remote conflict, cloud restore,
keep-device upload, corrupt-remote rejection. A live Google account was not available, so Drive is
code-complete but runtime-unverified. iOS is still deferred (`docs/architecture/platforms.md`);
Windows `.exe`/`.msi` and macOS/Linux bundles are produced by
`.github/workflows/release.yml`. Source files now carry AGPL SPDX headers
(`bun run spdx` / `spdx:check`).

**SvelteKit 3 (2026-10-04, branch `migration`):** Kit 3 / adapter-static 4 / Vite 8.3; config is
in `vite.config.ts`; imports are `#lib/...` with extensions. See decisions.md.

**2026-10-03 audit:** a multi-agent UI/UX/bug pass landed fixes (commit `4bc2d94`) across shell, Practice,
History/Insights/DB, Settings and the speech/LLM adapters; see last-session.md for the list and
what remains runtime-untested. Follow-ups the same day: recording is gated on a configured LLM
provider (`llmConfigured`), wrong-language takes are flagged as one error, attempt cards use
minimal insets, and a DB lock held by another tab is retried ~3.5s then explained.
**Japanese (2026-09-25):** candidate language (dev builds only): whisper-small q4 `japanese`,
piper-plus voices with OpenJTalk/jpreprocess WASM G2P in the TTS worker; see
`docs/architecture/supported-languages.md` and last-session.

**UI library (2026-09-24):** every component is @dvcol/neo-svelte (NeoThemeProvider in the root
layout, token bridge in `app.css`); shadcn-svelte, bits-ui and `src/lib/components/ui/` are gone.
Older notes below that name shadcn primitives describe the pre-migration implementation.

The **onspot** product UI and core practice pipeline are implemented. The current Practice view
uses an Apple-inspired glass-and-gradient shell, a scroll-driven stack of attempt cards with a paper
timeline (the card on top is the selected take), compact severity filters, and progressively disclosed feedback/translation detail.
Local Whisper, SQLite, and now Piper TTS all run in workers; the UI thread is kept for interaction.
All four inception phases are implemented; a real local Whisper + LLM end-to-end proof, a live
Google Drive run, and the Piper Tom EQ/loudness pass remain verification/polish work.

**Persistence boundary (diagnosed 2026-09-20; SQLite restore added 2026-09-24):** the web build
persists only to OPFS for its exact browser profile and origin. It neither discovers data from
another port/profile nor syncs it. A fresh profile at `http://localhost:5173` initializes
successfully but is empty. A legacy JSON backup at
`/home/khizar/Downloads/onspot-export-2026-09-18.json` contains 5 sessions / 11 attempts
/ 14 corrections. The Settings storage card restores that legacy JSON format by merging it into
the current local DB; it does not erase unrelated data. It now also imports the `.sqlite` backup
this app exports: `Restore database` replaces the whole local database from the file (OPFS
`SAH.pool.importDb` on web, close + overwrite `onspot.db` on desktop), migration-runs it, reloads
settings and reopens the newest session. The user can still need a restore when changing browser
profile, origin, or web ↔ desktop runtime, because no sync service exists yet; the `.sqlite`
backup is now the complete, one-file way to move between them. Web boot also asks the browser for
durable storage and releases its OPFS worker at `pagehide`; transient startup failures retry rather
than poisoning the DB singleton. The user can still need a restore when changing browser profile,
origin, or web ↔ desktop runtime, because no sync service exists yet. `initPractice()` now
rehydrates the newest stored session and its attempts/corrections on every fresh app context;
previously the DB was populated but Practice always looked empty after refresh. Vite is strict on
`:5173` to prevent an unnoticed port change from selecting a fresh OPFS origin. History reports
database startup failures separately from a genuinely empty store and provides Retry plus a
direct legacy `.json` restore. Importing from History or Settings hydrates Practice immediately.
The legacy backup was restored into Google Chrome's real `Default` profile on 2026-09-20 and
verified across reload/relaunch: 5 History sessions and the newest 2-take Practice session load.

**Paper segmented control (2026-09-20):** `PaperSegmentedControl.svelte` is the reusable
Exam/Casual-style control. It owns Tabs' radius/padding (default 14px outer folded board / 10px
convex key), uses a `scroll`-attached paper texture so translation cannot snap a fixed texture,
and slides directly in 160ms with no spring/press scale. The selected key—not merely its text—is
semantically tinted (`error` red for Exam, `brand` teal for Casual) with a centred halo on all
four sides. Its board is inset/folded; the key's lower/right contours stay outward. No white
top-left highlight is used in light mode. Settings links to `/ui-sandbox/`, an isolated dummy-data
interactive UI lab that imports no product stores or services.

**Mobile shell (2026-09-20; superseded 2026-10-31: the ☰ menu is now inside AppHeader):** at <=640px the desktop rail is fully hidden and no bottom
navigation row exists. `+layout.svelte` provides one fixed 44px hamburger overlay in the existing
top chrome; its disclosed shadcn menu contains New session, all routes, and theme. It does not
participate in the grid, so `<main>` gets the full viewport height (browser-verified: 844px of an
844px phone viewport). Practice reserves horizontal—not vertical—space for that overlay and uses
a 52px compact header. The collapsed Feedback strip remains product content, not navigation.

**Immediate paper theme changes and feedback disclosures (2026-09-20):** `PaperTexture.svelte`
does not clear its active texture on a light/dark parameter change; it keeps it visible until the
replacement resolves, while `+layout.svelte` prewarms both appearance variants for page and rail.
Feedback's mobile closed handle is 36px. Its top header, correction rows, and stats row have one
trigger apiece with their chevron inside; no generic hover background/transition remains on those
disclosure controls.

The earlier model-selection lab is complete. Its approved STT/TTS choices and evidence live in
`docs/benchmarks/`; do not re-litigate them without new evidence.

## Language system (2026-09-15)
- `src/lib/languages/index.ts` is the single source of truth for supported languages. Each
  `LanguageDefinition` carries the STT model, the approved Piper voices, per-voice audio
  processing profiles, seed prompts, and an `approval` record (who tested it, when, evidence).
  Only `approval.status === 'approved'` languages are offered; French is the only one.
- First run shows `LanguagePicker.svelte` (gated on `settingsReady` so returning users do not see
  a flash). The choice is persisted as `targetLanguage` (`''` until chosen; legacy `'French'`
  values are normalised to `'fr'` in `initSettings`).
- Downloads are deliberately manual: Practice shows a gate telling the user to open
  **Settings → Language data** and click Download. `stores/languageData.ts` runs
  `preloadLocalSTT` then `preloadLocalVoice`, reports one combined 0–100 figure, and
  `cancelLanguageDownload()` terminates the workers mid-flight. `LanguageDownloadBar.svelte` is
  mounted in the layout, so the progress bar and Cancel follow the user across routes.
- TTS output is post-processed per voice (`LanguageVoice.processing` +
  `src/lib/utils/audioEffects.ts`): high-shelf EQ, compressor/limiter, makeup gain, peak
  normalization. Piper Tom carries the listening-test correction; the other voices are raw.
- **Settings layout (2026-09-18, from `prototype/to-be-implemented/Settings.html`).** Five titled
  shadcn `Card`s: Language (selects + language-data `Item`), AI provider (BYOK) (provider → key →
  model + Refresh → note/links `Item` with Test connection), Transcription (asks for a Groq key
  when cloud STT is on and the LLM provider is not Groq), Voice & audio (engine, voice,
  Advanced-only Equalizer, Voice preview), Storage. Rows are shadcn `Field` (responsive
  orientation); keys use `InputGroup` with show/hide; General/Advanced is a `ToggleGroup` styled as
  a sliding segmented control (Advanced default). Blocks live in `src/lib/components/settings/`.
- **4-band EQ + volume.** Bass (200 Hz low shelf), Body (500 Hz peaking, Q 1), Presence (1.2 kHz
  peaking), Treble (3.2 kHz high shelf), ±12 dB, plus a separate Volume output fader.
  `AudioProcessingProfile.body` / `VoiceTuning.bodyDb` are new; `tuningSignature` appends Body only
  when non-zero, so audio cached before Body existed keeps its key. `VoiceEqualizer.svelte` uses
  the shadcn `Slider` (vertical, `thumbPositioning="exact"`), plots the response from Web Audio's
  own `BiquadFilterNode.getFrequencyResponse` on a 100 Hz–8 kHz log axis (0 dB = approved sound),
  and names each thumb for screen readers via a small action.
- **Shared processing chain.** `createProcessingChain()` in `utils/audioEffects.ts` builds the EQ,
  approved compressor, makeup, normalization, volume and limiter as Web Audio nodes. `processPcm`
  renders it offline for read-backs (bit-identical to the previous implementation, verified);
  the Settings preview runs the same graph live.
- **Live voice preview.** `stores/ttsPreview.ts` synthesizes the preview sentence once **raw**
  (`synthesizeSpeech({ raw: true })`, cache signature `raw`) and plays it through the live chain
  in its own `AudioContext` at 22.05 kHz. Moving a fader calls `chain.setTuning` (smoothed
  `setTargetAtTime`) — no regeneration. Loop is the preview's own `source.loop`; Pause suspends
  the context; leaving Settings stops it. Cloud previews play unprocessed.
- **SQLite export.** Settings → Storage → Export .sqlite writes the whole database: every table,
  recordings and all cached TTS audio (`audio_assets`), settings, schema version. Web:
  sqlite-wasm `sqlite3_js_db_export` in the OPFS worker, saved with `browser-fs-access` (native
  Save-as where supported, download otherwise). Desktop: `VACUUM INTO` a temp file, read with
  `@tauri-apps/plugin-fs`, saved via `@tauri-apps/plugin-dialog`. API keys (localStorage) and
  downloaded models (Cache API) are not included. The old JSON export is gone.
- **SQLite import.** Settings → Storage → Restore database and History's empty state accept the
  `.sqlite` export back. `importSqliteBackup()` (utils/export.ts) checks the 16-byte SQLite
  header, calls `importSqliteFile()` on the adapter, then `initSettings()` +
  `hydrateLatestSession()`. Web: the worker makes the connection's main database the backup with
  `sqlite3_deserialize()`, `pool.unlink('/onspot.db')`, rewrites it with `VACUUM INTO`, then
  reopens — deliberately avoiding `pool.importDb()`, whose large raw OPFS write short-writes on
  some Firefox-family browsers (`Unknown write() failure.`). Desktop: the SQL pool is closed, the
  imported bytes overwrite the plugin's `onspot.db` in the app config dir, stale
  `-journal`/`-wal`/`-shm` sidecars are removed, `init()` reopens and migrates.
  `RestoreDatabaseButton.svelte` owns the file picker and an AlertDialog confirm because the
  import replaces (not merges) local data; its Action handler closes the dialog itself (bits-ui
  2.19 `Action` does not). The legacy JSON restore still merges separately. Browser-verified:
  Chromium 19/19 + 8/8, Firefox 7/7 + 7/7 (real-backup table parity and integrity, v5→v6
  migration, export → wipe → import, settings reload, invalid-file rejection, post-import
  writes/export); the Tauri path awaits a runtime test.
- **Paper texture.** `components/PaperTexture.svelte` wraps `@paper-design/shaders` (vanilla
  `ShaderMount`, same params→uniforms mapping and image prep as their React wrapper). It renders
  once, snapshots to WebP, disposes the WebGL context and caches the image in the Cache API
  (`onspot-paper-v1`, keyed by size bucket + DPR + params); later loads use no WebGL. The layout
  shows a soft page paper behind everything and a laid (ribbed) paper in the rail, per theme.
  Page surfaces (practice grid/stage, composer fade, feedback panel) are translucent so it shows.
- **Sheets & page (2026-09-19).** Cards are frosted `.sheet`s; the page is a `page-sheet` laid on
  the rail (see rules/style.md). The earlier stitched binding and sheet texture are gone.
- **Colour hierarchy (2026-09-18).** Paper → deep paper (rail) → sheet (cards) → inset →
  control (sea-glass, all neutral buttons) → selected/primary (teal) → semantic; documented in
  `rules/style.md` and at the top of the `:root` block in `app.css`. Paper texture is gently
  crumpled (no heavy grain).
- **Paper surfaces & relief (no plastic gradients).** The page texture is published as
  `--paper-page` on `<html>`; `.paper-surface` (app.css) paints it with `background-attachment:
  fixed`, so any surface is cut from the same sheet and lines up with the page. Used by the
  Practice header, the composer fade (masked), History session cards, the
  Exam/Casual knob and the rail keys. Relief tokens: `--paper-emboss(-hover)`, `--paper-deboss`,
  `--paper-press-tint` (plus `--neu-raised*`/`--neu-pressed*` for larger cards). Rail keys are
  page-paper tiles on the ribbed rail, embossed; the current page is debossed and shaded. The
  mode switch is a debossed channel with an embossed paper knob and a glowing indicator.
- **History.** Sessions are grouped by calendar day (Today, Yesterday, weekday within a week,
  then full date; `Intl.DateTimeFormat`) with a count per day, and sorted by start date via a
  shadcn DropdownMenu (Newest / Oldest first, remembered in `localStorage`
  `onspot.history.sort`). Cards are sheets (`bg-card`, border, `--shadow-card`), no motion and no
  fixed-attachment background (that made scrolling glitchy). Regex / Case sensitive are shadcn
  `Toggle`s folded behind an options toggle next to the search box.
- **Feedback panel.** Header: title trigger · count · recording + natural-version buttons ·
  chevron trigger (summary gets the full width). Severity tabs are the Exam/Casual control: a
  sea-glass channel (50px) with one sheet knob that slides to the measured active tab, count on
  top, label + indicator light below. Tabs size to content (40–104px), so "All" is narrowest; a
  container query tightens labels under 250px. The category filter is a 40px control key beside
  the channel. Styles reaching shadcn elements must be `:global(...)`.
- **Attempt card.** Transcript font adapts to length: `utils/fitText.ts` (area model, no DOM
  measuring) picks 15–24px so text fills ~190px before the card grows; Source Serif, line-height
  1.6. Natural alternatives / Word breakdown are chips on the translation label row (compare
  view) or floated into the first line (single view) — never their own row. Tighter padding.
- **Practice feedback sidebar.** The column wrapper inside `.coach-content` (a row flex box) now
  has `w-full`; before, it shrank to its content and left an empty strip.
- **shadcn registry vs bits-ui 2.19.** The current registry emits `data-vertical:` /
  `data-horizontal:` classes; bits-ui emits `data-orientation`. Newly added components (slider,
  toggle-group, field, item, input-group) were patched to `data-[orientation=…]`. Do **not** add a
  global `@custom-variant data-vertical` — it silently activates inert classes in the older
  tabs/separator components (e.g. forces the Feedback tabs to 32px).
- **`AlertDialog.Action` does not close the dialog in bits-ui 2.19.** Handlers must close the
  bound `open` state themselves (see `mem:decisions.md`); `Cancel` still closes on its own.
- STT/TTS/prompts/LLM prompts are all parameterized by the selected language. Nothing is bundled;
  every model is fetched from its public host by the user's device. `docs/architecture/languages.md` tracks the
  approval system and the add-a-language recipe.

## Product shape (from `docs/prompts/inception.md`)
- SvelteKit + `@sveltejs/adapter-static` (`fallback: 'index.html'`) → pure client-side SPA.
- Tauri v2 desktop wrapper (.exe first, cross-platform ready).
- Tailwind CSS v4 (layout) + @dvcol/neo-svelte 1.2.0 components (shadcn-svelte removed
  2026-09-24; see decisions.md "UI library").
- AGPL-3.0.
- Record 30–60s spontaneous French → transcribe (local Whisper / Groq) → LLM evaluates →
  read corrected phrasing back (local Piper / cloud TTS).
- Hybrid DB behind `IDatabaseAdapter`: Tauri SQL (`@tauri-apps/plugin-sql`) on desktop,
  `@sqlite.org/sqlite-wasm` (OPFS, in a Worker) on web.
- BYOK LLMs (Groq, DeepSeek) and BYOC sync (Google Drive PKCE, WebDAV, local `.sqlite`).

## Decided models carried into the product
- **STT: `onnx-community/whisper-small` q4, 299 MB, 5.5% aggregate WER** (WASM). WASM, not
  WebGPU. Whole reasoning in `memory/decisions.md` and `docs/benchmarks/stt.md`.
- **TTS: Piper Tom (M, medium)**, 64 MB, 44 kHz. `Piper UPMC` (jessica/pierre) and
  `Piper Siwis` are the alternates. Listening-test decision, 2026-09-13.
- Cloud fallbacks per inception: Groq `whisper-large-v3-turbo`, OpenAI-compatible LLMs.

## Build status
- [x] **Phase 1 — scaffold, headers, DB abstraction.** Done and browser-verified.
- [x] **Phase 2 — speech + AI pipeline.** Mic capture, STT Web Worker, cloud adapters, LLM
  evaluation, TTS read-back and the record→transcribe→evaluate→persist orchestration.
  STT and Piper worker plumbing are browser-verified; a full local transcription + evaluation
  still needs the 299 MB download and an LLM key.
- [x] Phase 3 — BYOC sync. Google Drive (app-private folder; desktop loopback PKCE, web Google
  Identity Services) and WebDAV, as whole-database snapshots with explicit conflict prompts.
  Local export/import already existed; sync reuses its restore safety path. Browser-verified
  against a local WebDAV server; a live Google account still needs a run.
- [x] Phase 4 — product UI. Practice, Settings, History (search + regex/case, replay, rename,
  delete), Insights, toasts, click-to-pronounce, session-locked mode, per-attempt translation
  variants, clickable transcript↔feedback correction marks, and the attempt stack are done.

### Current attempt-card UX
- `AttemptStream.svelte` is a stack of index cards (see the 2026-10-31 note at the top and
  `components/cardStack.ts`). The old scroll-driven 3D conveyor, its rAF fallback, the floor spacer
  and the `tall` class are gone. Reduced motion: cards swap places at the halfway point (no sliding
  or blur) and programmatic scrolls jump.
- **Tall cards scroll inside themselves.** A card is capped to the stage
  (`max-height: 100% - --card-gap - --card-floor`) and gets `overflow-y: auto` only while the stack
  rests on it (`restsOn`), so the wheel never scrolls a card that is still moving; at its end the
  wheel chains to the stage and the next card drops.
- New attempts drop onto the pile over 1050ms (eased, in stack positions). From an older card the
  stage first jumps back to the previous newest card, then drops the new one. The component stays
  mounted when the list is empty. Wheel, touch, or pointer input cancels programmatic motion.
- Every attempt with translation data has a labelled **Translate** menu. It explains and selects
  Idiomatic, Literal, Word-for-word, or all three views.
- **Compare all three stacks the three variants vertically**, full card width, each with its
  label. This is deliberate: takes run 60s–5min, and vertical scrolling is the abundant axis.
- Translation output is the translation text alone; variant explanations live only in the menu.
  All menu choices are enabled. Choosing a variant on an old/versionless record regenerates the
  full strict v2 translation set through the configured LLM and saves it on that attempt for reuse.
- Translation v2 keeps idiomatic, literal, and word-for-word structurally distinct. It can also
  save 0–2 idiomatic alternatives and an ordered word/morpheme breakdown. Alternatives and the
  breakdown stay collapsed beneath the primary translation until the learner requests them;
  regeneration is a secondary action inside the Translate menu.
- **The card on top is the selected take** (`activeAttemptId` follows the stack when it locks). This
  replaced "scrolling never selects": in a stack only one card is readable. Buried cards are `inert`
  inside; clicking one that peeks out (or a timeline entry) brings it to the top. A
  `ResizeObserver` on the stage keeps the same card on top across resizes.

### Current feedback and shell UX
- `FeedbackPanel.svelte` uses shadcn Tabs for **All / Errors / Warnings / Suggestions**, with the
  count over each label, and a shadcn Dropdown Menu for Grammar / Register / Fillers / Style.
- **The tabs' selected state depends on `data-state="active"`** (what bits-ui sets), never
  `data-active`; the old `data-active:` classes silently did nothing and made every tab look
  unselected. Selected colours: All = high-contrast neutral pill, Errors = red tint,
  Warnings = amber tint, Suggestions = brand tint. Equal grid columns with `!` utilities.
- Session stats live in a Collapsible footer, **closed by default**, 36px collapsed, expanding to
  four small stat cells.
- Correction rows are bordered cards; the expanded explanation sits inside the same border behind
  an internal separator, so it never reads as a second card.
- The feedback panel (visible title **Feedback**; previously "Coach notes") is a shadcn
  Collapsible. Desktop closes it into a 64px review rail; viewports below 1024px start with a 58px
  summary bar and expand it to 42% of the available app height. Choosing an inline transcript
  correction reopens the panel automatically.
- Empty replacements are deletions: the original is struck through and labelled **Remove**. No
  misleading arrow is rendered. The LLM prompt explicitly requires `replacement: ""` for this
  case, and `correctionTitle()` removes redundant category/severity labels.
- Corrections are shadcn Collapsibles with animated explanations; AttemptCard uses shadcn Card,
  Badge, Button, Dropdown Menu, Collapsible, Separator and Tooltip primitives. The attempt header
  is a single row: `Take n · duration · words` left, actions right.
- Settings uses shadcn Select for all choices; the native `<select>` controls are gone and each
  trigger has a programmatic accessible name.
- (Historical) the app rail was 56px on desktop; removed 2026-10-31 for the top bar.

### Visual cleanup (2026-09-15)
- The purple accent is gone: `--brand-2`/`--brand-3` are cyan/sky in both themes, so gradients run
  teal → cyan instead of teal → violet. Mode switches tint their selected trigger (Exam red,
  Casual brand).
- **Cards have real depth against the page.** Light `--background` is `#f1efe9` against white
  cards; dark is `#0b0b0d` against `#19191d`. Attempt cards carry an explicit border plus the
  stronger `--shadow-card`; correction cards use `bg-card` + border + `shadow-sm`.
- The feedback panel's visible title is **Feedback** (was "Coach notes"; component and internal
  `coach-*` class names are unchanged).
- No Sparkles/`✨` icons anywhere; empty states use Mic/Check/MessageSquareText.
- Practice composer has zero outer bottom padding and sits flush against the window bottom.
- A single translation view renders its text without the redundant variant label; labels appear
  only in "Compare all three".
- Translation surfaces (variants, word breakdown, all three comparison panels) carry a brand tint
  (`color-mix(--brand 8%, --card)` plus a 20% brand ring) instead of `--surface-2`, which was
  almost identical to the page background and read as an accidental colour mismatch.

### Phase 1 implemented

SvelteKit migration (was a root-level Vite + Svelte app):
- SvelteKit 3: config lives in `vite.config.ts` (`sveltekit({ preprocess, adapter })`, no `svelte.config.js`) + `@sveltejs/adapter-static` 4 (`fallback: 'index.html'`, pure SPA).
- `src/routes/+layout.ts` with `ssr=false`, `prerender=false` → single `index.html`.
  Do **not** set `prerender=true`: it emits a second index.html the fallback overwrites.
- `src/app.html`, `src/app.css` (Tailwind v4 + `@tailwindcss/vite`), self-hosted
  `@fontsource` fonts (no font CDN — privacy).
- Design tokens: shadcn contract (`--background`, `--primary`, ...) plus onspot's own
  (`--brand`, `--warn`, `--good`, `--glow-*`). shadcn's `--accent` is the subtle hover
  surface, **not** the brand; the brand is `--brand`.
- `components.json` for shadcn-svelte; `cn()` in `src/lib/utils/cn.ts`.
- COOP/COEP set by a custom middleware plugin in `vite.config.ts` because SvelteKit's Vite
  plugin discards `server.headers`/`preview.headers`. Verified: `crossOriginIsolated === true`.

Tauri v2:
- `src-tauri/` generated by `tauri init`, identifier `app.onspot.desktop`, crate `onspot`.
- SQL plugin registered; `capabilities/default.json` has `sql:default` + `sql:allow-execute`.
- `src-tauri/.cargo/config.toml` pins linker `gcc` (Arch triple mismatch). `cargo check` clean.

Database layer (`src/lib/adapters/db/`):
- `types.ts` — `IDatabaseAdapter` + models (Prompt, Session, Attempt, Correction, AudioAsset,
  Setting, SyncMetadata) and the low-level `SqlDriver`.
- `schema.ts` — versioned migrations (v1), shared by both runtimes.
- `SqlDatabaseAdapter.ts` — all CRUD written once over `SqlDriver`; aliases rows to camelCase;
  corrections stored as a JSON array; `export`/`import` are a portable SQL dump.
- `TauriSqlAdapter.ts` — `@tauri-apps/plugin-sql`; translates `?` → `$1` (plugin's documented
  SQLite syntax).
- `OpfsSqliteAdapter.ts` + `sqlite.worker.ts` — `@sqlite.org/sqlite-wasm`, OPFS SAH-pool VFS in
  a Worker. Verified loading in headless Chromium.
- `index.ts` — `getDatabaseAdapter()` factory on `window.__TAURI_INTERNALS__`.

Lab UI (`src/App.svelte`, `src/lib/components/*`) was archived to
`.agents/handoff/archive/lab-ui-2026-09-13/`; the adapters, `lib/tts`, `lib/utils` and
`lib/types.ts` were kept. The prototype supersedes that UI.

### Phase 2 implemented (partial)

Adapter layout now matches the inception:
- `src/lib/adapters/stt/` — `BaseAdapter`, `engine` (device probe, download progress,
  `whisperTranscribe` sequential windows, `windowedTranscribe`), `WhisperAdapter`,
  `MoonshineTinyFrAdapter`, `WebSpeechAdapter`, `CustomHFAdapter`, `registry` (`sttRegistry`),
  and the new **`GroqWhisperAdapter`** (BYOK cloud STT; encodes 16 kHz PCM to WAV and POSTs it).
- `src/lib/adapters/tts/` — `BaseTTSAdapter`, `PiperAdapter` (4 French voices), `registry`
  (`ttsRegistry`), `cachedFetch`, `phonemize`, `roundTrip`, and the new **`OpenAITtsAdapter`**
  (BYOK cloud TTS, decoded to PCM).
- `src/lib/adapters/llm/` — `client` (OpenAI-compatible chat completions), `providers`, `prompt`
  (evaluation schema/rules), `translationPrompt` (shared strict translation semantics), `evaluate`
  (tolerant JSON extraction/normalization), and `translate` (focused retroactive regeneration).
- `src/lib/utils/wav.ts` — mono Float32 → 16-bit WAV.
- `src/lib/stores/settings.ts` — DB-backed preferences (level, exam, mode, stt/tts mode, LLM
  provider/model, voice). `src/lib/stores/secrets.ts` — **localStorage** API keys, deliberately
  never in the synced DB.

LLM JSON includes `{ correctedText, naturalSpeech, translations, summary, corrections[],
vocabulary[], connectors[] }`. `translations` v2 contains idiomatic, optional idiomatic variants,
literal, word-for-word, and (for focused regeneration) an ordered word breakdown.
Corrections use the 4 DB categories (`grammar`/`register`/`filler`/`style`); vocabulary upgrades
are intended to be persisted as `style` suggestions and connectors as `register`/`filler`, so the
prototype's insight columns keep working without new categories.

### Phase 2 continued: capture, worker, orchestration

- `src/lib/workers/stt.worker.ts` — **the local model now runs off the UI thread.** Handles
  `ping` / `load` / `transcribe`, relays `createDownloadProgress` and `onDeviceResolved`, and
  moves PCM in by transfer. This closes the lab's #1 open item.
- `src/lib/adapters/stt/WorkerWhisperAdapter.ts` — main-thread proxy implementing the
  `BaseSTTAdapter` contract. `dispose()` terminates the worker.
- `src/lib/adapters/stt/service.ts` — `transcribeFrench()` chooses local worker or Groq;
  `preloadLocalSTT()`; `sttDiagnostics()` (the worker `ping`).
- `src/lib/adapters/tts/service.ts` — `synthesizeFrench()` (worker-hosted Piper or OpenAI) → WAV
  URL; `listLocalVoices()`. Piper loads lazily in `tts.worker.ts`, serializes inference, transfers
  PCM without copying, keeps one voice resident, and disposes sessions after 90 seconds idle.
- `src/lib/utils/recorder.ts` — `VoiceRecorder`: MediaRecorder + live RMS level for the
  waveform, decode to 16 kHz mono on stop.
- `src/lib/utils/wav.ts`, `src/lib/utils/base64.ts` — WAV encoding and audio (de)serialisation.
- `src/lib/practice/prompts.ts` — 8 seed prompts, seeded into the DB on first run.
- `src/lib/stores/practice.ts` — the orchestration: prompt → record → transcribe → evaluate →
  persist Session/Attempt/Corrections/AudioAsset → speak `naturalSpeech`. Maps vocabulary and
  connectors into correction rows. `openSession()` reloads a past session.
- DB **migration v2**: `attempts.natural_speech`, `attempts.summary`.

### Phase 4 started: product UI

- `src/routes/+layout.svelte` — paper textures, theme provider, `initSettings()`; navigation is
  in `AppHeader.svelte` (rail removed 2026-10-31).
- `src/routes/+page.svelte` — Practice: prompt composer, live waveform + 1:00 timer, STT
  progress, transcript with correction highlights, feedback panel and session stats.
- `src/routes/settings/+page.svelte` — level/mode, BYOK provider + keys, an **enum-backed model
  dropdown** with "Refresh model list" and **"Test connection"** buttons plus provider guidance
  links, local/cloud STT and TTS, Piper voice. No target-exam field.
- `src/routes/history/+page.svelte` — session list; opens a session into Practice.
- `src/routes/insights/+page.svelte` — stat cards, recurring-pattern columns, and a
  per-pattern occurrence detail with a jump back into the session.
- `src/lib/insights.ts` — cross-session aggregation (style suggestions excluded from patterns).
- `src/lib/components/Toasts.svelte` + `src/lib/stores/toast.ts` — transient feedback.
- shadcn-svelte components installed under `src/lib/components/ui/` (button, card, input,
  label, textarea, badge). The registry imports `$lib/utils`; `src/lib/utils/index.ts` re-exports
  `cn` plus the registry's `WithElementRef`/`WithoutChildren` helper types.
- `src/lib/components/Transcript.svelte` — tokenizes the transcript and tags each word with its
  correction, so marks link to the feedback panel and every word is individually pronounceable.
  (Replaces the earlier, deleted `utils/highlight.ts` string-wrapping approach.)

### Dev tooling
- `src/app.css` excludes `docs/`, `.agents/`, `eval/` and `repomix/` from Tailwind's project-wide
  class scan via `@source not`. Tailwind registers every scanned file as a build dependency of
  `app.css`, and Vite full-reloads on any change it cannot HMR — so without the exclusions,
  writing in `docs/` (pure developer notes) reloaded the whole app.
- `src/routes/ui-sandbox/` is a standalone, **1:1 interactive** clone of the chat-history UI for
  an external UX/UI review. `components/MockTranscript.svelte`, `MockAttemptCard.svelte`,
  `MockAttemptStream.svelte` and `MockFeedbackPanel.svelte` copy production markup and **keep**
  all Svelte state, `{#if}` progressive disclosure and click/hover handlers, but drop stores,
  adapters and DB/LLM/TTS calls; those are replaced with local simulated state. Clicking cards,
  toggling translation variants, opening the segments panel and linking corrections all work.
- `+page.svelte` holds a hardcoded four-attempt live session including a French proverb, with
  bindable active-attempt/correction state.
- `AttemptStream.svelte`, `AttemptCard.svelte` and `stores/practice.ts` are **unmodified**; the
  sandbox imports nothing from them. `bun run bundle:ui` (repomix) packs only
  `src/routes/ui-sandbox/**/*.svelte` to `repomix/ui-sandbox-bundle.xml`. The `repomix/` folder is
  tracked (kept by `repomix/.gitkeep`); only the generated `repomix/*-bundle.*` output is
  gitignored, so nothing lands in the repo root and the folder persists after a clone.
- `bun run bundle -- <page|path|glob...>` (`repomix/bundle.mjs`) exports any page or section of
  the real app with repomix. Pages are discovered from `src/routes` (`home`, `history`,
  `insights`, `settings`, `ui-sandbox`; `--list`), so new routes need no setup. From the page's
  own route files it follows local imports (`#lib`, relative, `?worker`, `new URL(...,
  import.meta.url)`, CSS `@import`) and passes the file list to `repomix --stdin`. The root
  `+layout` (app shell) is opt-in via `--layout` because it pulls the practice store and every
  adapter into each page. Re-export-only barrels (shadcn `ui/x/index.ts`, `adapters/*/index.ts`)
  don't count toward `--depth`. Output: `repomix/<targets>-bundle.<ext>`, gitignored.

## Invariants (carried over, still true)
- All local inference is client-side. Device resolved at load time, never hardcoded. WASM default.
- Device stays WASM. WebGPU returns nonsense for quantized weights on the test machine.
- Quantization is a bandwidth lever, not a speed lever. q4 is the only quantized precision that
  loads; int8/uint8/q8 Whisper cannot build a session.
- Long audio uses sequential 30s windows seeking to the last emitted timestamp. No
  `chunk_length_s`/`stride_length_s`.
- Piper and Transformers.js keep separate ONNX Runtime instances.
- HF token lives only in `localStorage`; never in a `VITE_` var.
- The browser Cache API is per-origin.

## Language tracking L5 dashboard + cadence (2026-12-01, branch `l5/dashboard-cadence`, PR #8 merged as `2ebb662`)

- `scripts/language-report.mjs` (`language-report` / `--check`): regenerates
  `docs/generated/language-support.md` — the matrix of all 35 languages (tier, local STT,
  read-back, LLM decision, voice count) — from `catalog.json` plus the expanded `languages.json`
  for accurate default-voice and voice counts. Includes a maintainer-ritual note. `--check` gates
  staleness in CI.
- `.github/workflows/language-report.yml` (`report` check): on PRs touching the catalog it runs
  the dashboard as a gate and posts a comment; on push to main it regenerates the dashboard and
  commits any drift back.
- `plan.rs`: the `u32` byte clamp is now documented (4.29 GiB per-part cap; widen to `u64` with the
  driver's `number` fields if a part approaches it).
- Coverage invariants already replaced the snapshot tripwire (L1); `requestedLanguage`'s forced
  `local: true` was removed in L2.
- Gate met: `docs/generated/language-support.md` is the maintained dashboard; hand-written lists
  are gone. Committed; PR #8's four checks passed on `0f59b0b` and it merged as `2ebb662`. This
  completes the Plan B language-support tracking leg (L0-L5).

## Language tracking L4 per-language LLM decisions (2026-12-01, branch `l4/llm-decisions`, PR #7 merged as `a64d183`)

- New `scripts/eval-language-llm.mjs` (`bun run llm:eval`): a Groq-only harness (never reads
  another key under `~/.keys/`) that runs a fixed ~10-prompt set per language through Groq
  `openai/gpt-oss-120b`, scores deterministically (language adherence, non-empty, in-script for
  non-Latin), retries 429/5xx with backoff, and writes `docs/benchmarks/llm/<lang>.md`
  (date, model, score, transcript). Ran for the top-10 by web_text_percent (en, ru, de, ja, fr,
  es, zh, it, pt, pl); all scored 100/100.
- New `scripts/record-language-llm-decisions.mjs` (`bun run llm:record`): sets
  `llm.cloudDecision = { provider: groq, modelId: openai/gpt-oss-120b, evalEvidence:
  docs/benchmarks/llm/<id>.md }` for the top-10, and `llm.localServer` = `allowed` where local
  correction is offered, `not_recommended` for Persian (cloud-only correction).
- Catalog updated; `catalog.generated.ts` + `languages.json` regenerated. `localServer` is now
  34 `allowed` / 1 `not_recommended`; `cloudDecision` 10 decided / 25 undecided.
- Readiness test updated: French is now fully offline-ready (`complete: true`) since its LLM is
  decided; the Persian blocked-on-STT test is unchanged. L3's browser check still passes.
- Only the Groq key (`~/.keys/groq_api.txt`) was used; the DeepSeek key has no balance and no
  other key under `~/.keys/` was read (per the user's shared-account instruction).
- Gates green: `cargo test --workspace`, `catalog:verify` (35/330), `catalog:check`, svelte-check
  0/0, build, SPDX (487), boundaries, coupling `--check`, fmt, `test:readiness`. Committed; the readiness test needed a rustfmt pass (`3264db0`); all three checks green on
  `3264db0` and PR #7 merged as `a64d183`.

## Language tracking L3 offline-readiness verdict (2026-12-01, branch `l3/offline-readiness-badge`, PR #6 merged as `ca9e566`)

- New bridge command `language.readiness` (`bindings/onspot-bridge/src/language.rs`): takes
  `{ languageId }` and returns the core's `OfflineReadiness`. Adds `LanguageReadinessResponse`
  binding and two dispatch tests (French ready; Persian blocked on STT). The request struct needs
  `#[serde(rename_all = "camelCase")]` so it accepts the driver's `languageId`.
- Driver `languageReadinessCore` in `core-client/language.ts` calls the command and unwraps the
  `.readiness` field of the response.
- Badge in `ProcessingSection.svelte`: shows `Offline complete` when STT and read-back are ready,
  `Missing: local STT model` when STT is blocked (Persian), or `Missing: local read-back`. Uses the
  `Readiness` tagged enum (`status: 'ready' | 'blocked'`) from the core.
- Browser check `scripts/readiness-browser-check.mjs` (`bun run test:readiness`) boots the wasm
  bridge (rebuilt via `bun run bridge:wasm`), opens `/dev/readiness-check/`, and asserts the badges:
  French → "Offline complete", Persian → "Missing: local STT model". New dev route
  `routes/dev/readiness-check/`. Note the badge reflects STT+read-back (not `complete`, which needs
  the L4 LLM decisions).
- Gates green locally: `cargo test --workspace` (incl. new dispatch tests), `bun run test:readiness`,
  svelte-check 0/0, `catalog:check`, SPDX (485), boundaries, coupling `--check`, `cargo fmt`.
  Committed; PR #6's coupling matrix was refreshed (`c942e66`) after CI flagged it stale; all three
  checks passed on `c942e66` and PR #6 merged as `ca9e566`.

## Language tracking L2 catalog-driven registry (2026-12-01, branch `l2/catalog-driven-registry`, PR #5 merged as `a5f3c8e`)

- The TypeScript language registry is now generated from the Rust core
  (`crates/onspot-language/assets/catalog.json`) — the driver no longer hand-writes capability
  facts. New Rust bin `export-language-catalog` prints the expanded catalog (and `--legacy`
  view); `legacy_catalog_json()` is exposed. New `scripts/generate-language-catalog.mjs`
  (`catalog:export` / `catalog:check`) rewrites both `catalog.generated.ts` (35 languages, 330
  voices, shared model facts, cloud-language sets) and the legacy `languages.json`.
- `index.ts` and `voices.ts` re-export the generated data; `support.ts` uses the generated
  `STT_LANGUAGES` / `ELEVENLABS_LANGUAGES` / `OPENAI_SPEECH_LANGUAGES` sets instead of hand-maintained
  provider lists. `OFFERED_LANGUAGES` is approval-gated with an explicit dev opt-in list
  (`DEV_CANDIDATE_LANGUAGE_IDS`, empty) — all 35 stay offered per the standing override; none
  demoted or hidden. Old `scripts/export-language-catalog.mjs` removed; ADR-014 + provider script
  comments updated.
- L2 gates green locally: `catalog:check` (generated-TS + legacy diff), `catalog:verify` (35/330,
  1 full/33 hybrid/1 online), `bun run check` (svelte-check 0/0), `cargo test -p onspot-language`
  (21, incl. legacy parity), `bun run build`, `providers:check`, `endpoint:check`, `spdx:check`
  (482), `lint:boundaries`, coupling refreshed. Committed `aec1dd2`; coupling matrix refresh
  `6a50875`; PR #5 open.
- **CI note:** the first PR #5 typescript run failed only because the coupling matrix was stale
  (CI runs `coupling-audit.mjs --check`); refreshed via `bun run audit:coupling`. The rust run
  failed only on `cargo fmt` (the new binary lacked a trailing newline); fixed by `cargo fmt --all`.
  All three checks then passed on `e6c6ba7` and PR #5 merged as `a5f3c8e`.
- The maintainer's uncommitted Plan A note (`onspot-rune-ui-master-plan.md`) and its `~` backup
  were kept out of the commits.

## Disk (2026-12-01)
- Moved `dev-cache` (25G) from `/mnt/data/not_synced/dev-cache` to `/opt/onspot-dev-cache` on the
  root partition, left a symlink at the old path, and updated `scripts/android.local.env` and
  `tools/whisper-webgpu/build.sh` to the new path. Deleted the workspace `target/` (32G) — cargo
  rebuilds cold now. `/mnt/data` went from 96% (5.2G free) to 43% (61G free).

## Language tracking L1 truth gates (2026-12-01, branch `l1/truth-gates`)

- The maintainer's no-demotion decision still wins over the plan's L1 gate: all 35 languages stay
  offered, approved and selectable. L1 therefore adds truth checks without changing the candidate
  set or any support/options.
- New `catalog:verify` (`scripts/verify-language-catalog.mjs`) checks: schema; unique language and
  voice ids; identity fields; every approval's `decidedBy`/`decidedAt`/evidence paths; HTTPS hosts
  (Hugging Face, unpkg); 64-character hashes; shared STT/Supertonic/Piper facts; `local.stt` agrees
  with `stt.localModel`; `local.correction` needs local STT; every default voice resolves after
  Supertonic expansion; LLM decisions are in the provider catalog; and coverage assertions replace
  the old "exactly 35" tripwire. It reports 35 languages / 330 voices / 1 full / 33 hybrid / 1
  online.
- Evidence strings are now pure repo paths (the parenthetical prose was removed); all four
  distinct paths exist. The checked-in legacy `languages.json` was regenerated from the TypeScript
  registry so L0's strict parity test still passes.
- New `catalog:measure` (`scripts/measure-language-catalog.mjs`) asks the live hosts for real
  byte sizes (Hugging Face redirect-following HEAD, unpkg `?meta` plus its SHA-256 integrity),
  supports `--write` and `--check`, and now agrees with all 29 downloadable assets. 17 Piper/
  piper-plus sizes changed from round estimates to measured bytes; hashes and the shared Whisper/
  Supertonic/g2p sizes matched.
- **BUG-003 fixed**: the Settings voice library now says "Approved" for an approved decision
  instead of claiming every approved voice was "Listening-tested". No approval status, voice,
  language or offering data changed; the bug is recorded in `references/bugs.md`.
- CI: the Architecture TypeScript job runs `catalog:verify`; a new weekly `Language links` workflow
  runs `scripts/check-language-links.mjs` (29 URLs, HEAD with unpkg/range fallback). Network checks
  stay out of per-push CI.
- The Rust catalog test no longer asserts `languages.len() == 35`; it asserts unique ids, one
  instruction row per language, a fully local default language with approved STT/default voice,
  every language has voices/default/STT code, and both local and cloud-only languages exist.
- Gates green: `catalog:verify`, `catalog:check`, `providers:check`, `endpoint:check`,
  `catalog:measure --check`, link check, `bun run check` 0/0, build, boundaries, SPDX (480),
  coupling `--check`, `cargo fmt`, clippy on `onspot-language`, and `cargo test --workspace`
  (after clearing 5.6 GB of incremental artifacts for disk space). Committed as `e619c10`;
  PR #4 passed all three checks and merged as `8f2b1c3`.

## Language support grouping (2026-12-01, branch `l1/language-support-groups`)

- The maintainer overrode L1's demotion gate: every language stays selectable (including all 32
  generated ones); only the Studying picker's classification changes. Support and options are
  unchanged. The earlier "keep French/Japanese/Persian, demote 32" approval is superseded.
- Added one derived classifier in `drivers/mobile/app/lib/languages/index.ts`:
  `languageSupportTier()` returns `full` (fully local and reviewed), `hybrid` (local STT available,
  reviews pending) or `online` (no local STT). It reads existing flags/approvals; it changes no
  language, voice or approval data. Current split: 1 full (`fr`), 33 hybrid (the generated 32 plus
  `ja`), 1 online (`fa`).
- `SelectOption` now accepts an optional `group`, and `ui/Select.svelte` renders labelled
  `Select.ItemGroup`s when any option carries one (`groupOrder` sets section order). Settings'
  Studying picker uses `LANGUAGE_SUPPORT_GROUP_ORDER`; the instruction picker is unchanged.
- Browser-verified against a dev server: the open picker shows `Full support` (1), `Offline +
  online support` (33), `Only online support` (Persian, 1), 35 total, 0 disabled. The flat Level
  picker still renders its 4 options without groups. `bun run check` 0/0 and `bun run build` pass.
  PR #3 passed all three checks on `f6507a0` and merged as `998fcfe`. Main workflows on
  `998fcfe` were still in progress at handoff (Architecture, Android APK, GitHub Pages,
  Cloudflare); the previous `cd2e3d2` Architecture run is green.

## Language tracking L0 (2026-12-01, PR #2 merged as `ba63d1c`)

- Added the pure `crates/onspot-language` crate and `assets/catalog.json`
  (`language-catalog.v1`). The hand-authored catalog is 76 KB against the legacy 752 KB
  `languages.json`: 35 languages, 51 voice specs, shared Whisper weights once, shared Supertonic
  files/styles once. One Supertonic spec per language expands to the ten F1–F5/M1–M5 voices;
  Persian (`fa`) keeps `localModel: null`.
- The crate owns the catalog types/loader, `plan_language_data()` and its planner types (moved
  behaviour-identically), `offline_readiness()`, and the legacy exporter. `onspot-app::language`
  is now a re-export; `onspot_app` also re-exports the readiness types.
- `catalog.json` stores shared `sttModels["whisper-small"]` plus a per-language `localModel`
  reference; the public `LanguageStt.models` is still filled for legacy parity and `local` is the
  resolved model (absent for cloud-only Persian).
- ADR-014 records the core-owned catalog. Deleted the stale
  `docs/architecture/models_lang_support_list.md`. `onspot-language` is in `CORE_CRATES` and the
  blueprint target tree.
- `bridge:types` now runs `-p onspot-language`; the generated `Readiness`, `LlmReadiness` and
  `OfflineReadiness` binding files are present, while `types.gen.ts` only has the documented
  comment change (they are not bridge commands yet).
- The L0 parity test rebuilds the old `languages.json` from the expanded catalog and compares it
  recursively. Strict comparison caught a missing/extra-key loophole in the first helper; the
  earlier `500.0` vs `500` mismatch is fixed by a private whole-number `f64` serializer.
- Gates green: `cargo fmt --check`, clippy `-D warnings`, `cargo test --workspace`,
  `bun run check` (0/0), `bun run build`, boundaries (five core crates), SPDX 477,
  catalog/providers/endpoint checks, coupling matrix (348 files), `golden:capture` unchanged,
  `bridge:wasm`, `test:storage` (v9→13) and `test:practice`.
- Committed as `48caac3`; PR #2 (https://github.com/khizardevelops/onspot/pull/2) passed all
  three checks and merged as `ba63d1c`. The maintainer's uncommitted Plan A note and its `~`
  backup remain untouched.

## R0 mobile restructure (2026-12-01, branch `r0/mobile-restructure`)

- Moved the mobile app under `drivers/mobile/`: `src` → `drivers/mobile/app`, `src-tauri` →
  `drivers/mobile/tauri` with `git mv` (history preserved). No Rune code yet; this is the
  prerequisite for `drivers/rune/`.
- SvelteKit: `vite.config.ts` uses `files: { src: 'drivers/mobile/app' }` (SvelteKit 3
  deprecated-but-supported source root) and ignores `**/drivers/mobile/tauri/**` in the watcher.
  `package.json` `#lib`/`#lib/*` imports point at `./drivers/mobile/app/lib/*`; `tsconfig`
  include/exclude, `.gitignore` and `.gitattributes` updated.
- Tauri: `tauri.conf.json` `$schema`/`frontendDist` use `../../../...`;
  `beforeDevCommand`/`beforeBuildCommand` are objects with `cwd: "../../.."` because Tauri
  resolves hook `cwd` after `set_current_dir(tauri_dir)`. `gen/android` regenerated; its
  `rootDirRel` stays `../../../`. The CLI auto-discovers `drivers/mobile/tauri` from the repo
  root (lookup depth 3; one tracked `tauri.conf.json`), so `bun run tauri ...` needs no path.
- Rust: workspace members updated; `[workspace.dependencies]` added for `onspot-bridge`,
  `onspot-adapter-repo-sql` and `onspot-ports`; ts-rs `export_to` in 22 files →
  `../../../drivers/mobile/app/lib/core-client/bindings/`; `cargo fmt` rewrapped the attributes.
- Scripts/CI: `check-boundaries.mjs` and `coupling-audit.mjs` `SOURCE_ROOT` → `drivers/mobile/app`;
  `repomix/bundle.mjs`, `scripts/**`, `.github/**`, `.cargo/**` path rewrites. Regenerated the
  coupling matrix, `languages.json`, `providers.json`, `prompts.json` (only `capturedFrom` paths
  changed) and `types.gen.ts`.
- Two stale gates fixed while verifying: `StorageCheck.svelte`'s fixture import needed two more
  `../`, and it now expects schema 13 (migrations reached 13; it still asserted 12);
  `PermissionsPrompt.svelte`'s `allowButton` starts `null` so `bind:ref` is legal with
  `Button`'s `$bindable(null)`.
- Verified locally: svelte-check 0/0; production build; boundaries; SPDX 473; catalog/providers/
  endpoint checks; coupling `--check`; `test:storage` (v9→13), `test:sync`, `test:portability`,
  `test:practice`; `cargo fmt --check`, clippy `-D warnings`, `cargo test --workspace`; release
  `tauri build --no-bundle`; `test:sync:desktop` and `test:portability:desktop` under Xvfb;
  Android release APK at
  `drivers/mobile/tauri/gen/android/app/build/outputs/apk/universal/release/app-universal-release.apk`.
- PR #1 (https://github.com/khizardevelops/onspot/pull/1) merged as `5737cca`. Its 3 PR checks
  were green at `75e4a86`, and main's push workflows are green on `5737cca`: Architecture,
  Android APK, GitHub Pages, Cloudflare. `Release` is tag-only and was not triggered.
- The typescript check first failed on stale golden `source` paths; regenerating the five
  fixtures fixed it. The previous main `Architecture` failure (schema 13 + stale coupling) is
  also fixed by this merge.
- Not verified here: real-phone install, Workers staging deploy, WebKit/Safari/Android WebView.
  The maintainer's added R2 note in
  `docs/prompts/.../onspot-rune-ui-master-plan.md` (and its `~` backup) is intentionally left
  out of the R0 commit.

## Ark UI migration and hardware redesign (2026-11-23, branch `unslop`, uncommitted)

- **neo-svelte is gone.** Every interactive part is on Ark UI (`@ark-ui/svelte` 5.25):
  `src/lib/components/ui/` holds Button, ToggleButton, TextField, Switch, RadioGroup, Checkbox,
  Slider, FileButton, Select, Menu, Tooltip, Dialog, Tabs, SegmentedControl, Collapsible, Progress
  and `positioning.ts` (Zag placement corrected for the CSS-zoom interface scale). Deleted:
  `src/lib/neo.ts`, `src/neo-depth.css`, `NeoThemeSync.svelte`, `PopMenu.svelte`,
  `PaperSegmentedControl.svelte`, `settings/SettingToggle.svelte`, the `app.css` neo bridge, and
  the packages `@dvcol/neo-svelte`, `sass-embedded`, `@skeletonlabs/floating-ui-svelte`.
- **New tokens**: `src/relief.css` (`--relief-*`, the card-stock scale), `--motion-*` pop/tooltip/
  dialog/collapse timings (0ms under reduced motion), `--dialog-backdrop`, and the material
  textures `--tex-grain/-mottle/-brushed/-spun` (`src/lib/textures/hw-*`, `scripts/textures.sh`).
- **Look**: the `ui/` parts carry placeholder styling (the maintainer hates the old look). The
  hardware redesign is open: designs A–D at `/dev/hardware/` (dev only), waiting for their pick.
  The attempt cards are pixel-identical to before.
- **About** is the maintainer's own pre-unslop page again, with the GitHub card's flicker, hard
  shine line and sticky phone hover fixed.
- **Verified**: svelte-check 0/0 (6643 files), boundaries, SPDX, coupling matrix regenerated,
  production build; selects at zoom 0.8–1.5 desktop and phone; menus, dialogs, tooltips, toasts,
  tabs, collapses, sliders, switches by keyboard and touch (agents' reports in the session
  scratchpad `ark/`). Not checked: a real phone, WebKit/Safari, the Tauri builds.


## Unslop pass (2026-11-22, branch `unslop`, uncommitted)

- **Branch `unslop`** was cut from `refactor/hex-arch-p0` with the phone-audit work still
  uncommitted in the tree. `refs/unslop/baseline` is a snapshot of the tree before the pass:
  `git diff refs/unslop/baseline -- src docs` shows only the unslop changes.
- **System (app-wide)**: `src/neo-depth.css` is a hand-written card-stock relief scale (no
  neumorphic pillows); `src/app.css` has radius tokens (`--radius-tag/-control/-dialog`, `--radius`
  8px), no neo blur anywhere, opaque cards, paper-toned light controls, an ink focus ring, a darker
  Exam error red, a readable `NeoSwitch`, one menu/select/tooltip/toast look, and the shared classes
  `.sheet`, `.section-label`, `.meta`, `.ink-link`, `.menu-check`, `.masking-tape`, `.primary-action`.
- **New pieces**: `ConfirmDialog.svelte` (every confirm/rename), `AppLogo.svelte` (one-ink mark),
  `NotebookSheet.svelte` (History/Insights ruled sheet), `settings/SettingTextField.svelte`,
  `settings/settings.css` (shared Settings styles), `navigation/appBar.svelte.ts` (bar height for the
  overlay dock), `practice/modes.ts` (Exam / Casual / Free Flow names), `utils/plural.ts`
  (`countLabel`), `utils/days.ts`, `utils/dateTime.ts`, `utils/slipInContext.ts`.
- **Deleted**: `LanguagePicker.svelte` (unreachable: the core always returns a target language),
  `settings/WhatOnspotDoes.svelte` (its list now lives on About), `src/routes/dummy/`,
  `isCloudOnly`, `.logo-tile`/`.logo-ink`, the dead `--neu-*`/`--glow-*`/`--shadow-card*` tokens.
  Older notes below that mention these describe the past.
- **Pages**: History is a taped exercise-book index; Insights is one taped sheet of the teacher's
  notes with each pattern's last red-pen correction; About has one hero card with a real correction;
  Welcome is one taped sheet of numbered steps with radio rows; Settings is a quiet form with
  underline tabs; Practice's chrome is quiet (mode switch only in a new session, one setup call to
  action, solid record button). The attempt card and stack are unchanged (pixel-compared).
- **Verified**: svelte-check 0/0, `lint:boundaries`, `spdx:check`, `providers:check`,
  `catalog:check`, coupling matrix regenerated; every page and its menus/dialogs/expanders at 1440
  and 390 touch, light and dark, Casual and Exam, against a :5199 dev server. Not checked on the
  phone or in the desktop/Android builds.

## Phone audit fixed (2026-11-22, uncommitted)

- The Android audit's list is fixed in the working tree (bugs.md Fixed → Android phone audit),
  with schema 13 (hyphen folding), `CorrectionView` in the practice snapshot, a `wordSpans` field
  on `glosses.ensure`, `LlmProvider::gloss(GlossSection { text, words }, …)`, `MainActivity.SystemBars` and
  `platform/systemBars.ts`, `practice/layout.ts`, `utils/clock.ts`, `SettingToggle.svelte`.
- Verified: svelte-check 0/0, clippy `-D warnings`, Rust tests (dsp, llm-openai, onspot-app,
  bridge, repo-sql), boundaries, SPDX, catalogs, providers, endpoint parity, coupling; wasm core
  and a debug APK rebuilt. Not yet re-checked on the phone.

## Driver closeout and word-gloss sections (2026-11-20)

- **Last migration checkbox done.** `onspot-dsp::gloss` restores the ~90-word sections from the
  archived TS glossary: whole sentences share a section up to 90 words, a sentence over 180 words
  is cut into 90-word windows, and `section_text` runs from the first word start to the last word
  end. `GlossesRequest.word_index` is now carried over the bridge (it used to be silently ignored),
  and `onspot-app::enrichment` fetches and merges only the hovered section. Legacy whole-text gloss
  sets still cover every word and are upgraded in place.
- **POS bug fixed in passing.** `EnrichTake::glosses` returned saved meanings before checking
  `with_pos`, so turning on word POS never fetched labels for a text that already had glosses.
  Readiness now treats a POS request with no saved labels as not-ready and refetches the section.
- **Driver leftovers verified closed.** `adapters/db/index.ts` exports only the view types plus the
  browser SQLite engine; every former view shim is a core command in
  `src/lib/core-client/records.ts` (`sessions.latest_setup`/`open_setup`/`save_setup`,
  `reminders.last_practised`, `audio.get`/`put`, `sync.metadata`). The usage ledger's persistence
  was already the `DeviceStore` port (`device.read`/`device.write` → `localStorage`, key
  `onspot.usage.v1`, `onspot.` prefix guarded); a new restart test pins it.
- **Verified 2026-11-20:** `cargo fmt`/`clippy --workspace --all-targets --offline -D warnings`/
  `test --workspace` green; `bun run check` 0 errors; build; `test:practice` (now two 50-word
  sections, 3 gloss calls: shared cache holds), `test:storage`; boundaries/SPDX/couplings/catalogs/
  providers/endpoints; `bridge:types` regenerated; wasm bridge rebuilt. No P8 commit (not asked).

## On main, previewed as v0.2.4-rust.3 (2026-11-16)

- `refactor/hex-arch-p0` fast-forwarded into `main` (it now equals `main`). CI on `main` is green:
  Architecture (Rust fmt/clippy/tests, bindings, boundaries, coupling, goldens, browser storage),
  GitHub Pages, Cloudflare (the live web app runs the Rust core) and Android.
- **Pre-release `v0.2.4-rust.3`** (version unchanged, 0.2.4): all 15 installers. Suffixed tags
  publish as GitHub pre-releases (`prerelease: contains(ref_name, '-')`), so the README's
  `releases/latest` link still points at 0.2.4. `v0.2.4-rust.1`/`.2` are earlier, broken previews
  (missing desktop files / fresh-install crash) and should be deleted once the maintainer agrees.
- Nothing depends on `deprecated/`; `.gitattributes` keeps it (and generated files) out of
  GitHub's language bar, where Rust is now the largest language.

## Migration completed (2026-11-16, commits `a8ad303`, `71dd15c`, `8b895e3` + the closeout commit)

- **Review → fixes.** An independent review of P0–P8 found the core real and tested but the cutover
  incomplete and several silent regressions. All fixed and verified this session:
  - **LLM usage, pacing, options (ADR-011).** `onspot-app` owns the usage ledger (`UsageLedger`,
    `DeviceStore` port, same `onspot.usage.v1` record) and the rate-limit pacing (`RequestPacer`, a
    port of `pacing.ts`), one per `Core`. The LLM client honours per-caller temperature/JSON/budget/
    patience/timeout, splits long takes (260 words) and translations (60 words) with the
    golden-pinned `onspot-dsp::segments::sentence_chunks`, uses the frozen connection-test prompt
    and model labels in error copy. Driver-side cloud STT/TTS report via `usage.record_call`/
    `usage.record_refusal`. `pacing_wait_changed` restores the Practice "per-minute limit" notice.
  - **Key slots.** `LlmEndpoint.provider` is the key slot (`local`, `groq`, `deepseek`, `custom`) and
    `keyId` the key hash; one rule (`llmKeySlotFor` / `resolve_endpoint`), pinned by
    `request-endpoints.json`. A local server no longer receives the custom provider's key. The setup
    guide tests an unsaved key through a transient `candidate` slot.
  - **One database connection (ADR-012).** `tauri-plugin-sql`/`@tauri-apps/plugin-sql`, the TS
    adapters and the TS migration chain are gone. Every query is the core's; new thin commands
    (`sessions.latest_setup/open_setup/save_setup`, `reminders.last_practised`, `audio.get/put`,
    `sync.metadata`; `insights.build` returns `takeNumbers`). The web keeps only the sqlite-wasm
    worker (`adapters/db/browserDatabase.ts`); the core migrates at boot and after a host import.
  - **Sync data-loss path fixed.** The content revision moved into the core
    (`onspot-app::content_revision`, repositories wrapped); takes written by the core now count, so
    sync no longer treats a changed device as unchanged.
  - **Bridge thinned.** Translations/glosses/phrases are `onspot-app::enrichment::EnrichTake`;
    prompt seeding is `practice.next_prompt` in the core; duplicate `HostDatabaseFile` and hash code
    removed. Earlier phrase selections survive a later word-gloss fetch (TS behaviour).
  - **Removed:** unused `native-stt` stub (ADR-013; desktop STT is whisper.cpp in Rust behind the
    host); TS explanation composer, client, pacer, ledger, rate-limit tables, prompt seeding,
    session-setup inference wrappers (archived under `deprecated/`).
  - **Hygiene:** `golden:capture` works again (archived imports fixed); every test browser runs with
    `--mute-audio`; dev harnesses moved from the product layout to `/dev/bridge/` and
    `/dev/storage-check/`; boundary allowlists name exact files.
- **Verified 2026-11-16:** `cargo fmt --check`, clippy `-D warnings`, `cargo test --workspace`
  **308 passed**; `bun run check` 0 errors; production build; `test:storage`, `test:practice`
  (asserts every LLM/STT call is in the ledger), `test:portability`, `test:sync`; desktop release
  build (no plugin-sql), `test:portability:desktop`, `test:sync:desktop`; boundaries, SPDX, coupling,
  endpoint parity, golden capture reproduces every fixture.
- **Still driver-side by design:** speech engines and audio (host ports), OAuth, API keys, the
  browser's SQLite engine, reminders' scheduler, the language/provider catalog sources (TS, exported
  to JSON and CI-checked), `stores/llm.ts` endpoint composition (pinned by the parity fixture).
- **Known deviation:** word glosses are fetched for a whole text in one request (the TS store fetched
  ~90-word sections); takes are capped at 60 s, so this is at most two sections.

## Hexagonal migration: P8 acceptance gates closed (2026-11-16, uncommitted)

- **CLI driver done:** `drivers/cli` implements `settings get/set`, `sessions list/show`, `evaluate`,
  `insights`, `export session --format md` and `export database --out` over `onspot-app`; manual
  parser (no network for `clap`), SIGINT → `CancelToken`, env/keyfile secrets, blocking rustls HTTP,
  and 7 integration tests including stub-HTTP evaluate and Ctrl-C.
- **Toggle removed:** `VITE_CORE_BACKEND`, `backend.ts`, `useCore(...)`, `coreBackend` and the
  test-script env are gone. `backend.ts` and the old stores are archived under `deprecated/`.
- **Practice store collapsed:** `src/lib/stores/practice.ts` (2,304 → ~1,380 lines) now always boots
  the core; the legacy recorder/transcriber/evaluator/prompt/persistence bodies and their imports
  are gone. Driver-side code left is the core host wiring, P5 view updates for translations/glosses/
  phrases, audio playback/queueing, and session setup restore/save.
- **Settings store collapsed:** `stores/settings.ts` no longer has `coreStorageBroken` or the
  legacy row-reader/writer, defaults/merge/normalisation, Automatic migration or retired-voice
  rewrite. `initSettings` is now one `settings.load`; writes are one `settings.patch`.
- **Boundaries:** `scripts/check-boundaries.mjs` errors on (1) live imports of `deprecated/`,
  (2) `svelte/store` outside view-state stores/host shims, and (3) `@tauri-apps/*`/`plugin:speech`
  outside documented host shims. All rules are green.
- **Archived after the collapse:** `adapters/llm/translate.ts`, `glossary.ts` (LLM gloss calls) and
  `translationPrompt.ts` moved to `deprecated/`; the pure hover-intent checks moved to
  `components/transcriptGlosses.ts`. `lib/insights.ts` (`computeInsights`) moved to `deprecated/`;
  `/insights/` imports generated core types and keeps only `SEVERITY_RANK` (bigint counts handled).
- **Host-shim cleanup:** `utils/sessionTranscript.ts` saves through the new
  `platform/saveDocument.ts`; dead `exportDatabaseFile`/`importSqliteBackup`/`importSqliteBytes`
  were removed from `utils/export.ts` and the pre-edit file is archived at
  `deprecated/src/lib/utils/export.ts`. `service.ts`/`core-client/sync.ts` no longer carry
  `decideSync`; `adapters/sync/webdav.ts` and `google/drive.ts` are account/connect/disconnect
  providers only (whole-database transfer is Rust `sync.now`). `sync/http.ts` remains for
  `google/oauth.ts`.
- **Prompt-topic moved:** `promptTopic.ts` is archived; `llm-openai::prompt_topic` renders the
  same system/user messages, parses/validates title/text/word caps, checks scripts from the
  exported language catalog, and rejects recent topics. The bridge uses an LLM-backed
  `PromptSource`; host `prompt.write` and the unused host `evaluation.evaluate` case are gone.
  `PracticeConfig.llmConfigured` lets the core skip a doomed request and pick a catalogue prompt.
- **Legacy JSON import moved:** `onspot-app::legacy_import` merges format-1 backups through the
  Rust repositories (sessions, prompts, attempts, corrections, recordings, `onspot.setting.*`)
  without clearing unrelated rows; bridge `restore.legacy_json`; the TS function now reads the
  file and asks the core, then reloads settings only when a setting was imported.
- **Dead LLM TS archived:** `adapters/llm/evaluate.ts`, `prompt.ts`, `languageGuidance.ts` and
  `promptTopic.ts` moved under mirrored `deprecated/`; `capture-golden.mjs` imports the archived
  copies so fixture regeneration survives. Live `client.ts` still uses `jsonRepair`/`pacing`
  for model listing/connection tests, so those stay.
- **Still live by design:** the browser SQLite engine in `adapters/db` (the core calls it through
  host commands), and `usage/ledger` + `usage/coreMonitor` host-side meter/account probes. The
  former CRUD view shims are now core commands (2026-11-20).
- **Verified 2026-11-15:** `bun run check` 0 errors/9 warnings; production build;
  `test:storage`, `test:practice`, `test:sync`, `test:portability`; boundaries 0 violations; SPDX
  416; catalogs/providers checks; coupling regenerated and `--check` current (306 files, 81 Svelte,
  17 Tauri, 217 browser globals, 0 cross-layer); `cargo fmt --check`,
  `cargo clippy --workspace --all-targets --offline -D warnings`, `cargo test --workspace --offline`
  green; bridge types regenerated (52 types).
- **Environment (2026-11-15):** cargo network access works again (`cargo search` succeeds; crates.io
  downloads return 200). `--offline` remains in local gate commands only as a deterministic choice.

### P8 acceptance gates (2026-11-16)

- **Cross-driver golden test:** `drivers/cli/tests/cross_driver_endpoint.rs` proves the GUI practice
  endpoint and `onspot_cli::evaluation::build_request` agree for groq Automatic, custom local and
  ja/fa (less-resourced language decides), and pins the wire keys. The CLI now delegates to
  `providers::resolve_endpoint`; `EndpointSettings` takes language ids, not a precomputed level.
- **Fresh-clone bug fixed:** the v0.2.4 SQLite fixture was gitignored but hard-required by
  `repo-sql` tests, so `git clone && cargo test` failed. `tests/fixtures/ensure.rs` rebuilds it from
  the tracked `v9.sql` (lock file + atomic rename, parallel-safe); `scripts/make-fixture.sh` is the
  manual path. Rebuilt `.dump` matches `sqlite3 < v9.sql`; a clean clone with no `.sqlite`
  passes all repo-sql binaries.
- **Android:** rustup + aarch64/x86_64 targets installed locally; JDK 21, NDK 28.2. x86_64 **debug
  APK built and installed on the `dev_api36` emulator**; activity resumed, WebView devtools showed
  `http://tauri.localhost/welcome/` ("Set up onspot") with 16 stylesheets / 9 buttons — the real
  Svelte UI. arm64 release APK left to CI (no local arm64 device).
- **Desktop:** release build produced `.deb` and `.rpm` (32 MB each) plus a 42 MB binary; binary
  launches under Xvfb and keeps running (benign GTK titlebar warning only). **AppImage fails
  locally** (`linuxdeploy` on CachyOS/Arch); release.yml builds it on Ubuntu — host limitation, not
  a regression.
- **Fresh clone:** `bun install --frozen-lockfile` and `bun run build` pass. Full `cargo test
  --workspace` in the clone compiled every crate then hit the 112 GB filesystem limit at the final
  link; the repo-tree run is green at **281 passed / 0 failed**.
- **Version:** left at **0.2.4** — the maintainer bumps it by hand. `docs/releases/v0.2.5.md` was
  drafted and then removed on request; no tag was pushed.
- **Remaining:** wire `stores/llm.ts` to the Rust resolver (needs the BYOK key synchronously, so it is
  a permanent `SecretStore` adapter today; the cross-driver test pins its rule), the P8 commit, and
  the unavailable smokes (live keys, real Drive, Windows/macOS, real arm64 device, AppImage locally).

- **Still open:** the P8 commit (the maintainer did not ask for one). Android arm64 / live-key /
  real Drive / large-download / physical-device smokes remain blocked here. The direct
  `adapters/db` view shims and device-local usage-ledger persistence were closed on 2026-11-20
  (see the top section).

## Hexagonal migration: P7 closeout ports landed (2026-11-14, uncommitted)

- **Typed settings moved to the core.** `crates/onspot-app/src/settings.rs` now owns `AppSettings`
  (all 32 fields), `VoiceTuning`, defaults, row merge, language/voice normalisation, choice
  validation, the Automatic-model migration, the retired ElevenLabs-voice rewrite, and
  `SettingsService::{load_document, patch_document}`. `settings.load` returns `{ settings, rows }`;
  `settings.patch` takes `{ patch: Record<string, string> }` (JSON-encoded fields), writes only
  changed rows and returns `{ settings, changed }`. `stores/settings.ts` keeps the optimistic
  store and delegates hydration/writes under `useCore('settings')`; legacy remains the fallback.
- **Provider catalog moved to the core.** `crates/onspot-app/src/providers.rs` reads the generated
  `assets/providers.json` (from `src/lib/adapters/llm/providers.ts` via
  `scripts/export-provider-catalog.mjs`) and owns `provider`, `modelOptions`, `automaticModel`,
  `automaticModels`, `modelLabel`, `providerNameFor`, `isChatModel`. `bun run providers:check`
  guards it and `architecture.yml` now checks both catalogs. `providers.ts` remains the Settings
  view catalog.
- **Bridge/types:** `settings.load`/`settings.patch` wire types; `bridge:types` now assembles
  `VoiceTuning`, `AppSettings`, `SettingsLoadResponse`, `SettingsPatchResponse` (51 types). The
  store has a compile-time coverage guard against the generated document.
- **Verified:** `cargo test --workspace` (app 108 tests incl. settings/provider), clippy `-D
  warnings`, `cargo fmt --check`, svelte-check 0 errors/9 warnings, `test:storage` (now also calls
  `settings.load`/`settings.patch` and restores the toggled field), `test:practice`, `test:sync`,
  `test:portability` (export → wipe → restore), boundaries (0 warnings), SPDX (385), catalog/
  providers checks, coupling `--check`, wasm rebuild.
- **Still open:** P5 legacy→core gloss/translation fixture assertion; Android APK build; Drive,
  live-key, real download and physical-device smokes. P8 cutover can now start without the two
  ADR promises blocking it.

## Hexagonal migration: P7 complete in code, web and desktop sync (2026-11-14, commit `c11ca8c`, branch `refactor/hex-arch-p0`)

- **Audit (2026-11-14):** P0-P7 gates re-run here and green except for the deferred work below.
  The P7 commit shipped a stale `coupling-matrix.md` (architecture CI would fail); regenerated and
  `--check` now passes. Two P7 promises from earlier ADRs are still unported: typed `AppSettings`
  defaults/merge/normalise (ADR-008) in `stores/settings.ts`, and the provider/model catalog plus
  automatic-model policy (ADR-010) in `adapters/llm/providers.ts`. P8's deletion list covers both,
  so they are cutover blockers. Gloss coalescing remains in `stores/practice.ts` (driver-side
  deviation, behaviour correct). P5's phrase entry was stale; its remaining gap is a legacy→core
  gloss/translation fixture assertion. Android builds remain unverified here (SDK/NDK present, no
  rustup Android targets); credential/device smokes unchanged.
- **Done:** session Markdown export (core builder, bridge command, UI route), backup format guards,
  sync decision policy + `sync.decide` (used by `syncNow`), checked-in language catalog with Rust
  lookup, prompt catalogue + seeding, pure reminder/onboarding decision helpers, the core
  reminder route used by the store, the onboarding decision used by the layout redirect, and now
  the whole-database export/restore flow.
- **Database backups:** `FileSystemSink` and `DatabaseFile` ports; `export.database` (dated name,
  format checks, `fs.save`), two-step `restore.pick`/`restore.confirm`/`restore.cancel` with the
  staged backup held in `Core`; bytes cross as base64 host calls. Native rusqlite import uses
  SQLite's online backup (no replaced file under open connections) and migrates old snapshots;
  the web host reuses `restoreSqliteBytes`. Data Settings use the core path under `useCore('export')`.
- **Verified:** 8 portability unit tests (secrets boundary, foreign-file rejection, staging and
  counts), 3 native snapshot tests (release v9 fixture → schema 12, export → fresh DB → re-export
  round trip), `cargo test --workspace`, clippy, svelte-check (0 errors), production build,
  boundaries and SPDX.
- **Language data:** `LanguageDataInstaller` port + `RunLanguageDownload` sequence the missing
  STT/voice/explanation-voice parts, fold worker progress into one figure and emit
  `download_progress`; `language.download`, `language.cancel_download` and
  `language.download_progress` are wired, the driver host calls keep bytes/workers local, and the
  existing progress bar reads the same store. `refreshLanguageData` now takes pending/readiness
  from `language.plan`; byte fields are `u32` so wasm never hands the driver a `bigint`. The
  checked-in catalog carries per-voice assets, so the planner sums them, dedupes URLs shared by the
  target and explanation voices, and keeps `transfer` below `storage` for compressed files
  (Japanese G2P). `voiceAssets` moved into `languages/voices.ts`; `assets.ts` is gone.
- **Verified:** the asset-level planner tests (shared model counted once, installed target still
  shares, Japanese transfer < storage), 3 download session tests (order/weights, skip installed,
  failure state), `catalog:check`, the browser storage check asserts `language.plan` bytes; all P7
  gates above plus wasm rebuild, `test:storage`, `test:practice`, workspace tests/clippy,
  svelte-check, build and boundaries.
- **Sync ports (P7):** `onspot-ports::sync` defines `RemoteSnapshot`, `SyncAccount`, `SyncProvider`
  (native/wasm variants), `OAuthBroker` and a narrow `SyncStore`; `HttpClient::send_bytes` carries
  binary bodies. `onspot-app::sync::run_sync` owns probe → compare → decide → upload/download, rejects a
  foreign/corrupt remote before importing it, and returns `completed`/`replaced_local`.
  `onspot-adapter-sync-webdav` (PROPFIND/MKCOL/PUT/GET, Basic auth, etag normalization) and
  `onspot-adapter-sync-drive` (appDataFolder, resumable upload, 401 refresh-retry) are behind the
  port. The bridge adds `sync.connect/account/disconnect/now`, `http.sync` (base64 binary HTTP),
  `oauth.access_token/connect/account/disconnect` shims, and a `RecordsStore`-backed `SyncStore`.
  `syncNow` and the WebDAV/Drive providers' connect/disconnect run through the core under
  `useCore('sync')`; `connectSyncCore`/`accountSyncCore`/`disconnectSyncCore` are in
  `core-client/sync.ts`.
- **Verified:** 9-case `syncDecisions.json` golden (decision table incl. both explicit choices),
  6 core `run_sync` tests, 8 WebDAV + 8 Drive adapter tests, `bun run test:sync` (Chrome + an
  in-memory WebDAV server with CORS: connect, upload, no-op, local edit + touched remote → needs-choice,
  explicit download restores, corrupt remote rejected before replacement), and
  `bun run test:sync:desktop` (release Tauri app under Xvfb + WebKitWebDriver against the same
  fixture: native SQLite export, plugin-HTTP WebDAV, rusqlite online-backup restore, foreign
  remote refused). `bun run test:portability` covers export → fresh context (wipe) → restore →
  history/Markdown intact, the fresh-database setup guide skip, and a due reminder reaching a
  stubbed system notification. `bun run test:portability:desktop` drives the real Tauri buttons and
  native GTK Save/Open dialogs under Xvfb/xdotool and verifies an exported setting returns. The
  web sync check now forces a real divergence (local write plus touched remote). Workspace tests,
  clippy, svelte-check 0 errors, build, boundaries, SPDX.
- **Driver host wiring fixed:** `getCoreClient` now installs the one `createCoreHost` and answers
  every `host_request` (`http.sync`, `fs.*`, `db.*`, `oauth.*`, language downloads, practice).
  Before this, only the practice store installed it, so sync/export/language could hang on a
  screen that had not booted Practice. The Tauri/Android shell also boots the core at startup so
  the host is ready before the first feature screen.
- **Desktop capability fixed:** the default capability granted `dialog:allow-save` but not
  `dialog:allow-open`, so **Restore .sqlite** was rejected before a picker appeared. Added the
  permission; the dialog's dynamic scope then lets `fs.readFile` read the chosen path.
- **Planner partial caches fixed:** `LanguagePlanInput.cachedAssets` carries the cached asset
  URLs, so the core prices only the missing files instead of the whole part. This closes the last
  known language-planner parity gap; a Rust test covers a voice whose shared model is cached.
- **Still open:** only the Drive smoke (needs real Google credentials; explicitly out of scope
  here).
- **Deviation recorded in `decisions.md`:** OAuth stays driver-side behind the `OAuthBroker` shim
  (client ids remain `VITE_GOOGLE_CLIENT_ID_*`), and reminders keep the current driver scheduler;
  the core carries the decision logic, not the platform I/O.
- **Environment:** `/mnt/data` hit 100% during the workspace test; removed the stale duplicate
  `src-tauri/target` (14 GB) and `target/debug/incremental`. Commit `e0515ed` holds P5/P6;
  P7 is uncommitted.

## Hexagonal migration: P6 complete (2026-11-12, branch `refactor/hex-arch-p0`)

- **P6 is implemented end-to-end:** device-local ledger math, live-header/refusal parsing,
  published Groq tables, display formatting, deterministic monitor, bridge snapshot/warning event,
  and the Settings/practice rewire behind `useCore('usage')`.
- **Coverage:** 48 captured goldens/interop/unit assertions across rate limits, limits, format,
  ledger and monitor behavior; browser gate now asserts `usage.snapshot` and the core-backed
  monitor store produce LLM meters.
- **Formatting decision:** grouped/compact/relative strings still use the driver's `Intl`; the
  core owns duration/quantity/portion/reset text. No locale package was added in P6.
- **External gaps:** live-key meter comparison and a desktop-webview usage-page smoke need a real
  provider key/device; physical Android remains unavailable. Core and web paths are verified.
- **Next:** run the external smoke when a key/device is available, then P7 (sync/export).
- **P5 status:** code-complete except the same live-key hover/restart smoke; P5/P6 work is
  uncommitted.

## Hexagonal migration: P5 started## Hexagonal migration: P5 started — insights aggregation ported (2026-11-12, branch `refactor/hex-arch-p0`)

- **Committed:** P4 is `74db35c` (`P4: port the LLM evaluation pipeline to the Rust core`).
- **P5 start:** `onspot-app::insights` now ports `src/lib/insights.ts` (`computeInsights`) with the
  same grouping (`category|normalized label`), worst-severity promotion, style exclusion, orphan
  filtering and newest-first occurrences. A captured golden passes.
- **Translation prompt:** `llm-openai::translation_prompt` ports the v3 schema, rules, French
  contrastive example, language guidance and chat messages; six language-pair goldens pass.
- **Translations path:** `llm-openai::translation` parses/validates the v3 reply; the bridge
  `translations.ensure` persists the set and emits `translations_ready`; the practice store uses it.
- **Insights path:** `insights.build` aggregates through `HistoryStore`/`RecordsStore` and the
  Insights page consumes it behind `useCore('insights')`.
- **Glosses/phrases:** `llm-openai::gloss` ports word-meaning and selected-phrase prompts/parsing
  (including optional POS); `glosses.ensure` and `phrases.ensure` persist with the legacy cache key
  and emit readiness events. The practice store coalesces identical in-flight jobs; the browser
  check verifies two identical requests make one provider call.
- **Smoke:** `test:practice` now also generates translations and builds insights on the core path.
- **Next:** translation prompt v3/parsing and the translation use case; glossary prompts/parsing
  with coalescing; phrase meanings; bridge commands/events; rewire the hover/translation/Insights
  data paths; cache interop and smoke.
- **Gates:** cargo fmt/clippy/test workspace green after the insights slice. P5 work is uncommitted.

## Hexagonal migration: P4 complete in code (superseded; committed `74db35c`) (2026-11-12, branch `refactor/hex-arch-p0`, uncommitted)

- **LLM pipeline:** `llm-openai` now holds byte-identical prompt rendering, JSON repair,
  `stripThinking`, extraction, evaluation parsing, explanation composition/markup and the
  Japanese/Persian guidance. The prompt matrix golden covers 3 modes × 6 levels × 3 languages ×
  2 instruction languages.
- **Ports:** `HttpClient` and `LlmProvider`; `OpenAiEvaluator` performs the OpenAI-compatible call,
  validates/repairs JSON and owns the token-bucket pacing over `Clock`. The host adds the API key
  and performs HTTP; the core never sees it (ADR-010).
- **Use cases:** `EvaluateAttempt`, `TestLlmConnection` and `EvaluatorPort` in
  `onspot-app::evaluation`; `RunPracticeSession` uses the Rust evaluator. The bridge exposes
  `evaluation.test_connection`; Settings' connection test branches to it.
- **Events:** `evaluation_finished { ok }` joins the P3 catalog.
- **Deliberate boundaries:** provider/model catalogs and DeepSeek balance stay driver-side until
  P6/P7; pacing learns only the configured per-minute bucket here (header learning belongs to the
  P6 ledger). Desktop uses the Tauri HTTP plugin, web uses `fetch`.
- **Verified:** 109 prompt-matrix cases, parse/explanation/repair/extract goldens, pacing and
  evaluator tests; cargo fmt/clippy/test workspace; `bun run check`/build; boundaries; SPDX 337;
  `test:practice` full loop + connection test; `test:storage`; Tauri build; desktop connection test
  via WebKitWebDriver; Android `cargo check`.
- **Not verified:** a live provider key/reply (only stubbed) and physical Android. No commit.

## Hexagonal migration: P3 complete in code## Hexagonal migration: P3 complete in code; media smoke needs models (2026-11-12, branch `refactor/hex-arch-p0`, uncommitted)

- **Core loop:** `RunPracticeSession` owns the full state machine, prompt choice/generation,
  persistence, resume/open, session writes, playback intents and the event snapshot. Ports are in
  `onspot-ports`; DSP is in `onspot-dsp`; ADR-009 records the decisions.
- **Bridge:** `practice.*` commands, `core.host_reply`, and a request/response host channel let the
  same Rust ports call capture/STT/evaluation/prompt code on wasm and Tauri. The driver owns the
  250 ms interval and calls `practice.tick`; the core owns the 60 s deadline.
- **Adapters:** `onspot-adapter-native-stt` wraps the plugin's whisper.cpp engine. The Tauri host
  shim still uses the existing plugin path, so one model cache is kept.
- **Svelte:** `stores/practice.ts` branches on `useCore('practice')`, maps snapshots into the existing
  view shape, and keeps P5 translation/gloss fields while they remain driver-side.
- **Fixed:** dev probe/storage check each booted a second wasm core and replaced the event sink;
  both now share `getCoreClient` (the fixture check uses a separate module instance).
- **Verified:** cargo fmt/clippy/test workspace (28 app tests including four races + event stream);
  `bun run check` 0 errors (9 pre-existing About warnings), production build, boundaries, SPDX 324,
  `bridge:types`, `bun run test:practice` in Chrome, `bun run test:storage`, `tauri build
  --no-bundle`, 15 s Xvfb launch, Android `cargo check --target aarch64-linux-android`.
- **Smoke detail:** the web check stubs Groq STT/chat and persists a real attempt. The desktop
  release recorded 4.1 s through a PipeWire null source, ran native whisper.cpp + a local LLM stub,
  and persisted attempt `attempt-…` with its correction. Not verified: human-quality transcription/
  TTS listening and a physical Android run. Committed as `baa6f5f`.

## Hexagonal migration: P3 started; P2 complete (2026-11-12, branch `refactor/hex-arch-p0`, uncommitted)

- **P3 map:** `docs/architecture/practice-loop-map.md` maps every `practice.ts` export/caller/state
  write to a P3 use case, port, view adapter, P5 or P7 destination; proposes
  `RunPracticeSession`, the event snapshot, stable error codes and the four race tests. Posted for
  phase re-approval; proceeding unless the owner objects. `practiceSession.ts` stays as the
  sample/live view context.
- **P3 DSP done:** `onspot-dsp::speech` now owns `is_silent`, `cap_words` and
  `MAX_ATTEMPT_WORDS`; `crates/onspot-dsp/tests/golden.rs` passes every P0 silence/cap fixture.
- **Records:** `RecordsStore` in `onspot-ports` and `SqlRecordsStore` in repo-sql cover the rest of
  `SqlDatabaseAdapter`: prompt filtering/CRUD, full sessions and attempts (JSON translations,
  follow-up and word glosses with the legacy tolerant parse), corrections replacement, audio,
  prompt submissions and sync metadata. Domain records live in `onspot-domain/src/records.rs`.
  Round-trip and v9-fixture reads are in `crates/adapters/repo-sql/tests/repositories.rs`.
- **Hosts:** `HostAdapters.records` is populated by both the wasm bridge and Tauri setup, ready for
  P3; this adds no bridge commands, which stay in the phases that own those use cases.
- **Web fixture gate:** `CoreStorageCheck` reads `onspot-v0.2.4.sqlite` through Vite's `?url`, opens
  it in an in-memory sqlite-wasm DB, passes a JS SQL host to `init_core_wasm`, and asserts the Rust
  migration reaches schema 12 with 2 sessions / 3 attempts / 1 correction. Then it re-inits over OPFS
  for the existing browser contract. `bun run test:storage` passes and still checks reload
  persistence, history writes and the secret-leak regression.
- **Typed settings:** deferred to P7 by ADR-008 because defaults/merge depend on the language,
  provider and voice catalogs. P2 owns the persisted rows; the store calls `settings.*`.
- **Deploy provisioning:** `.github/workflows/pages.yml` and `cloudflare.yml` install the locked
  wasm-bindgen CLI and run `bun run bridge:wasm` before Vite; `scripts/cf-deploy.sh` does the same
  when the package is missing. Desktop/Android keep using the Tauri transport.
- **Verified:** cargo fmt/clippy/test (including the new repositories tests), `bun run check` 0
  errors (9 pre-existing About warnings), `bun run build` with no fixture/probe in `build/`,
  boundaries, SPDX 306. `bun run test:storage` passed.
- **Tauri build:** npm `@tauri-apps/*` aligned to the resolved crates; `bunx tauri build
  --no-bundle` succeeds and produced `target/release/onspot`. Android/NDK and the wasm target are
  absent here, so the bridge package was not rebuilt locally. Committed as `baa6f5f`.


## Hexagonal migration: P2 completed on both drivers (2026-11-12, branch `refactor/hex-arch-p0`, uncommitted)

- **Web SQL host:** `init_core_wasm` takes an optional `{ execute, select, batch, close }` host built by
  `core-client/sqlHost.ts` over `getDatabaseAdapter().driver()`; `WasmSqlDriver` awaits the JS promises
  and runs the same Rust migration/stores. `dispatch` is async; Tauri's `core_command` and both wasm
  exports return promises. Ports and stores have native `Send + Sync` and wasm `?Send` flavours
  (ADR-007); repo-sql's rusqlite driver is behind the default `native` feature.
- **Browser proof:** `bun run test:storage` starts the dev server with `VITE_CORE_BACKEND=core`, drives
  real Chrome with `playwright-core`, and waits for the dev-only `CoreStorageCheck`: Rust migration,
  `settings.set/get/list`, `history.list/search`, a rename+delete cycle, a secret that must not appear
  in `settings.get` or a whole-db export, then a reload where the setting is still present. Passes.
- **Screens:** Settings reads/writes its rows through `settings.*` (with a logged legacy fallback if
  the bridge is unavailable); History loads, searches, renames and deletes through `history.*`.
  `FEATURES_WITH_CORE` now includes `settings`/`history`, and an unset `VITE_CORE_BACKEND` defaults to
  `core`; `legacy` is still selectable. Secrets moved behind `core-client/secrets.ts`
  (`localStorage`, same key names) with the store API unchanged.
- **Not ported:** the typed `AppSettings` defaults/merge document still lives in `stores/settings.ts`
  (it now calls the bridge for rows); language/voice normalisation stays with the language registry.
  The schema-9 fixture is migrated on rusqlite but not separately through the web shim; the browser
  check uses a fresh OPFS database. `tauri build` and Android were not run.

## Hexagonal migration: P2 storage foundation (2026-11-12, branch `refactor/hex-arch-p0`, uncommitted)

- **Schema:** `crates/adapters/repo-sql/src/schema.rs` holds migrations 1–12 verbatim (`SCHEMA_VERSION`
  12); `migrate.rs` creates `schema_migrations`, applies each missing version with its row in one
  `batch` transaction (sequential fallback when a driver has none) and reuses the legacy quote-aware
  splitter.
- **Driver:** `RusqliteDriver` (rusqlite 0.32 `bundled`, one mutexed connection, 5 s busy timeout,
  `foreign_keys = ON`, transactional `batch`). ADR-005 records why 0.32: `libsqlite3-sys` is
  `links`-pinned and plugin-sql locks 0.30; 0.37 would have downgraded sqlx. The plugin stays
  registered until P8 and both paths open the same file.
- **Ports/stores:** `SqlDriver`, `HistoryStore`, `SettingsStore` in `onspot-ports`;
  `SqlHistoryStore`/`SqlSettingsStore` in repo-sql; session setup JSON parsed with the legacy
  completeness rule; delete cascades through the FK. BYOK keys are filtered from
  `settings.list`/`get` even if a restored file contains the prefix.
- **Commands/events:** `history.{list,search,rename,delete}`, `settings.{list,get,set}` with ts-rs
  types, `settings_changed`/`history_changed` events, and `BridgeState` booted with the native
  stores in `src-tauri` setup (host `onspot.db`). The dispatcher stays sync and drains the async
  services with `futures::executor::block_on`.
- **Fixture/tests:** `crates/adapters/repo-sql/tests/fixtures/onspot-v0.2.4.sqlite` (synthetic
  schema 9: 2 sessions, 3 takes, prompt, correction, audio, settings, sync row; source `v9.sql`).
  Tests cover fresh install, v9 → 12 with row counts and pre-10 `setup NULL`, `integrity_check`,
  `foreign_key_check`, settings/history round trips and cascade. Search: 10 captured cases from the
  extracted `src/lib/utils/historySearch.ts`, replayed in Rust; ADR-006 lists the JS-vs-Rust regex
  gaps (lookaround/backrefs, Unicode `\b`).
- **Verified:** cargo fmt/clippy/test (repo-sql 4 integration + 5 unit, app search golden + settings
  filter), `bun run check` 0 errors (9 pre-existing About warnings), build, boundaries, SPDX 298,
  golden + typegen byte-identical over two runs.
- **Not done (honest gaps):** the web host SQL shim and a browser test harness; typed
  `AppSettings` defaults/merge; `SecretStore`; the Settings/History Svelte stores still use the
  legacy adapter (default unchanged); prompt/gloss/translation/usage repositories; Android build;
  no commits.

## Hexagonal migration: P1 bridge spine complete (2026-11-12, branch `refactor/hex-arch-p0`, uncommitted)

- **Core:** `onspot-app` owns `Core` (config, sinks, sequence), `UiEvent` (`pong`, `error`) and the
  `EventSink` trait; `onspot-bridge` re-exports them (ADR-004) and owns the dispatcher, `BridgeError`
  (`bridge.unknown_command`, `bridge.invalid_payload`, `bridge.serialize_failed`) and the
  `bridge.v1` handshake (`InitResponse`). `core.ping` echoes `note` and emits `Pong`.
- **Transports:** wasm-bindgen exports (`init_core_wasm`, `dispatch_wasm`) with JSON-compatible
  serialization, and a Tauri `Channel<Value>` sink; `src-tauri` registers pass-through
  `core_init`/`core_command` and manages `BridgeState`. Same response shapes on both sides.
- **Driver:** `src/lib/core-client/{backend,transport}.ts`, generated `types.gen.ts` +
  `bindings/` (ts-rs), and `CoreBridgeProbe.svelte` mounted only when `import.meta.env.DEV`.
  `bun run bridge:types` regenerates (byte-identical); `bun run bridge:wasm` builds the gitignored
  `static/core-bridge/` package (wasm32 + wasm-bindgen 0.2.130).
- **Verified:** web probe in headless Chrome (`init bridge.v1 · app 0.2.4 · seq 1`; `ping … seq 2 ·
  note dev probe`; `events pong → pong`); desktop probe through Xvfb + WebKitWebDriver
  (`core bridge · tauri`, same values); the probe is absent from `build/`; bridge type exports are
  byte-identical over two runs; cargo fmt/clippy/test, bun check 0 errors (9 pre-existing About
  warnings), build, SPDX 284, boundaries, coupling matrix 232 files.
- **Not verified:** an Android build (no target/NDK pass here; the bridge's Tauri feature uses only
  `Channel`, which is cross-platform); a clean clone's dev probe reports the wasm package missing
  until `bun run bridge:wasm`. No commit yet.

## Hexagonal migration: P0 complete (2026-11-12, branch `refactor/hex-arch-p0`, uncommitted)

- **Workspace:** the root `Cargo.toml` (resolver 2) joins `crates/onspot-{domain,ports,app,dsp}`,
  `crates/adapters/{llm-openai,repo-sql,sync-drive,sync-webdav,native-stt}` (packages
  `onspot-adapter-*`), `bindings/onspot-bridge`, `src-tauri` and `src-tauri/plugins/speech`. The
  release profile moved to the root (Cargo ignores a member's), the host linker pin moved to
  `.cargo/config.toml`, the nested `src-tauri/Cargo.lock` was deleted, and `src-tauri` was
  rustfmt-normalised once (10 files, wrapping/indentation only). Every crate has SPDX, a smoke test
  (verified: 1 passed each) and path dependencies that encode the allowed direction.
- **Docs:** `docs/architecture/{hexagonal-blueprint,PORTS,BRIDGE,DRIVER-GUIDE,coupling-matrix}.md`
  and `adr/001-crate-layout.md`, `adr/002-core-backend-toggle.md`, `adr/003-golden-fixtures.md`.
- **Guards:** `scripts/check-boundaries.mjs` (cargo tree for the four core crates + TypeScript layer
  warnings, `--strict` ready), `scripts/coupling-audit.mjs` (222 files; top offenders
  `sync/google/oauth.ts` 18, `platform/pwa.ts` 17, `FeedbackPanel.svelte` 13; 0 adapter→component
  imports), `scripts/capture-golden.mjs` (5 modules, 33 cases under `crates/**/tests/golden/`).
- **Scripts:** `bun run lint:boundaries`, `bun run audit:coupling`, `bun run golden:capture`; new CI
  job `.github/workflows/architecture.yml` (boundaries, stale matrix, fixture diff, fmt, clippy, test).
- **Audit corrections:** `stores/practice.ts` is 1,757 lines (not ~1,453); `practiceSession.ts` is a
  39-line Svelte context helper, not orchestration; `prompt.ts` owns the schema/messages and
  `languageGuidance.ts` only language rule text; `processing.ts` is the shared requirement source for
  Settings and the Practice gate; the schema is at 12 while v0.2.4 ships 9 (the fixture must cover
  both); `src/` is ~49,400 lines across 222 files; Rust is 783. Details: blueprint "P0 audit corrections".
- **Verified:** `cargo check --workspace`, `cargo fmt --all -- --check`, `cargo clippy --workspace
  --all-targets -- -D warnings`, `cargo test --workspace`; `bun run check` 0 errors (9 pre-existing
  warnings in the uncommitted `routes/about/+page.svelte`), `bun run build`, `bun run spdx:check`
  (271), boundaries, coupling `--check`, fixtures byte-identical over two runs. `bun run tauri dev`
  was not launched (no display here); `cargo check -p onspot` covers the shell.
- **Not done:** no commit yet on the new branch; `VITE_CORE_BACKEND` is documented and typed only
  (no runtime reader until P1); the SQLite fixture databases at schema 9 and 12 are P2 work.

## About page replacement (2026-11-11, uncommitted)

- `/about` now uses the paper/stationery prototype; the separate `/about-preview` route was deleted.
  The page has one internal scroll container under `AppHeader`, with the phone bar at the bottom.
  The reveal observer is rooted to that scroller and marks the initial viewport before hiding
  anything; the footer uses a `-2%` bottom margin so it can still reveal.
- **Copy corrected:** audio is transcribed on-device **or** by the cloud speech provider the learner
  chooses; the transcript goes to the chosen LLM, not the recording. The page says generated prompts
  are shared by default and can be turned off in Settings → Data, and names AGPL-3.0-or-later.
- **Paper and dark mode:** large sheets use `--card` plus the published `--paper-key` texture (not
  the lighter raised-key brown); small taped cards and the repo card use `--key`. Tapes use the
  existing `tape-crepe.webp` / `tape-grain.webp` textures. Dark mode follows the app's surface ladder.
- **Type:** Source Serif 4 for the hero, headings, body, steps, scope lists and notes; mono for
  labels, numbers, tape tags and the colophon.
- **Motion:** all transitions are transform/opacity only. Box-shadow, background, border and colour
  transitions were removed; the hero tilt is compositor-promoted. Steady headless scroll at 60 Hz
  measured ~58 fps with no long frames after the reveal; 120 Hz hardware was not available here.
- **Verified:** `bun run check` 0/0, build, SPDX 257, `git diff --check`; Chromium at 1280×900 and
  390×844 in light/dark: one scroller, no horizontal overflow, header above/below correctly, all six
  reveals reached, no console errors. The light/dark hero and lower dark card sections were inspected
  in screenshots.

## Prompt contributions, Russian fallback, short prompts (2026-11-11, uncommitted)

- **Russian prompts without a model:** `promptCatalogue.ts` now carries 8 `ru` entries beside the
  English ones, so choosing Russian shows a real Russian prompt even when no LLM is configured.
  Verified in the app: `ru-morning-routine` appeared with no English-fallback note. Other
  instruction languages still depend on generation (or show English).
- **Short generation:** `promptTopic.ts` asks for a 5–6 word task, rejects more than 6 words, caps
  the task at 140 characters (title 50), and still rejects wrong-script/repeat answers. Existing
  stored prompts are untouched.
- **Visible failures:** when a model is configured but prompt generation fails, `requestPrompt()`
  shows a toast with the reason before falling back. Without a model the English note remains.
- **Outbox + opt-out sharing:** migration 12 adds `prompt_submissions` (prompt-only payload: title,
  text, both language codes, level, mode, createdAt, attempts/error). `practice/promptSubmissions.ts`
  queues every generated prompt unless the learner turns **Settings → Data → Share generated
  prompts** off (it is on by default), uploads up to 20 at a time, retries with backoff, and forces
  a retry on `online`. Prompts generated while it is off stay local; re-enabling drains the outbox
  but does not backfill them. Queueing and flushing also wait for `settingsReady`, so a stored
  opt-out is applied before any upload. No transcripts, recordings, corrections, keys or device ids
  leave.
- **Server: deployed.** `server/prompt-submissions/` is a Cloudflare Worker + D1 ingest service
  (`POST /`, `GET /health`) with validation, CORS and SHA-256 content dedupe, storing no IP. Live at
  **https://onspot-prompt-submissions.khizardevelops.workers.dev**; D1 `onspot-prompts`
  (`0f2fd610-3719-4fb6-bdc7-9db4191a1a65`, APAC). The folder was migrated from `wrangler.toml` to
  `cloudflare.config.ts` (`cf`, Wrangler bundler); `cf deploy` works. The app defaults to that URL and
  `VITE_PROMPT_SUBMISSIONS_URL` overrides it. Rows are `pending` for review and never served.
- **Retrospective POS:** historical glosses now gain part-of-speech labels without losing their
  translations. The DB parser preserves `pos`/`posSections` (it used to drop both on reload); when
  `showWordPos` is on and a section has no labels, `ensureWordGlosses` re-requests only the hovered
  section with POS and merges it. It never gloses a whole session or the history. `posSections`
  remembers a blank answer so it is not paid for again. The tooltip only shows POS while the setting
  is on, and `AttemptCard` no longer gates it on `llmConfigured`.
- **Verified:** check 0/0, build, SPDX clean; migration 12 on a pre-12 DB and a fresh DB; Russian
  catalogue count 8; no-model Russian prompt; generated-Spanish/English behaviour unchanged;
  Worker handler (valid, duplicate, no-consent, overlong, bad level, health, preflight); live Worker
  health, ingest and duplicate against production D1 (test row deleted); app outbox (off = 0 queued,
  blocked ingest left 1 pending, online event flushed it) and the Settings toggle persisted;
  historical gloss `Je mange...` gained `verb`, tooltip read `eat / verb`, and both survived reload.
  Payloads contained only the listed fields. After the opt-out default and 6-word cap: check 0/0,
  build and SPDX clean; no browser run.

## Instruction-language prompt catalogue + generation (2026-11-10, uncommitted)

Prompts are no longer English text translated at session start. They are written in the language of
instruction from the start, by one of two sources:

- **Catalogue:** `src/lib/practice/promptCatalogue.ts` holds the bundled English and Russian
  prompts keyed by `instructionLanguage`; the Japanese- and Persian-specific topics are tagged with
  `targetLanguages`. `LanguageDefinition.prompts` and `LanguagePrompt` are gone.
- **Generation:** `adapters/llm/promptTopic.ts` asks the learner's LLM for `{ title, text }` in the
  instruction language, with the target language, level, mode and recent titles to avoid. It
  validates length, rejects a wrong-script answer (`couldBeWrittenIn`) and exact repeats.
- **Selection:** `stores/practice.ts` `requestPrompt()` (async, guarded by a request counter) tries
  generation first when an LLM is configured, stores the result with `category: 'generated'`, then
  falls back to stored prompts for the pair, then English catalogue entries with
  `promptEnglishFallback: true` (the bar says "Shown in English: …"). Prompts only change between
  takes. `nextPrompt()` and `newSession()` start a request; a late answer cannot replace a newer
  prompt or one from a session opened meanwhile.
- **Storage:** migration 11 adds `prompts.instruction_language TEXT NOT NULL DEFAULT 'en'` (backfills
  legacy English rows). `Prompt.instructionLanguage`, `listPrompts(language?, instructionLanguage?)`,
  the SQL selects/upserts and the legacy JSON import are updated. Seeding is per target **and**
  instruction language; catalogue ids are the row ids, so seeding is idempotent.
- **Instruction-language change:** a draft asks for a new prompt in the new language; a session with
  takes keeps its recorded prompt and uses the new language from the next prompt on.
- **Removed:** `promptDisplayText`, `translateCurrentPrompt`, `translatePromptText`, the sample
  session field.
- **Verified:** check 0/0, build, SPDX 254; migration 11 on a pre-11 SQLite DB; catalogue seeding
  (at the time: es 0, en 8, ja 11, fa 11; Russian added later); generation through the real adapter against a local
  OpenAI-compatible stub; in the app: generated Spanish prompt, stored-Spanish reuse with no model,
  English fallback with its note, and the generated row still present after reload. No live Groq
  call (no key configured).

## Current State

**Six planning ideas build again, with the batch's defects fixed (2026-11-10, uncommitted):**
`@lucide/svelte` v1 no longer exports brand icons, so `/about` now draws the GitHub and X marks
as inline SVG snippets; the optimizer failure that broke `/about` preloading and `/welcome/` HMR is
gone. The `theme`, `zoom` and `textSize` stores read their initial value through a plain const, so
the four `state_referenced_locally` warnings are gone. Prompt translation resets to the source
language when no translation is needed, also runs when a session is opened or the app starts, and
ignores a late answer; JSON backup restore keeps `freeflow` sessions; Settings' About link follows
the app's base path. `check` 0/0, build, SPDX 252. Prompt translation verified live against
Groq: English→Spanish on instruction-language change, reset to English, and startup translation
after reload all work.

**Six planning ideas implemented (2026-11-10, uncommitted):** all ideas requested by the user
from `docs/planning/ideas.md` are now shipped and archived in `docs/planning/archive/ideas.md`
under the 2026-11-10 heading.

1. **About page (`/about`):** dedicated route at `src/routes/about/+page.svelte` with the
   app's aims, what it can/cannot do, an AGPL-3.0 note, GitHub repo link and
   `x.com/khizardevelops` link. Added to the top-nav (Info icon) and hamburger menu. The old
   `WhatOnspotDoes` block was removed from Settings and replaced with a link row to `/about`.
   `+page.ts` marks the route as `prerender = true`. `pageHref('/about')` builds the href from
   `resolve('/')` without calling `resolve('/about')` to avoid SvelteKit typed-route constraint.

2. **Language-aware prompts:** (superseded 2026-11-10 by the catalogue + generation work above)
   `PracticeState` carried `promptDisplayText` (the prompt text
   translated into the instruction language). `nextPrompt()` calls `translateCurrentPrompt()`
   in the background; a new `setInstructionLanguage()` export (used by Settings instead of raw
   `setSetting`) re-translates when the language changes. `PracticeScreen` shows
   `promptDisplayText || prompt.text`. English is the seed language (no-op). Falls back silently.
   `translatePromptText()` is a new export from `adapters/llm/glossary.ts`.

3. **Dynamic follow-up font size:** `ExplanationText.svelte` uses `fitFontSize` to compute a
   length-based scale clamped between 12 px and 22 px and stored as `--follow-up-font-scale`.

4. **Part-of-speech in word tooltips:** `showWordPos` boolean setting (default `false`). When on,
   `generateSectionGlosses` requests a `pos` object from the LLM alongside glosses. POS is stored
   in a new optional `pos` array in `TextGlosses` and shown as the detail line in the hover label
   (`transcriptMeanings.svelte.ts` `#wordLabel`). The toggle sits in Settings → Language →
   Show part of speech in word tooltips. `CHOICES.mode` and the Settings mode selector now include
   `'freeflow'`.

5. **Free-flow speaking mode:** `RunMode` gains `'freeflow'`. The mode selector bar and Settings
   Default mode dropdown include the new option. In free-flow: the prompt area shows "Speak freely
   — say anything you like" (muted italic); the evaluation LLM prompt omits the topic line and
   instead asks the model to assess coherence and substance; the follow-up is an open question
   about what they said. History shows "Free Flow" for such sessions.

6. **TypeScript:** `tsc --noEmit` is clean (0 errors) after all changes.

## Current State

**Native Supertonic is measured and planned, not built (2026-11-10):** on identical sentences at
8 steps, native sherpa-onnx at 2 threads needs 0.33 s of computing per second of speech on the laptop
(WASM 1.68) and 0.51 s on the S24 FE (WASM 1.87). The Tauri apps still run Supertonic as WASM. The
plan, results and traps are in `docs/prompts/native-supertonic-voices.md`; no app code changed.

**Floating surfaces and sheet motion fixed (2026-11-08, uncommitted):** neo's menus, select lists and
tooltips open in place at every interface scale (`utils/floatingZoom.ts`, `.neo-tooltip` in
`app.css`); the Feedback sheet rises in 420 ms and settles from the finger's speed; the Practice
page no longer freezes at fractional widths. Details in `decisions.md`.

**Voice loudness is leveled (2026-11-08, uncommitted):** every on-device clip (read-backs, long
texts and explanations piece by piece, voice samples, the Settings preview) is brought to −20 LUFS
(BS.1770) and peak-limited at −1 dBFS when it is made, in `processPcm`. Cloud clips are not.
Details in `decisions.md`; numbers in `docs/benchmarks/tts.md#loudness`.

**Every on-device-voice language offered (2026-11-08, uncommitted):** 35 study languages and 35
languages of instruction (every code in `VOICES_BY_LANGUAGE`; Urdu and Bengali got Piper voices:
Fasih, Aegis, Google — voice check 3/3), built
from one table, `LANGUAGE_FACTS` in `languages/index.ts` (names, CC-MAIN-2026-43 web share,
Whisper name, writing, direction). French, Japanese and Persian keep hand-written definitions;
the rest come from `requestedLanguage()` (Whisper small, general prompts, sample sentence as
preview, Supertonic F1 or the first voice as default). Japanese is now offered; Persian read-back
can run on the device (Piper Amir default). `defaultInstructionLanguageFor` (English, or Russian for
learners of English) is used on load and on language change. `languages/support.ts` +
`LanguageSupportNotice.svelte` warn in Settings (Language, and Text-to-speech) when the configured
engines cannot handle a selected language. `segments.ts` ends sentences at `।`/`॥`, Urdu `۔` and the Greek
question mark (U+037E); `words.ts` splits Chinese with a `zh` segmenter. The first-run picker
got search and scrolling (but it never opens: settings always load a language). Verified in
Chromium on the dev server (lists, notices for four configurations, the phone select, Korean and
English switches); check 0/0; SPDX.

**Sessions keep their setup; voices remembered per language; popup under zoom (2026-11-08, uncommitted):**
- `Session.setup` (schema migration 10, `sessions.setup` JSON): studied + instruction language,
  `ttsMode`, read-back and explanation voice, pace. `practice/sessionSetup.ts`
  (`setupFromSettings`, `parseSessionSetup`, `usableSetup`, `inferSessionSetup` for sessions from
  before: take voice → language, transcript letters, translations/gloss keys → instruction).
  `practice.ts`: new sessions record it; `openSession` puts it back into Settings (toast when the
  languages change) and stores an inferred one; `keepOpenSessionSetupCurrent` saves later changes
  (800 ms debounce); `hydrateLatestSession` reopens the newest session only when its languages
  equal Settings' (startup never changes languages). Backups carry it (`export.ts`).
- `settings.ts` `targetVoiceByLanguage` / `explanationVoiceByLanguage`, kept by `setSetting`
  (`withRememberedVoices`): a language change brings back that language's last voice; read-back
  falls back to the language's default, an explanation voice stays empty for a by-ear choice.
- `WordGloss.svelte`: floating-ui under CSS `zoom` (`zoomedPlatform`): label size in zoomed px,
  gap/padding × zoom, result ÷ zoom. Was up to 63 px off at 125 %.
- Verified in Chromium (`tools/session-setup-check.mjs`, `tools/hover-check.mjs` at 80/100/125/150 %,
  390 and 1280 px); check 0/0.

**Arabic-script text and the follow-up's language (2026-11-08, uncommitted):** Noto Naskh Arabic is
bundled (`@fontsource/noto-naskh-arabic`, 400/700, Arabic subset) and backs `--font-sans`,
`--font-serif`, `--font-mono` and `--neo-font-family`; `--font-persian` became
`--font-arabic-script` (the same face, no Vazirmatn). `segments.ts` exports `SENTENCE_END_MARKS`,
`CLAUSE_END_MARKS` and `endsSentence`, used by `explanation.ts` (`asSentence`),
`correctedPassages.ts` and `speechPieces.ts`. `languages/textLanguage.ts` `couldBeWrittenIn`
(scripts per language in `LANGUAGE_FACTS.scripts`); `evaluate.ts` drops a follow-up whose question
is not in the studied language; the prompt says "never in <instruction language>". Verified in
Chromium: a seeded card (Persian studied, Urdu instruction) renders every Urdu word joined; logic
13/13; check 0/0.

**Take card voice menu (2026-11-08, uncommitted):** the card's actions menu lists the voices
inline under "Voice · <model>" headings (no hover submenu, which opened at the far edge). Menus are
capped to the window: `onScreen` (`neo.ts`) now also caps the menu list, because neo rewrites the
floating element's style attribute and dropped the cap (the list ran 90 px past the window).
Verified at 1280×800 (scrolls inside, last voice reachable with the wheel) and 390×844.

**Speaking pace (2026-11-08, uncommitted):** `targetSpeechPace` (default 0.9) slows the target-language
voice at generation for both engines; one `pace` travels service → `LocalVoiceWorker` → worker →
adapter. Prepared words now come right after the explanation in the background queue.

**Word taps prepared ahead (2026-11-08, uncommitted):** the take being read gets each distinct
word of its correct version and follow-up question made in the background, with the options a tap
uses (`wordSpeechOptions`), so a tap plays from storage in ~3 ms instead of 3–5 s.

**Voice library in Settings (2026-11-08, uncommitted):** the on-device voice rows open a library
(`components/settings/VoiceLibraryPanel.svelte`, `stores/voiceLibrary.ts`) beside the settings on
wide pages and as a sheet on narrow ones; voices grouped by model with download (shared for
Supertonic), Try/Sample, approval and install tags. `VoiceTrigger.svelte` is the shared trigger
(also used by the cloud `VoicePicker`). Service gained `synthesizeVoiceSample` and a shared
`speakOnDevice`. French Piper voices gained hosted samples. Supertonic files are checksum-verified;
runtime C++ exceptions are made readable. Verified in Chromium at 1440/900/390 px (download, try,
sample, choose, Escape focus return, explanation role, no overflow, 36 px buttons), check, build.

**On-device voices for any language: Supertonic 3 + Piper (2026-11-08, uncommitted on `main`,
alongside the 2026-11-07 work):** any instruction language and any target language can now have
an on-device voice. Decision and evidence: `decisions.md` (2026-11-08), `docs/benchmarks/tts.md`.
- **Voice table:** `src/lib/languages/voices.ts` lists every voice by ISO 639-1 code
  (`VOICES_BY_LANGUAGE`, `ALL_VOICES`); one voice serves both roles. Supertonic voices for 31 codes
  (10 styles each, `supertonic-<code>-<f1…m5>`), the existing Piper fr/en voices, Piper Persian ×5
  and Chinese Huayan, piper-plus Japanese ×3. `LanguageVoice` is a union by `engine`
  (`piper` | `piper-plus` | `supertonic`); `LanguageDefinition.voices` and `EXPLANATION_VOICES`
  are gone. `voicesFor` (target; empty unless `local.tts`) and `explanationVoicesFor` read the table.
- **Engine:** `speech/tts/supertonic/` runs Supertonic 3 int8 on the official prebuilt sherpa-onnx
  v2.0.1 WASM (unmodified, from `static/sherpa-onnx/`, filled by `scripts/sherpa-tts-assets.sh`;
  four CI workflows run it). The glue is evaluated with `globalThis.eval` inside the existing
  module worker; one shared model (`supertonicModel.ts`, held/released by voices, `free()` on the
  last); Supertone's reference 8 steps / speed 1.05 (3 sounded watery; cache keys include both); piece trimming relative (−40 dB); peaks above 0.95 scaled down. Model files: Hugging Face mirror pinned
  to a revision, cached in `onspot-tts-cache`.
- **Layout:** the shared worker pieces moved from `tts/piper/` to `tts/local/` (`tts.worker.ts`,
  `LocalVoiceWorker.ts` — renamed from `WorkerPiperAdapter` —, `registry.ts`, `cachedFetch.ts`,
  `assets.ts`). `tts/voices.ts` was folded into `service.listLocalVoices`. Dead registry methods
  removed. Piper/piper-plus behaviour unchanged.
- **Downloads:** `languageData.ts` counts a download shared by the target and explanation voices
  once (Supertonic model). Settings labels are engine-neutral; the explanation "Play sample" button
  shows only for voices with a hosted sample.
- **Dev tool:** `/model-lab/voices/` checks every voice loads and speaks (pass/fail, load, rtf, clip).
- **Verified:** check 0/0, SPDX, build; 48/48 voices pass on the dev server; production build
  re-checked (es Supertonic, zh Piper); product read-back + SQLite replay + Supertonic pair
  explanation; Settings 1280/390 px. **Not verified:** phones, Safari, Tauri webviews, a live take.
- **Open:** user to confirm 3 vs 5 steps by ear; Persian `local.tts` stays off until a voice is
  approved by listening; Supertonic has no hosted samples to audition before download.

**Persian, cloud-only, and right-to-left text (2026-11-07, branch `fix/dark-mode-visual-depth`,
uncommitted):** Persian (`fa`) is offered everywhere from Settings → Language and the first-run
picker, but needs no download: Groq Whisper (`language=fa`) for STT, any configured cloud LLM, and
ElevenLabs/OpenAI-compatible read-back.
- **Registry:** `LanguageDefinition` gained `direction` and `local: { stt, tts, correction }`.
  Persian sets `direction: 'rtl'`, `voices: []`, `defaultVoice: ''` and all three `local` flags
  `false`; `isCloudOnly()` lives beside `LANGUAGES`. French and Japanese are `ltr` with all three
  local engines on, so their behaviour is unchanged.
- **Cloud-only enforcement:** the first-run language picker and `setTargetLanguage` switch Local →
  Cloud and disable the Local options with a hint; `initSettings` repairs stale/restored settings;
  `processing.ts`, `languageData.ts` and the three Settings sub-panels
  (`Transcription`/`Correction`/`Readback`) treat `local.* === false` as Cloud; `CapabilityRow`
  takes `localAllowed` and locks its segmented control.
- **RTL:** `directionForText()` (Arabic/Hebrew script → `rtl`, else `auto`) drives `dir` on
  `Transcript` (new `direction`/`locale` props), follow-up questions, inline `<mark>` highlights in
  explanations, correction original/replacement/alternatives, word-pair source/target, the Practice
  prompt and History snippets. Arabic-script text uses a new `--font-persian` stack; **inline
  highlights and word-pair source words must use it too**, or the UI serif/sans fallback shapes
  Persian badly (joined forms and detached dots). The Feedback correction line is `dir=rtl` for
  Persian text and its arrow rotates, so it reads said → fix right-to-left. `؟`, `،`, `؛` are
  sentence/clause boundaries; word tokens keep U+200C. Persian LLM rules are in
  `languageGuidance.ts`.
- **Text size sample:** `sampleSession(instructionLanguage, targetLanguageId)` has a Persian
  sample; the preview now waits for `settingsReady`, so it reflects the studied language.
- **Onboarding:** `/welcome/` disables the on-device voice card for cloud-only languages and forces
  `sttMode: 'cloud'` when applying the coach choice.
- **Docs:** `docs/architecture/languages.md`, `supported-languages.md` (new Persian section and RTL
  notes), README language table, a decisions entry. `docs/planning/ideas.md` moved the PWA and
  Persian to `archive/ideas.md` under 2026-11-07; the local-model follow-up stays active.
- **Verified:** `bun run check` 0/0, production build; Playwright: Persian persists across reload,
  all three Processing rows show "Cloud only for this language…" with Cloud active and Local
  disabled, Practice has no install gate and names Persian, the Text size sample renders `dir=rtl`
  with the Persian font for transcript/question/vocab/inline marks, the Feedback correction line is
  RTL with a flipped arrow, no horizontal overflow at 390 px, no page errors.
- **Not verified:** a live Groq/LLM/ElevenLabs run in Persian, a real iPhone/Safari, model quality
  for Persian, and Persian fonts on a device without Noto Naskh (the stack falls back to Tahoma).

**Global interface scale (2026-11-07, branch `fix/dark-mode-visual-depth`, uncommitted):** Settings
→ Learning → **Interface scale** resizes the whole app from 80% to 150% in 5% steps, separate from
the existing per-part Text size settings. It is not deployed yet; the live Worker still has the
previous build.
- **Store:** `src/lib/stores/zoom.svelte.ts` (`onspot.ui-zoom.v1`, device-local, snapped 80–150 by
  5%, applied at module load; 100% removes the key). `app.html` also applies the remembered value
  before first paint, so there is no flash.
- **Mechanism:** `zoom` on `:root` plus `--ui-vw: calc(100vw / var(--ui-zoom))` and
  `--ui-vh: calc(100dvh / var(--ui-zoom))`. `html`/`main` use `--ui-vh`; `main.under-window-bar`
  subtracts the window bar after the division so the zoomed Tauri frame still fits. The page and
  key paper sizes use the divided viewport helpers.
- **Fixed overlays:** replaced `100vw`/`100dvh` with `--ui-vw`/`--ui-vh` in `PwaUpdate`,
  `WordGloss`, `VoicePreview`, `VoicePicker`, `LanguagePicker`, `PermissionsPrompt`,
  `SyncConflictDialog`, `RestoreDatabaseButton` and `TextSizeEditor`. The install card is capped at
  `--ui-vh - 84px` with a scrolling body so 150% on a phone cannot push it off the top.
- **Control:** `ZoomSettings.svelte` uses NeoRange (5% steps), zoom-out/zoom-in keys, a live
  percentage and Reset; on phones the track takes its own row. Slider handle is exposed as a named
  slider for assistive technology. Settings hash `#interface-scale`/`#zoom` opens the Learning tab.
- **Verified:** `bun run check` 0/0, build, SPDX; Playwright desktop 80/100/125/150 (main and
  document exactly the viewport, no horizontal scroll), iPhone 100/125/150 (main/header fit,
  install card capped, Settings slider full width), dark 125; plus/minus, arrow key and reset update
  the root and localStorage; text-size editor and practice screen fit at 150. No page errors.
- **Not verified:** real iOS Safari/WebKit, Firefox, Android WebView, the Tauri window bar at
  150%, slider dragging while the layout resizes, every dialog at 150%, and a deployed live build.

**iOS PWA live (2026-11-06, branch `fix/dark-mode-visual-depth`, uncommitted):** the installable
web app is deployed at **https://onspot.khizardevelops.workers.dev** and has not been run on an
Apple device. The user has no iPhone/iPad; a macOS virtual machine on an external drive is the
only Apple hardware available.
- **Host:** Cloudflare **Workers static assets**, not legacy Pages. `cf deploy` cannot build
  SvelteKit, so `scripts/cf-deploy.sh` builds, assembles a Build Output Specification, drops the
  Pages-only `_redirects` and the 26.5 MiB WebGPU ORT binary, and runs `cf deploy --prebuilt`.
  `.github/workflows/cloudflare.yml` runs the same script; the empty legacy Pages project
  `onspot-4k1.pages.dev` was created while probing and is unused. `wrangler.toml` and
  `static/_redirects` were removed because the Worker uses
  `notFoundHandling: single-page-application`; `static/_headers` is live and supplies COOP
  `same-origin-allow-popups` + COEP `credentialless`, so production is **not** cross-origin
  isolated and local WASM is single-threaded. Switching to `same-origin` needs a live Drive test.
- **Installable app:** `static/manifest.webmanifest` (root-relative id/start/scope, 192/512/
  maskable icons), `src/app.html` (manifest, 180 px apple-touch-icon, iOS meta, 28 launch images,
  theme-color light/dark, pre-paint status-bar style), `scripts/pwa-assets.sh` (generates icons and
  portrait/landscape splash from `src-tauri/icons/ios/AppIcon-512@2x.png` for 14 current devices).
- **Service worker:** `src/service-worker/index.ts` with SvelteKit 3's `$app/service-worker`,
  `$app/manifest` and `$app/env` (the old `$service-worker` module is gone). It registers only in
  production web builds via `src/lib/platform/pwa.ts` (`resolve('/')`, not `import.meta.env`
  `BASE_URL`, which is `./` and broke deep links; reuses an existing registration and uses an
  absolute script/scope URL). It precaches the small shell, excludes
  `piper-wasm`, launch images, sample audio, MP3s and ORT, caches each WASM runtime on first use
  (SQLite is confirmed), replaces any host-rewritten relative `<base>` with the app root in the
  cached shell, and never caches cross-origin API/model traffic. The SQLite worker reads the
  cached WASM itself and passes it as `wasmBinary`, because a dedicated worker's XHR is not
  reliably handed to the service worker offline; the database now opens offline in a single tab.
- **Updates:** the worker never calls `skipWaiting` on its own. `PwaUpdate.svelte` shows a fixed
  "A new version of onspot is ready" card with Later/Reload; Reload posts `SKIP_WAITING`, waits for
  `controllerchange`, then reloads. First install does not prompt.
- **Install guide:** `PwaInstallPrompt.svelte` appears only on an Apple touch browser tab, not on
  `/welcome/` or `/settings`; dismissible, with the localStorage flag. Settings → Learning →
  **iPhone and iPad** (`IosInstallSection.svelte`) keeps the steps permanently and shows Installed
  when `navigator.standalone`/display-mode says so. Copy names Safari/Chrome/Firefox/Edge, explains
  storage clearing and export/restore, and recommends cloud speech as lighter while leaving local
  STT/voice downloads available (the user's explicit choice). `notificationsSupported()` returns
  false on Apple touch devices, so Reminder Settings offers only the in-app nudge and never asks
  for a system permission it cannot deliver.
- **Status bar and safe area:** a pre-paint script sets `data-theme` and
  `apple-mobile-web-app-status-bar-style` from the remembered theme (dark →
  `black-translucent`, light → `default`); `applyTheme` keeps the meta in sync. `main.app-page`
  now applies `padding-top: env(safe-area-inset-top)` at every width, not only phones.
- **Verified:** `bun run check` 0/0, `bun run build`, `bunx tsc -p src/service-worker --noEmit`,
  `bun run spdx:check` (230); `scripts/cf-deploy.sh` dry-run; live HTTP root/`/history/` both 200,
  manifest `application/manifest+json`, service worker `text/javascript` with `no-cache`, live
  `_headers` (COOP/COEP/nosniff/referrer) applied. Playwright live: manifest/28 launch links,
  service-worker activation, 133 shell entries, SQLite WASM cached, offline `History · onspot`
  with no wasm/SQLite errors, iPhone 14 install card visible. Earlier local checks covered update
  banner + Reload, dark card/settings, iPhone SE and iPad Pro.
- **Not verified:** real iPhone/iPad or Safari/WebKit, Google Drive popup in an installed app
  (the build has no `VITE_GOOGLE_CLIENT_ID_WEB`), WebDAV CORS, local Piper/Whisper on device,
  downloads in the background, the silent switch, actual iOS launch images/status-bar appearance,
  and local WebGPU (its 26.5 MiB ORT binary is omitted from the Worker). Vite preview dies when a
  rebuild replaces `.svelte-kit/output`, so the update test used a small static server; do not
  treat that as a product bug.

**First-run onboarding + mode glare (2026-11-06, branch `fix/dark-mode-visual-depth`,
uncommitted):** the two active product/UI ideas from `docs/planning/ideas.md` are now shipped and
archived.
- **`/welcome/` setup guide** (`routes/welcome/+page.svelte`): three steps. Coach key = Groq
  (free, recommended), DeepSeek, ChatGPT/OpenAI, or a Claude/OpenAI-compatible gateway; links to
  each key page, endpoint/model fields for compatible options, and a Groq-for-speech-to-text
  checkbox. `Test key` builds a temporary endpoint and calls `testConnection` before saving, so a
  failed key is never written; `Skip the check` applies without a live call. Voice step = on-device
  Piper vs ElevenLabs, with the ElevenLabs key shown only for cloud and the honest note that cloud
  TTS sounds better. Summary shows the final coach, speech, voice and language, plus a Settings link
  for the one-time local download.
- **First-run state** (`lib/onboarding.ts`, `onspot.onboarding.v1`): `done` or `skipped`. The root
  layout redirects after settings + Practice when the flag is null and `llmConfigured` is false. The
  guide's top action marks skipped only if it was never completed. Settings → Learning →
  **Setup guide** (`settings/SetupSection.svelte`) reopens it; Practice's LLM gate now points to
  `/welcome/`. The guide has its own minimal bar, paper/card styling, and works light/dark/390 px.
- **Mode-coloured glare** (`PracticeScreen.svelte`): `data-glare` follows the live practice mode —
  `casual` (brand + brand-2 + brand-3, blue-green) or `exam` (error + destructive, red). The switch
  is only available in a draft, so it changes the glare immediately; once a session has takes the
  mode is locked. Three large soft blobs sit low where the page shows beneath the card and drift on
  transform-only animations (38s/46s/52s, out of phase, `will-change: transform`), stopped by
  `prefers-reduced-motion`. Exam strength is boosted (22/18/16%) over casual (14/12/10%) to correct
  the red reading dimmer than cyan. `--glare-one/two/three/soft` and their strength vars drive the
  blobs and the stage's top-left wash; the old "accent outside a session" state is superseded.
- **Verified:** `bun run check` 0/0, `bun run build`, `bun run spdx:check` (224). Playwright
  onboarding/glare suite 29/29: first-run redirect, provider cards, key input, conditional
  ElevenLabs key, summary, completion flag, install gate, live mode-switch glare, boosted exam
  strength, drift animation and reduced-motion stop, seeded casual/exam sessions, Settings reopen,
  and no repeat redirect. Light, dark and phone screenshots. Existing tests keep a
  seeded Groq key, so `llmConfigured` bypasses the guide.
- **Not verified:** live key tests per provider, a real ElevenLabs key, and the guide on real
  phone/desktop WebKit.

**Dark-mode depth and translation-note header (2026-11-06, branch `fix/dark-mode-visual-depth`,
uncommitted):** the light theme was the reference; dark mode looked like one fogged surface because
the page texture rendered around `#2c2823` (its shadow colour lifted it) and every card, sheet and
control sat within two or three lightness steps once the black shadows disappeared.
- **Dark surface ladder** (`src/app.css`): page `#12110f`, sheet/card `#24211d`, inset `#1a1815`,
  raised key `#332e27`, key hover `#3e3830`, well `#0d0c0b`, border `#3d372f`, input `#4a433a`.
  Text lifted to `#f1ece2`, muted `#b6ad9f`, faint `#a29a8d`. `--sheet-frost` is 90% card, so the
  blurred paper cannot flatten the sheet towards the page. `--shade-light` 0.20 and
  `--glass-shade-light` 0.18 add a subtle white catchlight to raised keys and wells.
- **Dark paper texture** (`routes/+layout.svelte`): `PAGE.dark` is now `#12110f / #141210 / #26231f`
  (was `#151412 / #171613 / #3d3830`), so the rendered page lands near `#1b1815`; the key paper's
  dark shadow is `#211d18`. The page is no longer brighter than the cards.
- **Cards and panels:** glass cards get a lit top border in dark (`#fff5e1` at 0.16); attempt cards
  use `#2b2721` with a 0.13 hairline and a 0.10 top highlight; the Feedback notebook is `#24211d`
  with lighter correction stock, a 0.14 hairline and a 0.10 paper-top light; the header's dark
  bottom/top seams are `#fff5e1` at 0.07/0.04.
- **Translation note** (`AttemptCard.svelte`), restyled from the user's sticky-note reference:
  pastel paper, washi tape, folded corner and a slight tilt; a dashed tool header; the active
  variant as a dark ink tab; the translation in regular-weight Courier Prime (the 400 face is now
  imported); handwritten blue wavy toggles. The close X leads the header, so "Each word" is the
  rightmost control for a Word-for-word note. Word pairs are a wrapping row joined by one clean
  1.5px connector that fades at both ends (the dashed line with dots was removed as it looked
  corrupted at small sizes).
- **Translation variants page** (`AttemptCard.svelte`): when the idiomatic translation has
  alternatives, all renderings are pages — page 1 is the primary translation, pages 2+ are the
  alternatives, shown one at a time with a compact `‹ 1 / 4 ›` pager in the note header's right
  edge. The default is page 1; the pager resets on a view change or regeneration, wraps at both
  ends, and the note height stays constant. Alternatives after the first carry a small "or"; a single rendering has no pager.
  Controls are 24px on desktop and the 36px touch floor on coarse pointers. The translation line is
  `aria-live="polite"`.
- **Verified:** `bun run check` 0/0, `bun run build`, `bun run spdx:check` (221). Playwright:
  feature suite 18/18, phone word-list suite, translation-header phone check (closed and open, tag
  and toggle on one line, text below, no overflow), and the variant-pages suite 10/10 (pager in the
  header, default 1/4 = primary, next 2/4 and 3/4, previous returns, no height change, phone fits). Seeded light/dark
  screenshots for Practice, History, Insights, Settings, the translation note and the pager. Key
  dark contrast pairs: foreground/card 13.6:1, muted/card 7.2:1, faint/card 5.8:1, brand/card
  6.2:1, error 6.0:1, warn 8.3:1, good 7.4:1.
- **Not verified:** a real phone/desktop WebKit render, a full-page automated contrast scan, and
  reduced-motion/screenshot parity on hardware.

**Planning ideas shipped (2026-11-06, uncommitted):** five items from `docs/planning/ideas.md`
landed, now archived:
- Settings → Learning gained **What onspot can and cannot improve**
  (`settings/WhatOnspotDoes.svelte`): helps with spontaneous speaking, grammar, vocabulary and
  register; does not judge accent, score pronunciation or certify exams.
- **Export a session transcript** as Markdown from History's row action or Practice's session menu
  (`utils/sessionTranscript.ts`): title/date/mode, each take's prompt, both texts, explanation
  (tags stripped), follow-up, stored translation variants and corrections. Desktop uses the save
  dialog, the browser a download.
- **Download notifications** (`stores/languageData.ts`, `platform/notifications.ts`): a 6 s toast
  on success ("…ready. You can practise offline now.") and on failure; the same message goes to a
  system notification when the app is in the background and permission was already granted. The
  existing global progress bar is unchanged.
- **Practice reminders** (`stores/reminders.ts`, `settings/ReminderSettings.svelte`): off by
  default; Frequent ≈ daily, Infrequent ≈ three days; a completed take or **Not now** restarts the
  clock. Checked on launch, on return to view and every 5 minutes; a best-effort system
  notification fires once per due period while the app is hidden. In-app banner in Practice's
  notice strip with Start speaking / dismiss.
- **Word-for-word breakdown as horizontal pairs** (`AttemptCard.svelte`): each pair is its own
  column, source word above a short rule and its translation below, reading left to right. The row
  wraps when a take has more or longer words.
- Settings has new fields `practiceReminders` (boolean) and `reminderFrequency`
  (`frequent` | `infrequent`); no DB migration (settings are key/value, defaults fill gaps).
- Verified: `bun run check` 0/0, `bun run build`, `bun run spdx:check` (221). Playwright 18/18 on
  the :5173 dev server with a fresh profile: guide + reminder settings render, reminders become due
  after a seeded 3-day gap, the banner appears and can be put off, word columns read left to right
  with each pair stacked source/rule/translation, and a real History export downloaded a `.md`
  containing both texts, corrections, translations and no explanation tags. The word list was also
  checked at 390 px: all five pairs fit in one row, each source sits above its rule and translation,
  and neither the page nor the stage overflows horizontally. Not verified: a real 363 MB language
  download's completion toast/system notification, a real device notification, and the Tauri
  save-dialog path.

**Launch prep / README (2026-11-03, uncommitted):** `README.md` now leads with the speaking hook
and a Download CTA, separates ready-to-use downloads from build-from-source, states French-first
honestly, and corrects the "up to five minutes" claim (`MAX_RECORDING_SEC` is 60). Every README
image is now a Markdown image with an absolute raw GitHub URL (the title uses
`src-tauri/icons/64x64.png`), so previews no longer show raw `<img>` tags or broken relative
paths. The author's original tagline is restored. An `[!IMPORTANT]` API-key banner now sits above
the hero screenshot, with a two-minute Groq walkthrough and optional ElevenLabs steps; the
download and first-run sections repeat the requirement. Contributor scaffolding is now present
locally: `CONTRIBUTING.md`, `CODE_OF_CONDUCT.md`,
`SECURITY.md`, issue templates, PR template and `docs/releases/v0.2.3.md`. All new docs use British
English. Still needed on GitHub: description fix (keep "inturn", fix "langugae"), topics,
Discussions and labels. (Release notes for v0.2.0–v0.2.3 were published 2026-11-06; the files are
committed and pushed.) The launch
verdict was a soft launch to French/privacy niches first; see `last-session.md`.

**120 fps pass on the phone (2026-11-02, committed 37d2c0d; user: "no less than 120 fps … the whole app,
on all platforms"):** measured on the user's Galaxy S24 FE (Android 17, 120 Hz) with a debuggable
build (`scripts/android.sh build --apk --debug --target aarch64`, installs as
`app.onspot.desktop.debug`), Playwright `connectOverCDP` through `adb forward tcp:9333
localabstract:webview_devtools_remote_<pid>`, real touch via `adb shell input swipe`, and traces
counting `Display::DrawAndSwap` (frames shown), `RasterTask` and `Paint`. Takes for it: a backup
exported from the :5173 test profile (`long-takes.sqlite`) restored through Settings → Data
(DataTransfer into the hidden file input). Scripts: session scratchpad `device/` (audit.mjs,
experiment.mjs, inject.mjs, restore.mjs, cdp.mjs). Causes found and fixed:
- Inline SVG `feTurbulence` backgrounds re-rendered on every frame their surface moved (sheet drag
  33–37 fps, 1,400 raster tasks per drag). The two all-over grains (Feedback panel `--grain`,
  timeline paper) measured under 1 grey level on their papers and were dropped; the tape and
  bookmark textures are WebP tiles now (`src/lib/textures/`, rendered by `scripts/textures.sh` from
  their SVG sources with resvg, 2x). No `data:image/svg+xml` noise is left in `src/`.
- `background-attachment: fixed` (`.paper-surface` on main/AppHeader/WindowBar, neo keys and wells,
  `.paper-grain`) repainted the page on every scroll frame (Settings 500+ raster tasks per fling).
  Paper surfaces are transparent now (the layout's fixed `.paper-page` shows through); keys and
  wells draw `--paper-key` at `--paper-key-size: 100vw 100vh`, attached normally.
- The phone shade fades with swipes: `will-change: opacity`. The phone Feedback sheet stays laid out
  below the screen when closed (`translate: 0 calc(100% + 24px)`, `will-change: translate`), slid
  by a transition; from `display: none` its first frame stalled 70–110 ms.
- `will-change: translate` (what SheetMover sets) measured best: 120 fps, 24 ms GPU per drag.
Results (before → after the textures; sheet/bg-fixed changes measured by injection): sheet slow drag
37 → 119 fps, swipe dismiss 69 → 120, pull-up 62 → 116–119, Settings fling 111 (6 missed) → 120
(0 missed, 0 repaints), takes and Feedback list ~120 before and after. Menu opening was 83–93 fps
(neo keys and the bar repainting under it); the neo-snappy merge below and the bar's transparency
address it; not re-measured on the phone yet (phone disconnected; final debug build pending).
Desktop engines (WebView2, WebKitGTK, WKWebView) not measured; the causes are engine-independent.
Merged build on the phone: takes slow scroll, Feedback list, sheet drag/dismiss, timeline swipe,
Settings scroll all 119–120 fps with 0–2 late frames; pull-up 115–118. Remaining "gaps" were idle,
not work (no thread busy): the menu's first frame after a tap (~22 ms, then steady 7–8 ms frames),
and the "takes fling", which scrolls inside the long card (`.stack-card-body`, not the stage): scroll
events every ~8 ms in steady 17–22 px steps until the card's end, then Android's edge stretch, where
the 35/75 ms present gaps are (nothing scrolls). Separately, `AttemptStream` now settles the stack
on `scrollend` where the engine reports it (Chromium, Android WebView, WebView2), its 120 ms
no-scroll timer only as a fallback; checked on :5173 (a 200 px nudge was gliding by 120 ms, locked
on a card by ~290 ms). The audit's "missed" count includes idle gaps: read them with `gaps.py` or
`fling-log.mjs` (session scratchpad `device/`) before calling them jank. The display is adaptive
(60 Hz idle, 120 Hz in motion); 120 Hz is the ceiling on this phone.

**Merged from helper worktrees (2026-11-02, committed 37d2c0d):** `textsize-v2` (2476ca3: Settings → Text
size is a live preview card, real AttemptCard with a `preview` prop, sizes per layout × take length,
store `onspot.text-size.v2` migrating the old key; 41 checks) and `neo-snappy` (4af1e6e: neo
transitions limited to opacity/transforms, motion tokens in app.css and neo.ts, instant press under a
finger via `gestures/pressFeedback.ts`, no sticky hover/focus look on touch, so the bar's Feedback key
no longer looks pressed after its sheet is swiped away; dialogs 300 → 160 ms). Merged with `git
merge-file` per file (base ddafa30); worktrees and branches removed.

**Text size live preview (2026-11-02, committed 37d2c0d; helper branch `textsize-canvas` 835bd77,
merged with `git merge-file` per file onto the main tree; user: "a dummy canvas which is an exact
replica as if the user is doing a session … i dont like … all the cards … in a tight box"):**
Settings → Text size is one line, "Open live preview", the sizes not at 100% and two resets. The
preview (`/settings/text-size/`) is the real Practice screen: Practice's body is now
`components/PracticeScreen.svelte` (`routes/+page.svelte` only renders it) taking a session through
`stores/practiceSession.ts` (the learner's, or `textSize/sampleSession.ts` with `live: false`, which
turns off recording, playback, providers and the database); AttemptStream, AttemptCard and
FeedbackPanel read it from context; AppHeader has `preview`. Tap a part → ring + floating control
(`textSize/TextSizeEditor.svelte`: part menu, A− % A+, reset, Done), per layout × take length, live
and app-wide; Done/Back/Escape behave. Helper's checks 122/122 on its server (layout matched a real
seeded Practice page to the pixel; DB counts unchanged). The bookmark textures' relative paths were
corrected for the move. Not on a phone yet.

**Insights rows ran off the right edge on phones (user, on the debug copy):** the pattern columns'
grid had no column definition below `sm`, so its one implicit `auto` column grew to the longest
one-line (`truncate`) pattern title (414 px in a 384 px window on the long test takes), pushing every
row's count and chevron and the section header off screen. `grid-cols-1` (minmax(0, 1fr)) fixes it;
checked at 360/390/700/1280 px on :5173 (no element past the edge, titles truncate) and on the phone
by injecting the same rule. Existing bug, shown by longer titles; the user's release data is short.

**Selects (user: language of instruction list "too big … clips … under some component"):**
`quickSelect` (neo.ts) renders the list as a portal with `height: { max: 'min(320px, 50dvh)' }`
(neo's own prop; a floating-ui size middleware was overridden by neo's inline max-height), and
`SettingSelect` closes the list on a pick (neo kept it open while focus was on the option) and
returns focus to the field. Checked at 390 and 1280 px: 320 px, scrolls, on top, closes on pick.

**Word meanings shifted by one (user: "à : university", "suis : in"):** meanings were a plain list
matched by position; one word skipped by the model moved every later meaning. The prompt asks for
`{"glosses": {"1": …}}` and `alignedGlosses` places them by number (a list only if its length is
exact). Saved meanings move to a new key (`glossKey` prefix `numbered:`), so old, possibly shifted
ones are fetched again. Real Groq calls (gpt-oss-120b and 20b) on two takes: every word aligned.

**APK icon cause (2026-11-02):** the phone uses a Samsung Theme Park icon theme
(`current_sec_appicon_theme_package=com.samsung.android.themedesigner_2026-10-08…`), which drew and
kept its own icon for `app.onspot.desktop` from the first install (Tauri's default icon). Settings →
App info shows it too; new versionCodes and reinstalls don't change it. The APK is right (every
density checked). Fix is on the device (re-apply/refresh the icon theme or switch icons to
default); not changed without the user.

**Phone bar, pull-up, stats pin, smooth sheet drag, one speed button, text sizes, pop-up under
covers (2026-11-02, committed 37d2c0d; the user's list after 0.2.2):**
- Phone bar in two rows (`AppHeader`: with `below`, the navigation menu starts the second row, so
  row 1 is the heading alone). Practice: the prompt full width on top; menu, New prompt, Takes,
  Feedback, Session and the main action (`mainAction` snippet; record/stop/setup/cancel) last.
  Desktop unchanged (`desktopActions`).
- Swipe up on the bar pulls Feedback up with the finger (`gestures/swipeToOpen.ts`, mirror of
  SwipeToDismiss; `onPullStart` sets `coachOpen` + `flushSync()` so the sheet is measured and
  placed at `100%` before it paints; `.pulled-open` turns off the sheet's rise and the scrim's
  fade-in). Starting on a button does not press it; sideways does nothing.
- Slow-drag flicker: the sheet waited 10 px then jumped (now moves from where the drag began);
  the browser's own scroll threshold (~8 px) beat ours (10 px), so a slow drag scrolled/stretched
  the list too (now every move heading out is cancelled from the first one, and the sheet's list
  has `overscroll-behavior: none` below 1024 px); every move repainted the textured sheet (now
  `will-change: translate` while moving, placed once per frame). Shared by both swipes in
  `gestures/sheetMotion.ts` (`SheetMover`, settle constants). Headless can't show the device's
  rendering; not yet checked on a phone.
- Session stats: a tap elsewhere in the panel puts them away (`onclickcapture`; on the cards it
  only does that, toolbar controls still act). Pin button in the stats header
  (`stores/statsPin.svelte.ts`, localStorage `onspot.feedback.statsPinned`): pinned = docked under
  the list (position relative), open from the start, kept open by taps elsewhere.
- Playback speed (by a parallel agent): `PlaybackSpeed.svelte`, one button showing the speed with
  three ticks; tap cycles 0.75 → 1 → 1.25, arrows/wheel step without wrapping, number rolls.
- Text size per section (parallel agent): Settings → Learning → Text size
  (`settings/TextSizeSettings.svelte`, `stores/textSize.svelte.ts`, localStorage
  `onspot.text-size`, per device like the theme): Prompt, You said, Did you mean to say?,
  Explanation, Translation, Feedback; 85–160 %; `--text-scale-<id>` on :root, used as
  `calc(size * var(--text-scale-x, 1))`; AttemptCard's peek heights read `textScaleOf`.
- Word pop-up stayed over a buried card (parallel agent): it was a held selection's label;
  floating-ui `hide` only sees clipping, and a buried card is covered, not clipped. `WordGloss`
  now hides while `elementFromPoint` at the anchor's first line is not the anchor (inert pile
  cards never hit) and places again in the next frame (the stack poses cards a frame after the
  scroll). Selection anchors carry their line boxes (`rangeAnchor`).
- Verified on :5173 with everything merged (CDP touch at 390 px, desktop 1280 px, light/dark):
  bar/pull-up/drag/stats 32/32, the earlier gesture suite 34/34, speed button 36/36, text size
  25/25, pop-up repro 25/25 and selection behaviours 11/11; `bun run check` 0 errors; SPDX ok.
  Test gotcha: on the user's long-running :5173 server, hot-reloaded modules carry `?t=` URLs, so
  a script's `import('/src/lib/…')` gets a second, empty instance (empty stores; a second DB that
  reports "already open in another tab"); import the URL from
  `performance.getEntriesByType('resource')` instead.
- Noticed, unchanged: on phones a tap on the faded last line of a folded "You said" excerpt does
  not put a held selection away (same before).

**Release v0.2.2 (2026-11-02):** `93518c8 Release 0.2.2`; `main` fast-forwarded to it and both
branches pushed with the tag. A test run on the feature branch first (Desktop release 41363245612,
all 9 jobs; Android 41363248479) and its Windows artifacts checked: the setup.exe's NSIS
header/sidebar BMPs, the MSI's WiX banner/dialog and product icon are byte-identical to the repo's,
the exe's 256 px icon is icon.ico's. Then Desktop release 41383490174, Android (tag 41383490173,
main 41383490333) and Pages 41383490350 all green; the release has all 15 files (x64 + arm64 exe/
msi, x64/aarch64 dmg, amd64/arm64 deb, x86_64/aarch64 rpm, AppImage, flatpak, and
`onspot-0.2.2-93518c8-arm64.apk`, versionCode 10017).
**APK icon (user, after installing: "still doesn't have the app icon"):** the released APK is right:
aapt2 shows `mipmap-anydpi-v26/ic_launcher.xml` = background `#151412`, foreground and monochrome
mipmaps, and their PNGs are pixel-identical to the repo's (legacy ic_launcher too). Not seen on the
device (no adb connection). Likely device-side: Android 13+ themed icons on (the launcher then
draws the monochrome mark tinted, new in 0.2.2), a launcher icon cache, or an older debug build
(`app.onspot.desktop.debug`, Tauri's default icon) beside the release app. Waiting on a screenshot.
**Branches (2026-11-03):** GitHub has only `main` (user: "the github page should only have one main
branch"); `feature/language-delivery-mode` was identical to main and is deleted locally and on
GitHub. Work happens on `main`. The four older local branches (`feature/byoc-sync`,
`feature/native-speech`, `migration`, `spike/whisper-webgpu`) were never on GitHub and are all
contained in main; still local.

**Installers branded (2026-11-02, committed a1900cf, released in 0.2.2; user: "make sure all of
these installers use the app icon and brand assets"):** v0.2.1's setup .exe still had NSIS's own icon and blue sidebar, the
MSI WiX's stock images, the DMG a plain window, the .deb/.rpm/AppImage menu entry the old
"Learn to speak French… desktop-first" comment (Cargo description), and the Flatpak metainfo the
old teal brand colours. Now: `scripts/brand-assets.sh` renders everything from `brand-assets/`
(tauri icon; Android adaptive foreground = the mark alone at m = 2.5 dp inside the 66 dp safe
circle, plus a monochrome themed-icon layer; installer images `src-tauri/icons/installer/` from
`brand-assets/installer/*.svg`). tauri.conf.json: NSIS installer/uninstaller icon = icon.ico,
header/sidebar BMPs; WiX banner/dialog BMPs; DMG background + positions; shortDescription,
longDescription, homepage; bundle.icon starts with the 512 px icon.png (Tauri takes the first PNG
as the Linux window icon, which was 32 px) and adds 64x64. Flatpak installs 32–512 px + the
scalable SVG; metainfo branding Light #FFC24D / #714D1D. Verified locally: config passes Tauri's
schema; a real `tauri build --bundles deb` has 32/64/128/256/512 icons, the new Comment,
Description and Homepage; the Flatpak build commands run against it; appstreamcli and
desktop-file-validate pass; aapt2 compiles and links the adaptive icon (minSdk 24). NSIS/WiX
verified in the built installers (see Release v0.2.2); the DMG window and the icon on a phone not.
**APK on releases:** Android signing secrets set 2026-11-02 (see below).

**Phone gestures and Back (2026-11-02, committed a44b657, released in 0.2.2; user: Feedback sheet "collapsable via swiping
it down", "supports all of these touch swips and mobile gestures", "the setting page and other page
also needs a back button"):** touch-only gesture classes in `src/lib/gestures/` (touch events,
following `TouchWordSelection`; no library: neo's NeoDrawer handles only its dialog with handle
drags, and a pull-down from a list at its top needs the first touchmove cancelled).
`SwipeToDismiss`: Feedback sheet below 1024 px (grip, drag from the toolbar or from the list at
scrollTop 0, closes past 30% or a 0.4 px/ms flick, shade fades), the stats sheet (down) and the
timeline paper (right). `SwipeBetweenTabs`: Feedback severity filters and the Settings tabs
(passive; ≥56 px, 2:1 sideways, ≤600 ms; skips inputs, sliders, sideways scrollers and
`[data-swipe-ignore]`). Back: `navigation/back.svelte.ts` counts onspot pages behind via
`afterNavigate` (a reload restarts at 0). The AppHeader Back key on every page but Practice, and
Android Back, both close the topmost `closeOnBack` entry (`closeTopmost()` skips closed ones), then
go back in history, or go to Practice with `replaceState` when nothing is behind. Insights' open
pattern and the stats sheet close on Back. Left out on purpose: swipe on centred dialogs/menus
(Back closes them), swiping between main sections (clashes with Android's edge Back), swipe actions
on History rows (accidental deletes); dev pages have no shared header. Verified with Playwright and
CDP touch, 34/34, on the worktree's server and again on :5173 after merging; `bun run check` 0
errors. Real Android device not yet checked.

**Every installer for x64 and ARM64 (2026-11-01, feature branch 94f072e..5b1ca79, not on main):**
release.yml builds `windows` + `windows-arm` (.exe/.msi; ARM cross-built on windows-latest),
`macos` (Apple Silicon) + `macos-intel` (macos-15-intel), `linux` + `linux-arm` (ubuntu-22.04-arm:
.deb/.rpm/.AppImage with the AppImage checks; the Arch start is x64 only), and a Flatpak matrix
(x86_64 on ubuntu-latest, aarch64 on ubuntu-24.04-arm). Windows ARM C toolchain: ggml refuses MSVC
on ARM, and the VS generator rejected ClangCL (cmake crate adds -T host=x64), so it uses
msvc-dev-cmd amd64_arm64 + `CC/CXX_aarch64_pc_windows_msvc=clang-cl`, `CMAKE_GENERATOR=Ninja`,
`CMAKE_SYSTEM_NAME/PROCESSOR`, and `CXXFLAGS_aarch64_pc_windows_msvc=/EHsc` (Ninja drops CMake's
MSVC defaults). Verified: run 41335725335 all 9 jobs green, artifacts onspot_0.2.0_{x64,arm64}
-setup.exe / _en-US.msi, _{aarch64,x64}.dmg, _{amd64,arm64}.deb, -1.{x86_64,aarch64}.rpm,
_{amd64,aarch64}.AppImage, _{x86_64,aarch64}.flatpak. Not run on real ARM/Intel hardware.

**Hear a selection (2026-11-01, uncommitted):** a selection's meaning bubble (`WordGloss`) has a
speaker button that reads the selected words aloud with `speakText` (target voice). Only the
studied-language tracks pass `speak` (`AttemptCard.meaningsOf` → `Transcript`/`CorrectedPassages`);
`MeaningLabel.words` carries the selection as written. The button keeps the selection (mouse:
`mousedown` preventDefault; touch: taps inside `.word-gloss` don't put the finger's selection
away). Verified: desktop drag-select → ElevenLabs request "allé à la plage", selection kept;
phone long-press select → "mes amis. Il" played, selection kept; light and dark.
A held selection is one unit until put away (user, 2026-11-01): hovering its words shows its meaning
(again, after the other track's label took over), other words of that text show nothing, and a
click/tap on its words keeps it and shows its meaning without playing a word
(`TranscriptMeanings.holdsWord`/`reshowSelectionAt`, `WordDragSelection` `keepsSelection`, the
touch put-away skips its words). Speaker is a 13 px icon in a 20 px button (36 px invisible tap
area on touch), so the bubble is only as wide as the meaning plus the icon. Verified desktop and
phone step by step (unit-check.mjs in the old readme-shots scratch folder).
The selection's bubble takes the pointer (`holds-pointer`) with an invisible bridge over the 6 px
gap on the side it opened, and pressing it keeps the selection (mousedown preventDefault on the
bubble), so the pointer can travel from the words to the speaker (checked in Chromium and Firefox
by a 1 px mouse walk; could not reproduce a despawn in either before the change).
Feedback bookmark, dark mode: darker kraft (`#4f412b`), faint glow/crease, icon at full opacity;
worst-spot contrast 2.7:1 → 5.8:1 (pixels at 4x, glyph edges excluded). Light unchanged.

**Automatic model choice (2026-11-01, committed 699079b):** Settings → LLM → Model defaults to
Automatic (`AUTOMATIC_MODEL = 'auto'`); `stores/llm.ts` resolves it to `automaticModels(provider,
level)` (fallbacks = the rest), `pacing.ts` picks by preference + room (`hasExpectedRoom`:
known Groq limits for the detected plan, live/ledger daily use). `groqPlanOf`/`GROQ_HOST`/
`groqKnownLimits` now live in `usage/publishedLimits.ts`. Monitor: `candidateWarnings` (only a
problem every candidate shares). "When a model is busy" and `GROQ_ROTATION_MODELS` are gone.
Verified: candidate lists and levels; choice under simulated daily spend (120B spent → 20B for
evaluations, phrases still fit 120B); migration (safeguard → auto; an explicit 120B survives
reload); one real Groq call through Automatic (120B, 102 tokens); no banner; Settings light/dark,
390 px. "Did you mean" Show/Hide changes toggle done by a parallel agent (verified light/dark,
1280/390, all four states).

**Desktop title bar + AppImage resize fix (2026-11-01, committed 30d0070):** the system title bar is off
on Windows/Linux (`decorations: false`); `components/WindowBar.svelte` (only when `currentRuntime()`
is `desktop`) is a 28 px bar of page paper with minimise/maximise-restore/close, a drag region and
double-click to maximise; `main.under-window-bar` is `100dvh - --window-bar-height`. macOS:
`src-tauri/tauri.macos.conf.json` keeps native traffic lights (overlay, hidden title; the bar pads
72 px). Window permissions added to `capabilities/default.json`. `src-tauri/src/display_backend.rs`
runs the AppImage on X11. Verified on KDE Plasma 6 (debug build against the dev server): native
Wayland and the AppImage/X11 path both maximise and restore with the page filling the window;
close-up of the bar in dark mode. Not verified: button clicks, drag and edge resize by real input
(KDE's Remote Control prompt blocked xdotool), light mode on the desktop, Windows, macOS.

**Release v0.2.0 (2026-11-01):** tag pushed; Desktop release (Windows .exe/.msi, macOS .dmg,
Linux .AppImage/.deb/.rpm, Flatpak), Android (tag and main) and Pages all green. The APK was not
on the release then: android.yml only publishes a signed APK and the repo had no signing secrets.
**Signing secrets set (2026-11-02, user's choice):** `ANDROID_KEYSTORE_BASE64`/`_KEY_ALIAS`/
`_KEY_PASSWORD` from the local keystore; the v0.2.1 Android run was re-run and published
`onspot-0.2.1-12d6176-arm64.apk` (43 MB), signer CN=onspot SHA-256 9556…5cbf = the local key, so
it installs over the existing app. Every `v*` tag now publishes the signed APK. iOS
skipped (user's choice; no Apple signing). The Flatpak installs fine; Bazaar's UI hung after a
successful install (its own bug), Discover started a redundant second install.

**Brand v2 (2026-11-06, uncommitted):** `brand-assets/v1/` holds every v1 asset (still the one in
use); `brand-assets/v2/` holds the tile-less monochrome redesign (white for dark mode, black for
light mode; squircle and circle outlines; plus a one-shape glyph whose ground dips around the tallest bar; every SVG is `currentColor`, finished by `source/finish_svgs.py`; see its README). v2 is applied everywhere: the in-app logo (circle, masked over the mode accent) and every platform icon (`brand-assets/v2/platform/`, rendered by `scripts/brand-assets.sh`).

**Brand (2026-11-01; files now in `brand-assets/v1/`):** logo and app icon rebuilt from the
user's AI draft (`brand-assets/ai-generated-logo.png`) on exact geometry in VectorCraft
(`brand-assets/onspot-brand.vectorcraft`; artboards App icon, Logo, Construction). Exports:
`app-icon.svg`/`app-icon-1024.png` (mark only, macOS 1024/824 grid, continuous corner r 185.4),
`logo.svg`/`logo-1024.png` (mark + monoline "on spot" wordmark on the tile), `construction.png`.
All ratios and the palette (Ink/Cream/Light/Amber/Paper, tied to app.css tokens) are in
`brand-assets/README.md`. **In use (user's choice: the macOS-grid master on every platform):**
`src-tauri/icons/` and the Android launcher icons regenerated with `tauri icon … --ios-color
'#151412'` (Ink fills the margin on Android/iOS; new: `icons/64x64.png`, `icons/ios/`, Android
`mipmap-anydpi-v26/` + `values/ic_launcher_background.xml`); favicon and `AppHeader` brand mark
(36 px, the header row's height) are `static/app-icon.svg` = `brand-assets/app-icon-tile.svg`, the icon cropped to its tile
(the user found the margined favicon too small); the Vite `favicon.svg` and the teal "o" are gone. The project README
shows `brand-assets/app-icon-tile.svg` above the title (renders on GitHub only once `brand-assets/`
is committed). The header mark
lives in the navigation group, so on phones it folds away with the navigation, as the "o" did.

**Long-take testing (2026-11-01):** visiting `/dev/long-takes/` (dev builds only) opens the
simulated session in Practice, adding it on first visit (found again by its `session-long-takes-`
id prefix, so no duplicates). It holds two simulated takes from `src/lib/dev/longTakes.json` (generated by `scripts/simulate-long-takes.py`:
3 min/436 words/10 mistakes, 5 min/697 words/12 mistakes, `{wrong|right}` marks keep transcript,
correct version and corrections consistent). Measured before the long-take work: desktop 5-min
card 2469px of content in a 791px card (explanation at 2294px), phone 4630px (6.3 screens),
"You said" and "Did you mean" each 44 lines (desktop) / 95 lines (phone) at the 15px floor.
Done since (uncommitted, 2026-11-01):
- **Cards:** one fold button per section cycles hidden → part → full ("part" = 6 lines of transcript,
  5 of explanation; only offered when the text is ≥1.4× that). "You said" starts at part; the
  explanation and "Did you mean" start full. "Did you mean" shows only the fixes in their sentence
  (`utils/correctedPassages.ts`: word diff of transcript vs correct version, clause-trimmed context,
  nearby passages merged, `[…]` between them), with a "Whole text" / "Fixes only" toggle. Words the
  correct version drops are shown struck through where they were said (`<del class="dropped-words">`
  in Transcript.svelte; was a bare caret the user found cryptic). The follow-up question has hover,
  tap and selection meanings. 5-min take: desktop content 2469 → 951px, phone 6.3 → 1.85 screens.
  Open questions for the user: keep the fold on "Did you mean"? Short takes default to fixes only?
  Fold state isn't remembered. A feedback-panel click doesn't scroll to its mark.
- **Feedback panel width:** desktop panel narrows to the narrowest width that keeps every card and
  the header laid out as at full width (`utils/narrowestWidth.ts`, binary search on min/max-width
  in one frame); today's `clamp(330px, 31vw, 440px)` is the max, 330 the min, shrinks only by ≥12px.
  The header toolbar sets a ~385px floor. Checked in Chromium only, not WebKitGTK.
- **Linux packaging:** `@tauri-apps/cli` 2.12.4 (fixes the AppImage EGL abort: tauri#15976, bundled
  libwayland 1.20), `bundleMediaFramework: true` (no audio at all without it), category Education.
  Flatpak: `packaging/flatpak/` repackages the release .deb on GNOME 51 (app id
  `app.onspot.desktop`, not Flathub-valid); new `flatpak` job in release.yml; `packaging/smoke-test.sh`
  and `packaging/appimage/check.sh` (keep mode 755). AppImage tested on Arch/Fedora/Ubuntu 22.04
  containers and here. In progress: MediaRecorder can't record WebM/Ogg with GStreamer < 1.24.9
  (AppImage, Ubuntu 22.04/24.04 .deb), so a WebCodecs Opus recording fallback in `utils/recorder.ts`.
  Build release AppImages on Ubuntu 22.04, not Arch. Test artefacts in
  `/mnt/data/not_synced/dev-cache/linux-packaging/`.
- **Hover/selection meanings:** the bubble shows meanings only (no French); the word's own meaning
  is a second line only when it differs from the expression's. Selections are always translated
  as selected (only `origin: 'selection'` phrases are reused), never with an expression gloss.

**Rate limits and long takes (2026-11-01, uncommitted):** every LLM call goes through
`adapters/llm/pacing.ts` (see decisions.md). Measured live on a free Groq key: the 3-minute take
evaluated in 2 parts (6 corrections, ~13 s); 6 translation parts paced across models. Qwen 3.8
has a free-plan OTPM of 1,000 (only in refusals), so it only takes small requests. `allam-2-7b` is
on the key but not a fit; Qwen 3.6 404s. Hover meanings: `TextGlosses.sections` records fetched
sections (absent = saved whole, covers all words); `SqlDatabaseAdapter.parseWordGlosses` keeps it.
Selections send only their sentence ±1 as context (`phraseContext`).

**UI follow-ups (2026-11-01, uncommitted):** "Fixes only" is a numbered list; the partial view is a
scroll window without a scrollbar (fades at the edges with more text); the translation note has a
✕; hover meanings close when the text scrolls (selection labels hide off-screen via floating-ui
`hide`); feedback cards are compact, one header row, no severity icons, on aged index stock per
severity (rose/straw/sage oklch, low chroma) with the take cards' paper texture and worn edges.
Dropped words show struck through in "Did you mean" (Transcript `dropped-words`).

**Recording fallback (2026-11-01, agent):** `utils/recorder.ts` records through WebCodecs Opus
(mediabunny) when MediaRecorder can't record WebM/Ogg (WebKitGTK 2.50 + GStreamer 1.20 in the
AppImage). Open question from that agent: with system WebKit 2.54 + GStreamer 1.28 (Arch, the
user's desktop app) MediaRecorder WebM takes decoded short (0.8–1.0 s of 3 s) with a container sine
source; check one real take in the desktop app, and prefer WebCodecs on WebKitGTK if it reproduces.

**On-device speech of long texts (2026-11-01, agent, uncommitted):** Piper ran a whole 700-word
text in one ONNX run (`std::bad_alloc`). Now `speech/tts/textPieces.ts` splits it (sentences;
clauses/word runs past 250 chars, 100 for Japanese; ~28 MB of WASM memory per second of speech in
one run) and `speechPieces.ts` speaks the pieces (shared with the two-voice explanation), streamed
after the first piece; stored as before. `phonemize.ts` reuses one compiled eSpeak program
(120–250 ms → 15–35 ms per call). OOM maps to "This text is too long for the on-device voice."
Fixed after (same day): `WorkerPiperAdapter` sends requests one at a time, listened ones first
(`SpeechPriority`; background holds back 1.2 s after each listened piece; tapping a clip being
prepared makes it listened via `LivePieces.markListened`/`join`), and ends the worker after 90 s
idle (WASM memory only grows; the worker's own idle release and `disposeAll` are gone).
Preparation waits for `settingsReady` (it used to start on the default on-device mode before the
learner's settings loaded) and stops at the next piece when no longer allowed (`signal`,
`isStoppedClip`). Settings chosen while loading are saved (`persistChosenWhileLoading`).
`processPcm` caps clips at -1 dBFS (`PEAK_CEILING`): the compressor-based limiter let stored
clips peak ~1.2; now ~0.85–0.88.

**Pushed 2026-11-01 (user request):** `main` = `feature/language-delivery-mode` at 73cda9e. CI all
green: GitHub Pages (build + deploy), Android APK, and a manual Desktop release run on main
(41289629260: verify, Linux incl. the AppImage checks on Ubuntu and Arch, macOS with the 10.15
minimum, Windows, Flatpak). No tag, so nothing was published; the next `v*` tag publishes all of it.

**README screenshots (2026-11-01, user request):** `docs/screenshots/` holds practice, phone (two
screens side by side, transparent gap) and History, dark and light; the old-UI French and Japanese
shots were removed. Made from real takes through the app (on-device French voice reading French with
deliberate mistakes into a fake microphone → Groq Whisper → evaluation), in a scratch profile with
ElevenLabs answered by a silent clip. Script: scratchpad `readme-shots/` (`gen-audio.mjs`,
`record.mjs`, `shoot.mjs`); desktop 1440×900 @2x downsized to 2160 px, phone 390×844 @2x,
pngquant. Regenerate them after visible UI changes.

**UI speed (2026-11-01, user request "make this app the fastest", done by an agent):** page
switches froze 0.3–0.8 s in production while the new page was built. Fixes: neo menus exist only
while open (`quickMenu.unmountOnClose`, `neo.ts`); Settings capability rows build their contents on
first open (`CapabilityRow.svelte`; the LLM row's model refresh now runs then too); the stack builds
only cards within reach (`isWithinReach` in `cardStack.ts`) and the rest one per idle moment, newest
first (`AttemptStream.svelte`), and shows the newest card without measuring (its scroll offset is
0); `PaperTimeline` tracks its size with `bind:contentRect` + scroll events instead of reading
layout, slide 220 ms; the page fade is a CSS animation (`+layout.svelte`). Desktop Feedback panel:
absolutely placed, slides by transform in 180 ms while its grid column changes in one step;
`--feedback-content-width` is a non-inheriting `@property` set only on the grid, the panel and the
bookmark (inherited, each change restyled 7,760 elements). Measured (production, click → page shown):
Chromium Settings 311 → 201 ms, Practice 347 → 210; Firefox 637 → 316, 652 → 325; Feedback toggle
drops 1–3 frames (was 4–11). Looks unchanged (≤0.04% pixels). Not measured on WebKitGTK, Android or
a real phone. Scripts/results: scratchpad `agent-perf/`.

**Released v0.1.0 (2026-11-01):** https://github.com/khizardevelops/onspot/releases/tag/v0.1.0 —
signed arm64 APK (built locally from the tag, uploaded with `gh release upload`), Linux .deb/.rpm/
.AppImage and Windows .exe/.msi from release.yml; macOS bundle job failed (not investigated). The CI
.deb binary runs on Arch with system WebKit; the AppImage aborts here with "Could not create default
EGL display: EGL_BAD_PARAMETER" (bundled Ubuntu 22.04 WebKit; known Tauri AppImage issue on rolling
distros), noted in the release. Pages live at https://khizardevelops.github.io/onspot/. Push over
SSH (`git@github.com:khizardevelops/onspot.git`): the gh token lacks the `workflow` scope, so HTTPS
pushes of workflow changes are refused. CI was broken by the gitignored model-lab vendor import
(now an `import.meta.glob`).
**Published (2026-11-01, user request):** the app builds for GitHub Pages at
`https://khizardevelops.github.io/onspot/` (`.github/workflows/pages.yml`, on push to main):
`BASE_PATH=/onspot` (vite.config.ts → SvelteKit `paths.base`, and `__BASE_PATH__` for the
phonemizer in the worker); links/`goto` use `pageHref()` (`src/lib/pages.ts`: base + trailing slash,
`trailingSlash: 'always'`); 404.html = index.html for deep links. Pages cannot send COOP/COEP, so it
is not cross-origin isolated (cloud mode unaffected; on-device models single-threaded). Verified
locally with a Pages-like server: first visit, deep link, cloud setup, a real take. Releases: tag
`v*` → release.yml (Linux .deb/.AppImage/.rpm on ubuntu-22.04, `GGML_NATIVE=OFF`; also Windows,
macOS) and android.yml (publishes only when signing secrets exist; they are set since 2026-11-02,
so a tag publishes the signed APK itself).

**Language of instruction (2026-11-01, user request):** Settings → Language → "Language of
instruction" (`settings.instructionLanguage`, default `en`; `INSTRUCTION_LANGUAGES` in
`languages/index.ts`, 21 languages, never the studied one). It replaced the per-target
`translationTarget` field: every LLM prompt gets the name via `teachingLanguages(settings)` in
practice.ts; the prompts' English worked examples get a note to answer in the chosen language.
Translation sets carry `instructionLanguage` (missing = English; `translationsCurrent` regenerates
on a change); hover meanings are keyed per language (`glossKey`: English keeps the plain hash, so
saved meanings stay). Explanation voices are keyed by instruction language (only `en` has voices);
other languages get "No on-device <X> voice yet" and cloud explanation audio. Instruction-language
text uses `dir="auto"` (Arabic/Persian/Urdu). Verified with Spanish: explanation, follow-up
translation, correction explanation, translation and hover meaning all in Spanish.
**Install fixes:** the explanation-voice row has its own Install button (the footer one only showed
while practice was blocked), the download bar names what it installs, Install skips parts already
installed, and `cachedFetch` now awaits the cache write and stores from memory when Chromium refuses
the streamed `Cache.put` ("encountered a network error", seen for Lessac every time).

**On-device explanation audio, two voices (2026-11-01, user decision):** explanations are spoken on
the device by the English voice the learner picks (Settings → Text-to-speech → "English voice";
candidates Ryan/Lessac US, Alan/Alba UK, `approval: candidate`, auditioned from hosted
`samples/speaker_0.mp3`, nothing downloaded to compare) for the English, and the selected target
voice (`settings.ttsVoice`, or the attempt's) for every tagged target-language span and the
follow-up question. `explanationSpeech.ts` splits (`parseExplanation` highlights → target voice),
runs each piece through its voice (English through the target voice's loudness chain without EQ),
trims edge silence, resamples to 48 kHz, pauses by the punctuation at each join, and feeds pieces
to `playPcmStream` (WebCodecs Opus → WebM appendOnly → MSE) as they finish; stored whole as Opus.
The worker keeps two voices resident (LRU). The English voice is its own language-data part
(`installed.explanationVoice`); practice does not wait for it. Measured in Chromium: first sound
4.5 s with both voices cold, 1.0 s warm; 15 s explanation stored as 60 KB.
**Prepared clips (on-device only):** after a take, when a card becomes active, and for the opened
session (newest first), every clip is made ahead: explanation → follow-up → correct version → what
was said → each correction's read-back; one at a time; never while the voice is not installed
(it would start a download). Play and prepare share option builders, so they hit the same stored
clip. Follow-up section centred.
A tap on an explanation that is being prepared joins it live (`LivePieces`; a tap that lands
while the preparation is still checking storage waits for it to start, `liveExplanation`). Voices are
warmed while the learner records (`warmLocalVoices`, installed voices only). During the start-up voice
check the explanation is not reported unavailable (it flickered "not installed").
Built apps, end to end (seeded take via `plugin:sql`, the app's own Install, the Explanation button):
Linux release (WebKitGTK, single-threaded WASM: Tom loads in 8.4 s, Ryan 4.6 s, Tom rtf ~0.8)
streamed, first sound 12 s cold, 0.8 s when already prepared; Android emulator streamed, first sound
13.6 s cold, Install 127 MB (64 + 63). Warm voices: 1.0 s (Chromium).
**Pending:** the learner picks the English voice by listening; then mark it `approved` in
`languages/index.ts` and record it in `docs/benchmarks/tts.md`.

**Streamed read-back + cheaper hover meanings (2026-10-31, user request):**
- Attempt tracks (`playAttemptText`, `stream: true`) stream from ElevenLabs `/stream` (opus_48000_32):
  `streamingPlayback.ts` tees the body; one copy is repackaged Ogg→WebM (Mediabunny,
  ReadableStreamSource → EncodedPacketSink → EncodedAudioPacketSource → WebM appendOnly,
  0.25 s clusters, no re-encode) into a MediaSource on the shared `<audio>` (speed/loop/seek kept;
  `durationchange` updates the length when the stream ends); the other copy is collected whole and
  stored even if playback stops or switches (credits are spent at request time). Pending entry stays
  until stored, so a second request waits for the file. Falls back to whole-file where MSE lacks
  WebM Opus. Measured: first sound 365 ms vs 1.7 s for the whole clip (stand-in server); the real
  `/stream` sent its first Ogg chunk at 1.1 s.
- Hover meanings: fetched only after the pointer rests 300 ms (a sweep costs nothing); per text
  (`ensureWordGlosses(attemptId, text)`), not both texts at once; a selection is translated
  directly (waits only for a word-meaning request already in flight), and selections survive the
  later word-meaning save (`hasWordMeanings` = words fetched, not just selections). Verified with
  mocked LLM replies.
- Tested in the built apps: Linux release (WebKitGTK 2.54: MSE WebM Opus yes, records WebM Opus,
  stand-in first sound 0.3–0.9 s, real ElevenLabs 1.1 s, stopped stream still stored) and the
  Android 16 emulator debug APK (WebView Chrome 133: same support; stand-in 0.9 s, real 1.8 s;
  the first run after install took 12.8 s, first-launch work). Not tested on a physical phone.

**Cost and speed pass (2026-10-31, user request; verified with real Groq calls):**
- Audio is Opus everywhere: recordings (24 kbps; an 11 s take = 26 KB, was ~350 KB as WAV upload),
  ElevenLabs `opus_48000_32` stored as it arrives ("Bonjour." 3.2 KB vs 16.8 KB MP3 vs ~90 KB WAV
  as stored before), OpenAI-compatible `opus` (WAV fallback per server), Piper/WAV clips encoded to
  Opus before storage (3 s: 129 KB → 12 KB). Playback no longer waits for the DB write.
- `synthesizeSpeech` registers each clip as pending before awaiting, so concurrent requests pay once.
- Evaluation: fixed system prompt first (cache hit of 256 tokens seen on Groq on a different take);
  translations only requested when `translationMode` ≠ off (default off), else null + on demand.
  Measured: 2,485 → 2,079 prompt tokens; visible output ~25% smaller on a short take; 7.4 s → 2.2 s.
- `preloadWords` (unused, one paid request per word with cloud TTS) deleted.
- Settings shows ElevenLabs credit cost per model (Multilingual v2 = 1/char, Turbo v2.5 = ½).
- Not done (offered): converting already-stored WAV clips; an explanation auto-play toggle;
  streaming TTS. Groq free tier is 8,000 TPM (~2–3 takes a minute).
- New dep: `mediabunny` 1.61.6 (MPL-2.0, exact pin; 96 KB lazy chunk).

**Touch screens: own word selection, no platform selection; no scrollbars on phones (2026-10-31,
user request):** Android's handles and Cut/Copy menu came up on every long-press meant to translate
words. On `(hover: none) and (pointer: coarse)` app.css sets `user-select: none` +
`-webkit-touch-callout: none` on html (inputs/textareas/contenteditable stay selectable).
`TouchWordSelection` (wordSelection.ts) replaces it in transcripts: long-press a word (400ms; >10px
movement first = scroll), drag to grow by words (touchmove non-passive, preventDefault while
selecting), lift → `meanings.showSelection` translates; touchend preventDefault stops the lift
playing the word; a tap anywhere (`click` capture) clears it; one finger selection across all
transcripts. The selection is app state (`marked` + `markedByTouch` in Transcript.svelte), never the
document selection. Correction buttons opt into `user-select: text` only off touch screens; a double
tap no longer selects on touch screens. Mouse selection unchanged (still the document's, copies).
Scrollbars: the global `::-webkit-scrollbar` styling made Chrome/WebView draw a solid 10px strip;
on touch screens and ≤640px every element gets `scrollbar-width: none !important` + hidden webkit
scrollbar. Desktop keeps its scrollbars. Verified with CDP touch events (long-press/drag/lift/tap/
swipe) in phone emulation; real-device check pending (needs a new APK).

**Edge-to-edge cards on phones (2026-10-31, user request):** at ≤640px the stack cards have no side
inset (only `env(safe-area-inset-*)`), square corners (`--attempt-radius: 0`) and no tilt
(`--card-tilt: 0`; `cardPose` now writes `rotate(calc(<tilt>deg * var(--card-tilt, 1)))`, so the
stage decides). The card's own 16px padding keeps the text off the edge; the tape, the drop and the
shrunken buried card tell the cards apart. Desktop unchanged (inset, ±0.4° tilt, 6px corners).

**Two-row Feedback header on phones (2026-10-31, user choice):** at ≤640px the header wraps: the
filter name (on its tape), stats and close on row one; the severity filter spans row two with four
equal segments (83px each at 390px). Every label fits ("All feedback", "Suggestions", …) at 390 and
360px. Desktop keeps one row; the icon-only name below a 340px panel now applies only above 640px.
Options considered: filters down the hole margin (rejected: re-widens the margin), name above the
cards.

**Narrower Feedback margin (2026-10-31, user request):** binder holes 7px at 4px from the edge, red
margin line at 20px, content from 28px (was 10px/12px holes, line at 32px, content at 44px), giving
the correction cards and header 16px more width.

**Phone bar without the session line (2026-10-31, user request):** the phone's second bar row no
longer shows "session · language · level · mode" (user: useless, takes space); it keeps the small
buttons on the right, and the level/progress while recording or processing. Desktop keeps the line.

**Android release APK built (2026-10-31):** `bun run android:build` → signed (CN=onspot, v2),
arm64-v8a, `app.onspot.desktop` 0.1.0 (versionCode 1000), 44.8 MB, at
`src-tauri/gen/android/app/build/outputs/apk/universal/release/app-universal-release.apk`. It first
failed in the Tauri CLI's version check: `@tauri-apps/plugin-http` 2.8.3 / `plugin-opener` 2.7.2 (npm)
vs the Rust crates 2.7.0 / 2.5.5 (crates.io had nothing newer). The npm packages are pinned to
`~2.7.0` / `~2.5.5` in package.json; the app's `@tauri-apps/api` stays 2.11.1 (matches `tauri`
2.11), the plugins carry their own nested 2.12.4. Unpin when newer Rust crates are published.

**Rejected JSON replies are repaired or retried (2026-10-31, user bug report):** Groq answered HTTP
400 `json_validate_failed` for a complete translation reply with one stray quote (`…}]"}}`) and the
raw error reached the user. `chatCompletion` (json mode) now reads `failed_generation`, repairs it
with `adapters/llm/jsonRepair.ts` (stray quote between closing brackets, trailing commas; only when
plain parsing fails, and only kept if the result parses) and returns it; if it cannot be repaired it
retries the request once, then throws "…'s reply wasn't valid JSON. Please try again.".
`extractJson` uses the same repair as its last resort (local servers do not validate).
`jsonrepair` (npm) was tried first and cannot fix this slip (it reads the quote as a new key).
The translation heading is just "Translation" (the "of what you meant to say" note was removed on request).

**Compact display type on phones (2026-10-31):** "You said" / "Did you mean to say?" use
`COMPACT_TRANSCRIPT_FIT` (max 19px, 120px fill target, line-height 1.45) when the text column is
under 480px, instead of 24px / 190px / 1.6, so one sentence takes ~140px instead of ~230px and a
typical take fits a phone screen without scrolling inside the card. Reading text (explanation,
translations, 15px) is deliberately not reduced: below that it gets harder to read for little gain.

**Translations are of the correct version (2026-10-31, user request):** idiomatic, literal,
word-for-word and the word breakdown translate `correctedText` ("Did you mean to say?"), never the raw
transcript (which can be nonsense); for an error-free take the two are the same text. The evaluation
prompt says so; `generateTranslations(text)` is given `correctedText || transcript`;
`TRANSLATION_SET_VERSION = 3` (db/types). Older (v2, transcript) sets are not shown: choosing a view
regenerates, and with translations on by default only the active card refreshes itself (one call,
not one per card).
Speak button: 34px round on phones, 32px on desktop.

**Phones: the bar is at the bottom (2026-10-31, user request):** at <=640px `AppHeader` takes
`order: 99` (every page is a flex column), with a top edge and upward shadow and
`env(safe-area-inset-bottom)` padding; `viewport-fit=cover` is set and `main.app-page` pads
`env(safe-area-inset-top)` on phones. Menus flip upward on their own (`onScreen`). Practice's notice
strip sits just above the bar; the phone timeline rises from just above it; toasts and the
language-download card are raised to clear it. Round icon buttons: neo gives `.neo-icon` a
`margin: 0 5px 0 -5px` and packs it left whenever the button has a children snippet (even an
empty one), so icon-only round buttons reset both (measured centred to 0px).

**One bar on Practice: the composer is gone (2026-10-31, user request):** the prompt and its
controls live in the top bar. The heading is the prompt (serif, up to two lines) with a session line
under it (session title · language · level · mode). Actions: idle → New prompt (icon) + Start
speaking (or the setup button); recording → live level + timer, Discard, Stop & analyze; processing
→ status + progress, Cancel. The prompt stays visible while recording. Then a divider, Exam/Casual
(hidden while recording/processing) and the session menu. `AppHeader` folds the navigation into ☰
whenever the bar is under 900px wide (`@container app-header`), so a window shared with the Feedback
panel gives the prompt room; it also takes a `below` snippet for a second row inside the bar, which
Practice uses on phones (row 1: prompt + round mic/stop + ☰; row 2: session line, or level/progress,
then New prompt, timeline, Feedback, menu). Setup, usage and error notices are a slim strip under
the bar (`.bar-notices`). Measured: bar 49px (one-line prompt) / 67px (two lines) on desktop, 85px
on phones (was header + composer ≈ 158px desktop, 108px phone); takes run to the bottom edge.

**Feedback header, stats, bookmark polish (2026-10-31, user critique):** the header is one toolbar:
filter name (serif, opens the by-type menu; becomes a filter icon below 340px of header width), a
neo `NeoTabs` segmented control with equal 34px segments of icon + inline count (no floating
badges; empty counts faded; active segment raised in its severity colour), a divider, then stats and
close as identical flat `NeoButton`s. All controls share `--toolbar-height` (32px, or the 36px touch
floor) and one centre line; nothing overflows at 1024px, 1280px or 390px. The session-stats sheet
is the darker notebook paper and its cards are white card stock with an edge, a lit top and a
layered shadow. The bookmark tab is manila card stock (SVG grain and fibres, crumple shading, a
crease, deckled outer edge, fold shade, paper drop shadow) with the error count in Caveat "red
pencil". The follow-up is framed by four teal corner marks (⛶) joined by a faint dotted line (1px, lighter teal, stopping short of the corners); all background gradients in `ExplanationText.svelte` (user request).
The filter name sits on a strip of light crepe masking tape (`.filter-name::before`: SVG crepe
creases across it + grain + sheen; the user found the first, flat version too dark and textureless; torn ends,
-1° tilt, overhanging into the gaps so it costs no width) so its text is not crossed by the ruled
lines. The paper timeline uses its own `--timeline-margin` (14px, or the page gutter if smaller)
instead of the 28px page gutter; cards keep 16px from it.

**Feedback panel follow-up (2026-10-31, superseding the first bookmark):** the bookmark is a **paper
index tab** (construction paper with `--paper-key` grain, cut outer corners, typewriter error count;
blush with errors, sage when clean) attached to the sidebar's left edge (`right: var(--feedback-width)`,
`z-index` under the sidebar). Open, it is tucked behind the sidebar (`translateX(105%)`, inert);
collapsed, it pokes out 30px. Desktop: the sidebar keeps its width and its grid column animates to
0, so it slides out whole (inert, shadow off) and the tab rides the edge then pops out (200ms delay,
slight overshoot); tucking is a quick 240ms. Tablets: the panel is hidden when closed and the tab
tucks off the right edge. Phones: no tab (top-bar button). The panel casts a shadow onto the takes
(left on desktop, upwards on tablets). The paperclip is gone. The severity filter is neo-svelte
`NeoTabs`/`NeoTab` (inset track, neo's raised active tab, 32px round keys) with `NeoBadge` counts
in the corners. neo puts `tabProps.class` on the tab wrapper and other props on the inner button;
passing `class` to `NeoBadge` replaces its positioning class (`neo-badge-pill`), so the badge is
styled through `.neo-badge-pill`; `slide`+`pill` drew no indicator at this size, so plain tabs.

**Feedback panel as a notebook page (2026-10-31, from the user's `feedback-bar.html` mockup + guide):**
`FeedbackPanel.svelte` rewritten (markup and styles; filtering, transcript linking, details, stats
logic kept). Notebook paper with grain, a red margin line at 32px and binder holes; content from
44px. A pinned card-stock header (blue rules, margin line, deep shadow, CSS paperclip) holds the
current filter's name (fades on change; it opens the by-type menu: All / Grammar / Register /
Fillers / Style), an inset icon-only filter track (All, Errors, Warnings, Suggestions; count badges;
`role="radio"`, aria-labels with counts), the stats toggle and close (rail icon on desktop, chevron
below 1024px). Corrections are white 4px cards with masking tape, one-line "wrong → right", gloss,
and an expandable details strip (explanation highlights rendered via `parseExplanation`, never raw
tags). Session stats are a bottom sheet inside the panel (`translateY(100%)` closed, zero layout
space) with one row of four white cards, Courier Prime values. Closed panel: a handle (rail on
desktop, 36px bar on tablets). The panel's own playback buttons were dropped (the take card has
them). Also fixed: the composer's prompt could not shrink at tablet widths (Start speaking ran off
the edge at 820px).

**Scroll direction, translations, tilt (2026-10-31, user requests):**
- *The pile scrolls the way text does.* Scroll top = newest take on top; scrolling down lifts the
  top card up into the slot and uncovers older takes, scrolling up drops newer ones back
  (`stackPosition` uses `1 - scrollTop/range`; `scrollTopForCard` mirrors it). Inside a long card
  the wheel first scrolls its text the same way, so one direction everywhere. The paper timeline is
  newest first (`rows`, `rowOf`), so its ink dot also moves down. A new take: the stage is put back
  on the previous newest card, then the new one drops onto it at scroll 0.
- *Translations* are a yellow sticky note on the card (`.card-translation`, see decisions.md), with a "Translation" label row like the other tracks, a
  definition grid with margin labels (stacked on phones), the idiomatic alternative as an "or …"
  line, `.pencil-link` text toggles (app.css; also the follow-up's Show English), and "Each word" as
  a dotted-leader vocabulary list in CSS columns. `.translation-surface` and `.inline-chip` are gone.
- *Tilt* within ±0.4° (`CARD_TILTS_DEG = [-0.3, 0.35, -0.2, 0.4]`).
- *Translation note rows (user follow-up):* each variant is a ruled row on the note (`ul.translation-rows`,
  CSS subgrid: tag | text | toggle), the label a solid amber tag, its toggle on the row's first line
  at the right ("+1 alternative", "Each word"), rows underlined so a toggle reads as its row's. Phones:
  tag and toggle share the first line, text below. The word list spans the note in up to 4 columns
  and skips punctuation-only entries. Follow-up: a dashed rule separates it from the explanation and
  "Show English" sits right after the "Follow-up" label.
- *Card gap* under the header: `clamp(24px, 5vh, 44px)` on desktop (was up to 80px), 16px on phones;
  the tape still has room above the card.

**Paper cards, page gutter, compact bar and the phone layout (2026-10-31, user requests):**
- *Index cards:* `AttemptCard` is paper (`elevation 0`, no glass): warm card stock + `--paper-key` grain,
  6px corners, aged inset edges, a red rule under the header (`.index-card-header`) and faint blue
  rules on the body (`.index-card-lines`, they scroll with a long take). `AttemptStream` splits each
  pile card into a shell (pose, shadow, tape) and `.stack-card-body` (clip + inner scroll), so the
  masking tape (`.card-tape`, torn `clip-path`, leans alternately) sits outside the clip.
- *Gutter:* `--page-gutter` (28px, 12px at <=640px, app.css) is the edge margin for the top bar, the
  cards, the timeline and the composer; their edges line up.
- *Compact bar:* AppHeader 48px desktop / 46px phone, 32px nav keys, 15–16px titles; Exam/Casual
  uses `size="sm"`.
- *Phones (<=640px):* top-bar buttons for the timeline (`Layers`, `data-timeline-toggle`, opens the
  paper hanging from the stage top, current take scrolled into view) and Feedback (count badge; the
  closed panel is `display: none`, no 36px handle); Exam/Casual moved into the ⋯ menu while the
  session can still change mode, and the subtitle always shows the mode; the composer is one row
  (prompt + round New-prompt and mic buttons, no eyebrow), recording is one row too. Measured: bar
  46px, composer 62px (was 158px), cards 368px wide, stage the full 844px.
- *Touch floor:* `--touch-target` 36px (was 44px) and 34px plain buttons, by user request ("buttons
  too big"); segmented controls follow it.
- *Feedback tabs:* labels had `line-height: 1` + `overflow: hidden`, cutting off descenders; now 1.35.

**Top bar instead of the navigation rail (2026-10-31, user request):** the 56px vertical rail is gone;
`components/AppHeader.svelte` is one bar each page renders at its top: logo, New session, Practice /
History / Insights / Settings keys and the light/dark toggle on the left, then the page's heading
(`title`, or a `heading` snippet) and its own controls (`actions` snippet). Practice renders it above
the attempt stack only (replacing the session header), so the Feedback panel keeps its full height;
History, Insights and Settings moved their h1 into it. At <=640px the keys fold into the ☰ menu at the
end of the bar (no floating overlay any more). The theme moved to `stores/theme.svelte.ts`
(`theme.current`, `applyTheme`, `toggleTheme`); the rail's paper texture, `--rail-bg` and
`--page-edge-shadow` are gone. Dev pages (model lab, STT bench, UI sandbox) have no bar.
**Timeline hover fixed + phones:** the hover area (`.timeline-sheet`) never moves, only
`.timeline-lift` inside it slides and scales, so the pointer can no longer fall off the moved
element and loop. Hover expansion only under `@media (hover: hover)`; touch opens it with a tap
(`open` state), a tap on a take jumps and closes, a tap outside closes. Phones show a 26px strip and
cards leave 38px for it.

**Attempt card stack + paper timeline (2026-10-31, user request from a stationery HTML demo):**
`AttemptStream.svelte` is no longer a scrolling list. The stage scrolls through a track one
stage-height per take while a sticky deck holds absolutely-positioned cards; `cardStack.ts` turns
the scroll offset into a stack position (`scrollProgress → position S → activeIndex + fraction F`,
the demo's math) and poses each card: the next take drops in from behind the header
(`translateY(-150%) → 0`, always sharp), the card it lands on stays crisp until F > 0.35, then sinks
to the buried pose (20% down, 0.92 scale, 8px blur, 0.8 brightness, 0.5 opacity). Cards tilt
-0.5/0.8/-0.3/1deg. Only the top card and three buried ones are painted. When scrolling stops (120 ms),
the stack **locks onto a card** in the direction of travel (a move over 10% of a card goes on, a
nudge falls back), so it never rests half-dropped and one wheel notch = one card; **the card on top
is the selected take** (Feedback follows it). A take taller than the stage is capped and scrolls
inside itself, only while resting on top. `PaperTimeline.svelte`: aged-paper strip (torn edge,
tape, red margin line, Caveat + Courier Prime via @fontsource) at the stage's right edge; ticks + a
red ink playhead that follows S; hover/keyboard expands it to take numbers and transcripts; click
jumps (`scrollTo smooth`). Hidden when the stage is under 560px wide (phones). Arrival drops the new
take over 1050 ms, animated in stack positions so a composer resize mid-drop cannot derail it.

**Spoken explanation + three-track attempt card (2026-10-30, branch `feature/language-delivery-mode`):**
each card has three tracks, each with a play button and its text: **You said** (the transcript,
spoken by the target voice), **Did you mean to say?** (`correctedText`: the learner's own sentence
with mistakes fixed, natural but faithful; the row is hidden and a "Correct" pill shown when it has
the same words) and **Explanation** (new `attempts.explanation`, migration 7: compact coaching in the
language of instruction with `<wrong>/<right>/<key>/<ask>` highlight tags, see
`adapters/llm/explanation.ts`). The explanation auto-plays after a take. The separate `naturalSpeech`
rewrite and the `summary` are retired (columns kept for older app versions; summaries copied into
`explanation`). **Explanation audio is cloud-only for now** (user decision: cloud-first; local voices
only speak the target language) — with Local TTS the button is dimmed and explains why. The Feedback
panel no longer shows the summary; its header plays the correct version.

**ElevenLabs voices (2026-10-30):** free plans cannot use Voice Library voices via the API (402). The
picker lists library-copied voices only when the plan is known to be paid (restricted keys cannot
read it); a 402 at speech time is remembered per key, the voice switches to premade Alice
`Xb7hH8MSUJpSbSDYk0k2` with a toast and the reply is retried; the stale hard-coded ids are gone.

**Word-granular selection (2026-10-31):** in "You said"/"Did you mean", a word is the smallest
selectable unit (`components/wordSelection.ts`). Mouse: press-and-drag selects whole words (the
browser's letter selection is prevented on mousedown; the native selection is set with
`setBaseAndExtent` on word boundaries, so it draws and copies normally), double-click selects one
word, Shift+click extends; the click that ends a selection doesn't play the word. Touch keeps the
platform long-press handles and snaps them out to whole words once dragging pauses.
The selection is drawn as a **highlighter stroke** (2026-10-31): `Transcript.svelte` tracks the selected
word range live on `selectionchange` (`selectedWordRange`), puts `marked`/`mark-start`/`mark-end` on
the word and gap tokens (gaps are now `<span>`s, always, so the DOM under a live selection never
changes), and hides the native `::selection` colour while marks show. Translucent yellow band with soft
edges and a faint streak, pooled ink at the start, chisel-slanted ends via `clip-path` inside a
margin/padding overrun that cancels out (no text moves); muted amber in dark theme.

**Phrases (2026-10-30):** the gloss call also returns *expressions* (words that only make sense
together: "pommes de terre", "tout à fait", "il y a"), validated (2–6 words, in range, no overlaps).
Hovering a word in one highlights the whole expression; the label shows the expression's meaning and
the word's own meaning on a second line. Any range can be selected with the browser's own selection
(drag, double-click, long-press handles) and is translated in context (`translatePhrase`), saved with
the take (`TextGlosses.phrases`, origin `selection`). Logic in `components/transcriptMeanings.svelte.ts`.

**Hover translations and follow-up audio (2026-10-30):** hovering (or tapping, on touch) a word in
"You said" / "Did you mean to say?" shows its in-context meaning. The first hover fetches meanings for
all of the take's words in one LLM call (`adapters/llm/glossary.ts`, aligned to `glossWords()` =
the transcript's word tokens), saved as `attempts.word_glosses` (migration 9, keyed by text hash),
so later hovers are instant and offline. One floating label app-wide (`WordGloss.svelte`, on
`<body>`, `@floating-ui/dom`). The follow-up question has its own play button (track `followUp`),
which also works with Local TTS since it is in the target language.

**Follow-up question (2026-10-30):** the LLM returns `followUp: { question, translation }` (migration 8,
`attempts.follow_up` JSON) instead of an `<ask>` tag in the explanation. The card shows a Follow-up
block under the explanation; the translation (language of instruction) is hidden behind a
"Show English" chip. The explanation audio ends with the question; the translation is not spoken.
Older takes' `<ask>` question is lifted into the same block (no translation).

**Usage monitor (2026-10-30):** Settings → **Usage** tab (`#usage`) shows, per step, what is left:
Groq per model (tokens/day, requests/day, tokens/minute; Whisper audio/day, /hour, requests/day),
ElevenLabs per account (characters, refill date), DeepSeek balance, OpenAI live headers, local =
no limits. Each meter names its source (account API / live headers / refusal / counted on this
device vs Groq's published limits) and turns into "≈ N takes / read-alouds / minutes left". Practice
shows one notice line when something is low or used up. Code: `src/lib/usage/`; design in
`docs/architecture/usage.md`. Browsers cannot read Groq/OpenAI rate-limit headers (CORS), so the web
build counts; Tauri reads them live (unverified at runtime).

**Per-step processing + ElevenLabs (2026-10-25, branch `feature/language-delivery-mode`):**
Settings has two tabs — **Learning** (language, level, mode and the three processing rows) and
**Data** (storage, export/restore, cloud sync). Speech-to-text, the LLM and text-to-speech each have
their own **Local / Cloud** switch and inline disclosure; there is no global preset:
- Speech-to-text: Local Whisper or Cloud Groq Whisper.
- LLM: a cloud LLM or a local OpenAI-compatible server (LM Studio/llama.cpp/Ollama); key optional;
  Tauri uses the HTTP plugin so local servers need no CORS.
- Text-to-speech: Local Piper, Cloud ElevenLabs, or an OpenAI-compatible speech API (OpenAI/local).
  Both cloud providers keep separate keys/models/voices.
`stores/processing.ts` is the single requirement model for the three row statuses, the footer and the
Practice gate; `languageData.ts` downloads only the required local parts (cloud-only = no speech
download). The first-run picker asks for the three Local/Cloud choices after the language; the old
Balanced/Cloud/Private presets are removed. Settings keeps tabs/details mounted (`class:hidden` or a
`0fr` grid) because neo 1.2.0's `NeoSelect` throws `state_unsafe_mutation` when it unmounts;
transient **model** lists use a text input + fetched chips, and voices use the `VoicePicker` modal.
Browser-verified: independent rows,
all-cloud vs all-local/mixed downloads, gate routing, ElevenLabs/OpenAI switching and persistence,
keyless local LLM (mock server), 390px layout. Not verified: a live ElevenLabs key, a real local LLM
server, and the Tauri desktop runtime for the local-server path.

**Voice pickers and row layout (2026-10-25 bug pass):** the three voice pickers open a dedicated
modal (`components/settings/VoicePicker.svelte`): compact trigger with the selected name and one
detail line, then a searchable, scrollable list with a pinned footer (Preview, Refresh, Done) that
fits a 390×600 viewport. Options carry a detail line (Piper size/rate, ElevenLabs
language/accent/gender/age/use case, OpenAI voice character); built-in ElevenLabs ids are named and
account voices load automatically when a key exists. Arrow keys/Home/End walk the list; the search
field focuses only on a fine pointer so phones do not open the keyboard unasked. Detail text uses a
foreground/muted mix so the 12px line clears AA on the tinted selected row (7.65–9.93:1).
`CapabilityRow` pins its controls (`flex: 0 0 auto`) and lets the text column shrink
(`min-width: 0`), so the chevron stays inside the card at every width from 320 to 1440.
`initSettings()` no longer reverts a choice made while the database was still loading.

**BYOC sync (2026-10-25, branch `feature/byoc-sync`):** Phase 3 is implemented. Settings →
Cloud sync supports **Google Drive** (app-private `appDataFolder`; desktop loopback PKCE, web
Google Identity Services) and **WebDAV** (browser `webdav` package with server CORS, native
Tauri HTTP otherwise). Sync is manual and whole-database: both sides are compared first, upload is
safe, and using the cloud copy always asks because it replaces local data. Change detection uses a
device-local monotonic revision (`src/lib/adapters/db/revision.ts`) bumped by every adapter write,
not file hashing — SQLite images are not byte-stable. Downloads go through
`importSqliteBytes()`, so the existing header/schema checks, quota pre-check and rollback apply;
Tauri additionally gets a schema-text check. Desktop OAuth callback parsing has Rust tests.
Web-verified against a local WebDAV server: upload, no-op, remote conflict, cloud restore,
keep-device upload, corrupt-remote rejection. A live Google account was not available, so Drive is
code-complete but runtime-unverified. iOS is still deferred (`docs/architecture/platforms.md`);
Windows `.exe`/`.msi` and macOS/Linux bundles are produced by
`.github/workflows/release.yml`. Source files now carry AGPL SPDX headers
(`bun run spdx` / `spdx:check`).

**SvelteKit 3 (2026-10-04, branch `migration`):** Kit 3 / adapter-static 4 / Vite 8.3; config is
in `vite.config.ts`; imports are `#lib/...` with extensions. See decisions.md.

**2026-10-03 audit:** a multi-agent UI/UX/bug pass landed fixes (commit `4bc2d94`) across shell, Practice,
History/Insights/DB, Settings and the speech/LLM adapters; see last-session.md for the list and
what remains runtime-untested. Follow-ups the same day: recording is gated on a configured LLM
provider (`llmConfigured`), wrong-language takes are flagged as one error, attempt cards use
minimal insets, and a DB lock held by another tab is retried ~3.5s then explained.
**Japanese (2026-09-25):** candidate language (dev builds only): whisper-small q4 `japanese`,
piper-plus voices with OpenJTalk/jpreprocess WASM G2P in the TTS worker; see
`docs/architecture/supported-languages.md` and last-session.

**UI library (2026-09-24):** every component is @dvcol/neo-svelte (NeoThemeProvider in the root
layout, token bridge in `app.css`); shadcn-svelte, bits-ui and `src/lib/components/ui/` are gone.
Older notes below that name shadcn primitives describe the pre-migration implementation.

The **onspot** product UI and core practice pipeline are implemented. The current Practice view
uses an Apple-inspired glass-and-gradient shell, a scroll-driven stack of attempt cards with a paper
timeline (the card on top is the selected take), compact severity filters, and progressively disclosed feedback/translation detail.
Local Whisper, SQLite, and now Piper TTS all run in workers; the UI thread is kept for interaction.
All four inception phases are implemented; a real local Whisper + LLM end-to-end proof, a live
Google Drive run, and the Piper Tom EQ/loudness pass remain verification/polish work.

**Persistence boundary (diagnosed 2026-09-20; SQLite restore added 2026-09-24):** the web build
persists only to OPFS for its exact browser profile and origin. It neither discovers data from
another port/profile nor syncs it. A fresh profile at `http://localhost:5173` initializes
successfully but is empty. A legacy JSON backup at
`/home/khizar/Downloads/onspot-export-2026-09-18.json` contains 5 sessions / 11 attempts
/ 14 corrections. The Settings storage card restores that legacy JSON format by merging it into
the current local DB; it does not erase unrelated data. It now also imports the `.sqlite` backup
this app exports: `Restore database` replaces the whole local database from the file (OPFS
`SAH.pool.importDb` on web, close + overwrite `onspot.db` on desktop), migration-runs it, reloads
settings and reopens the newest session. The user can still need a restore when changing browser
profile, origin, or web ↔ desktop runtime, because no sync service exists yet; the `.sqlite`
backup is now the complete, one-file way to move between them. Web boot also asks the browser for
durable storage and releases its OPFS worker at `pagehide`; transient startup failures retry rather
than poisoning the DB singleton. The user can still need a restore when changing browser profile,
origin, or web ↔ desktop runtime, because no sync service exists yet. `initPractice()` now
rehydrates the newest stored session and its attempts/corrections on every fresh app context;
previously the DB was populated but Practice always looked empty after refresh. Vite is strict on
`:5173` to prevent an unnoticed port change from selecting a fresh OPFS origin. History reports
database startup failures separately from a genuinely empty store and provides Retry plus a
direct legacy `.json` restore. Importing from History or Settings hydrates Practice immediately.
The legacy backup was restored into Google Chrome's real `Default` profile on 2026-09-20 and
verified across reload/relaunch: 5 History sessions and the newest 2-take Practice session load.

**Paper segmented control (2026-09-20):** `PaperSegmentedControl.svelte` is the reusable
Exam/Casual-style control. It owns Tabs' radius/padding (default 14px outer folded board / 10px
convex key), uses a `scroll`-attached paper texture so translation cannot snap a fixed texture,
and slides directly in 160ms with no spring/press scale. The selected key—not merely its text—is
semantically tinted (`error` red for Exam, `brand` teal for Casual) with a centred halo on all
four sides. Its board is inset/folded; the key's lower/right contours stay outward. No white
top-left highlight is used in light mode. Settings links to `/ui-sandbox/`, an isolated dummy-data
interactive UI lab that imports no product stores or services.

**Mobile shell (2026-09-20; superseded 2026-10-31: the ☰ menu is now inside AppHeader):** at <=640px the desktop rail is fully hidden and no bottom
navigation row exists. `+layout.svelte` provides one fixed 44px hamburger overlay in the existing
top chrome; its disclosed shadcn menu contains New session, all routes, and theme. It does not
participate in the grid, so `<main>` gets the full viewport height (browser-verified: 844px of an
844px phone viewport). Practice reserves horizontal—not vertical—space for that overlay and uses
a 52px compact header. The collapsed Feedback strip remains product content, not navigation.

**Immediate paper theme changes and feedback disclosures (2026-09-20):** `PaperTexture.svelte`
does not clear its active texture on a light/dark parameter change; it keeps it visible until the
replacement resolves, while `+layout.svelte` prewarms both appearance variants for page and rail.
Feedback's mobile closed handle is 36px. Its top header, correction rows, and stats row have one
trigger apiece with their chevron inside; no generic hover background/transition remains on those
disclosure controls.

The earlier model-selection lab is complete. Its approved STT/TTS choices and evidence live in
`docs/benchmarks/`; do not re-litigate them without new evidence.

## Language system (2026-09-15)
- `src/lib/languages/index.ts` is the single source of truth for supported languages. Each
  `LanguageDefinition` carries the STT model, the approved Piper voices, per-voice audio
  processing profiles, seed prompts, and an `approval` record (who tested it, when, evidence).
  Only `approval.status === 'approved'` languages are offered; French is the only one.
- First run shows `LanguagePicker.svelte` (gated on `settingsReady` so returning users do not see
  a flash). The choice is persisted as `targetLanguage` (`''` until chosen; legacy `'French'`
  values are normalised to `'fr'` in `initSettings`).
- Downloads are deliberately manual: Practice shows a gate telling the user to open
  **Settings → Language data** and click Download. `stores/languageData.ts` runs
  `preloadLocalSTT` then `preloadLocalVoice`, reports one combined 0–100 figure, and
  `cancelLanguageDownload()` terminates the workers mid-flight. `LanguageDownloadBar.svelte` is
  mounted in the layout, so the progress bar and Cancel follow the user across routes.
- TTS output is post-processed per voice (`LanguageVoice.processing` +
  `src/lib/utils/audioEffects.ts`): high-shelf EQ, compressor/limiter, makeup gain, peak
  normalization. Piper Tom carries the listening-test correction; the other voices are raw.
- **Settings layout (2026-09-18, from `prototype/to-be-implemented/Settings.html`).** Five titled
  shadcn `Card`s: Language (selects + language-data `Item`), AI provider (BYOK) (provider → key →
  model + Refresh → note/links `Item` with Test connection), Transcription (asks for a Groq key
  when cloud STT is on and the LLM provider is not Groq), Voice & audio (engine, voice,
  Advanced-only Equalizer, Voice preview), Storage. Rows are shadcn `Field` (responsive
  orientation); keys use `InputGroup` with show/hide; General/Advanced is a `ToggleGroup` styled as
  a sliding segmented control (Advanced default). Blocks live in `src/lib/components/settings/`.
- **4-band EQ + volume.** Bass (200 Hz low shelf), Body (500 Hz peaking, Q 1), Presence (1.2 kHz
  peaking), Treble (3.2 kHz high shelf), ±12 dB, plus a separate Volume output fader.
  `AudioProcessingProfile.body` / `VoiceTuning.bodyDb` are new; `tuningSignature` appends Body only
  when non-zero, so audio cached before Body existed keeps its key. `VoiceEqualizer.svelte` uses
  the shadcn `Slider` (vertical, `thumbPositioning="exact"`), plots the response from Web Audio's
  own `BiquadFilterNode.getFrequencyResponse` on a 100 Hz–8 kHz log axis (0 dB = approved sound),
  and names each thumb for screen readers via a small action.
- **Shared processing chain.** `createProcessingChain()` in `utils/audioEffects.ts` builds the EQ,
  approved compressor, makeup, normalization, volume and limiter as Web Audio nodes. `processPcm`
  renders it offline for read-backs (bit-identical to the previous implementation, verified);
  the Settings preview runs the same graph live.
- **Live voice preview.** `stores/ttsPreview.ts` synthesizes the preview sentence once **raw**
  (`synthesizeSpeech({ raw: true })`, cache signature `raw`) and plays it through the live chain
  in its own `AudioContext` at 22.05 kHz. Moving a fader calls `chain.setTuning` (smoothed
  `setTargetAtTime`) — no regeneration. Loop is the preview's own `source.loop`; Pause suspends
  the context; leaving Settings stops it. Cloud previews play unprocessed.
- **SQLite export.** Settings → Storage → Export .sqlite writes the whole database: every table,
  recordings and all cached TTS audio (`audio_assets`), settings, schema version. Web:
  sqlite-wasm `sqlite3_js_db_export` in the OPFS worker, saved with `browser-fs-access` (native
  Save-as where supported, download otherwise). Desktop: `VACUUM INTO` a temp file, read with
  `@tauri-apps/plugin-fs`, saved via `@tauri-apps/plugin-dialog`. API keys (localStorage) and
  downloaded models (Cache API) are not included. The old JSON export is gone.
- **SQLite import.** Settings → Storage → Restore database and History's empty state accept the
  `.sqlite` export back. `importSqliteBackup()` (utils/export.ts) checks the 16-byte SQLite
  header, calls `importSqliteFile()` on the adapter, then `initSettings()` +
  `hydrateLatestSession()`. Web: the worker makes the connection's main database the backup with
  `sqlite3_deserialize()`, `pool.unlink('/onspot.db')`, rewrites it with `VACUUM INTO`, then
  reopens — deliberately avoiding `pool.importDb()`, whose large raw OPFS write short-writes on
  some Firefox-family browsers (`Unknown write() failure.`). Desktop: the SQL pool is closed, the
  imported bytes overwrite the plugin's `onspot.db` in the app config dir, stale
  `-journal`/`-wal`/`-shm` sidecars are removed, `init()` reopens and migrates.
  `RestoreDatabaseButton.svelte` owns the file picker and an AlertDialog confirm because the
  import replaces (not merges) local data; its Action handler closes the dialog itself (bits-ui
  2.19 `Action` does not). The legacy JSON restore still merges separately. Browser-verified:
  Chromium 19/19 + 8/8, Firefox 7/7 + 7/7 (real-backup table parity and integrity, v5→v6
  migration, export → wipe → import, settings reload, invalid-file rejection, post-import
  writes/export); the Tauri path awaits a runtime test.
- **Paper texture.** `components/PaperTexture.svelte` wraps `@paper-design/shaders` (vanilla
  `ShaderMount`, same params→uniforms mapping and image prep as their React wrapper). It renders
  once, snapshots to WebP, disposes the WebGL context and caches the image in the Cache API
  (`onspot-paper-v1`, keyed by size bucket + DPR + params); later loads use no WebGL. The layout
  shows a soft page paper behind everything and a laid (ribbed) paper in the rail, per theme.
  Page surfaces (practice grid/stage, composer fade, feedback panel) are translucent so it shows.
- **Sheets & page (2026-09-19).** Cards are frosted `.sheet`s; the page is a `page-sheet` laid on
  the rail (see rules/style.md). The earlier stitched binding and sheet texture are gone.
- **Colour hierarchy (2026-09-18).** Paper → deep paper (rail) → sheet (cards) → inset →
  control (sea-glass, all neutral buttons) → selected/primary (teal) → semantic; documented in
  `rules/style.md` and at the top of the `:root` block in `app.css`. Paper texture is gently
  crumpled (no heavy grain).
- **Paper surfaces & relief (no plastic gradients).** The page texture is published as
  `--paper-page` on `<html>`; `.paper-surface` (app.css) paints it with `background-attachment:
  fixed`, so any surface is cut from the same sheet and lines up with the page. Used by the
  Practice header, the composer fade (masked), History session cards, the
  Exam/Casual knob and the rail keys. Relief tokens: `--paper-emboss(-hover)`, `--paper-deboss`,
  `--paper-press-tint` (plus `--neu-raised*`/`--neu-pressed*` for larger cards). Rail keys are
  page-paper tiles on the ribbed rail, embossed; the current page is debossed and shaded. The
  mode switch is a debossed channel with an embossed paper knob and a glowing indicator.
- **History.** Sessions are grouped by calendar day (Today, Yesterday, weekday within a week,
  then full date; `Intl.DateTimeFormat`) with a count per day, and sorted by start date via a
  shadcn DropdownMenu (Newest / Oldest first, remembered in `localStorage`
  `onspot.history.sort`). Cards are sheets (`bg-card`, border, `--shadow-card`), no motion and no
  fixed-attachment background (that made scrolling glitchy). Regex / Case sensitive are shadcn
  `Toggle`s folded behind an options toggle next to the search box.
- **Feedback panel.** Header: title trigger · count · recording + natural-version buttons ·
  chevron trigger (summary gets the full width). Severity tabs are the Exam/Casual control: a
  sea-glass channel (50px) with one sheet knob that slides to the measured active tab, count on
  top, label + indicator light below. Tabs size to content (40–104px), so "All" is narrowest; a
  container query tightens labels under 250px. The category filter is a 40px control key beside
  the channel. Styles reaching shadcn elements must be `:global(...)`.
- **Attempt card.** Transcript font adapts to length: `utils/fitText.ts` (area model, no DOM
  measuring) picks 15–24px so text fills ~190px before the card grows; Source Serif, line-height
  1.6. Natural alternatives / Word breakdown are chips on the translation label row (compare
  view) or floated into the first line (single view) — never their own row. Tighter padding.
- **Practice feedback sidebar.** The column wrapper inside `.coach-content` (a row flex box) now
  has `w-full`; before, it shrank to its content and left an empty strip.
- **shadcn registry vs bits-ui 2.19.** The current registry emits `data-vertical:` /
  `data-horizontal:` classes; bits-ui emits `data-orientation`. Newly added components (slider,
  toggle-group, field, item, input-group) were patched to `data-[orientation=…]`. Do **not** add a
  global `@custom-variant data-vertical` — it silently activates inert classes in the older
  tabs/separator components (e.g. forces the Feedback tabs to 32px).
- **`AlertDialog.Action` does not close the dialog in bits-ui 2.19.** Handlers must close the
  bound `open` state themselves (see `mem:decisions.md`); `Cancel` still closes on its own.
- STT/TTS/prompts/LLM prompts are all parameterized by the selected language. Nothing is bundled;
  every model is fetched from its public host by the user's device. `docs/architecture/languages.md` tracks the
  approval system and the add-a-language recipe.

## Product shape (from `docs/prompts/inception.md`)
- SvelteKit + `@sveltejs/adapter-static` (`fallback: 'index.html'`) → pure client-side SPA.
- Tauri v2 desktop wrapper (.exe first, cross-platform ready).
- Tailwind CSS v4 (layout) + @dvcol/neo-svelte 1.2.0 components (shadcn-svelte removed
  2026-09-24; see decisions.md "UI library").
- AGPL-3.0.
- Record 30–60s spontaneous French → transcribe (local Whisper / Groq) → LLM evaluates →
  read corrected phrasing back (local Piper / cloud TTS).
- Hybrid DB behind `IDatabaseAdapter`: Tauri SQL (`@tauri-apps/plugin-sql`) on desktop,
  `@sqlite.org/sqlite-wasm` (OPFS, in a Worker) on web.
- BYOK LLMs (Groq, DeepSeek) and BYOC sync (Google Drive PKCE, WebDAV, local `.sqlite`).

## Decided models carried into the product
- **STT: `onnx-community/whisper-small` q4, 299 MB, 5.5% aggregate WER** (WASM). WASM, not
  WebGPU. Whole reasoning in `memory/decisions.md` and `docs/benchmarks/stt.md`.
- **TTS: Piper Tom (M, medium)**, 64 MB, 44 kHz. `Piper UPMC` (jessica/pierre) and
  `Piper Siwis` are the alternates. Listening-test decision, 2026-09-13.
- Cloud fallbacks per inception: Groq `whisper-large-v3-turbo`, OpenAI-compatible LLMs.

## Build status
- [x] **Phase 1 — scaffold, headers, DB abstraction.** Done and browser-verified.
- [x] **Phase 2 — speech + AI pipeline.** Mic capture, STT Web Worker, cloud adapters, LLM
  evaluation, TTS read-back and the record→transcribe→evaluate→persist orchestration.
  STT and Piper worker plumbing are browser-verified; a full local transcription + evaluation
  still needs the 299 MB download and an LLM key.
- [x] Phase 3 — BYOC sync. Google Drive (app-private folder; desktop loopback PKCE, web Google
  Identity Services) and WebDAV, as whole-database snapshots with explicit conflict prompts.
  Local export/import already existed; sync reuses its restore safety path. Browser-verified
  against a local WebDAV server; a live Google account still needs a run.
- [x] Phase 4 — product UI. Practice, Settings, History (search + regex/case, replay, rename,
  delete), Insights, toasts, click-to-pronounce, session-locked mode, per-attempt translation
  variants, clickable transcript↔feedback correction marks, and the attempt stack are done.

### Current attempt-card UX
- `AttemptStream.svelte` is a stack of index cards (see the 2026-10-31 note at the top and
  `components/cardStack.ts`). The old scroll-driven 3D conveyor, its rAF fallback, the floor spacer
  and the `tall` class are gone. Reduced motion: cards swap places at the halfway point (no sliding
  or blur) and programmatic scrolls jump.
- **Tall cards scroll inside themselves.** A card is capped to the stage
  (`max-height: 100% - --card-gap - --card-floor`) and gets `overflow-y: auto` only while the stack
  rests on it (`restsOn`), so the wheel never scrolls a card that is still moving; at its end the
  wheel chains to the stage and the next card drops.
- New attempts drop onto the pile over 1050ms (eased, in stack positions). From an older card the
  stage first jumps back to the previous newest card, then drops the new one. The component stays
  mounted when the list is empty. Wheel, touch, or pointer input cancels programmatic motion.
- Every attempt with translation data has a labelled **Translate** menu. It explains and selects
  Idiomatic, Literal, Word-for-word, or all three views.
- **Compare all three stacks the three variants vertically**, full card width, each with its
  label. This is deliberate: takes run 60s–5min, and vertical scrolling is the abundant axis.
- Translation output is the translation text alone; variant explanations live only in the menu.
  All menu choices are enabled. Choosing a variant on an old/versionless record regenerates the
  full strict v2 translation set through the configured LLM and saves it on that attempt for reuse.
- Translation v2 keeps idiomatic, literal, and word-for-word structurally distinct. It can also
  save 0–2 idiomatic alternatives and an ordered word/morpheme breakdown. Alternatives and the
  breakdown stay collapsed beneath the primary translation until the learner requests them;
  regeneration is a secondary action inside the Translate menu.
- **The card on top is the selected take** (`activeAttemptId` follows the stack when it locks). This
  replaced "scrolling never selects": in a stack only one card is readable. Buried cards are `inert`
  inside; clicking one that peeks out (or a timeline entry) brings it to the top. A
  `ResizeObserver` on the stage keeps the same card on top across resizes.

### Current feedback and shell UX
- `FeedbackPanel.svelte` uses shadcn Tabs for **All / Errors / Warnings / Suggestions**, with the
  count over each label, and a shadcn Dropdown Menu for Grammar / Register / Fillers / Style.
- **The tabs' selected state depends on `data-state="active"`** (what bits-ui sets), never
  `data-active`; the old `data-active:` classes silently did nothing and made every tab look
  unselected. Selected colours: All = high-contrast neutral pill, Errors = red tint,
  Warnings = amber tint, Suggestions = brand tint. Equal grid columns with `!` utilities.
- Session stats live in a Collapsible footer, **closed by default**, 36px collapsed, expanding to
  four small stat cells.
- Correction rows are bordered cards; the expanded explanation sits inside the same border behind
  an internal separator, so it never reads as a second card.
- The feedback panel (visible title **Feedback**; previously "Coach notes") is a shadcn
  Collapsible. Desktop closes it into a 64px review rail; viewports below 1024px start with a 58px
  summary bar and expand it to 42% of the available app height. Choosing an inline transcript
  correction reopens the panel automatically.
- Empty replacements are deletions: the original is struck through and labelled **Remove**. No
  misleading arrow is rendered. The LLM prompt explicitly requires `replacement: ""` for this
  case, and `correctionTitle()` removes redundant category/severity labels.
- Corrections are shadcn Collapsibles with animated explanations; AttemptCard uses shadcn Card,
  Badge, Button, Dropdown Menu, Collapsible, Separator and Tooltip primitives. The attempt header
  is a single row: `Take n · duration · words` left, actions right.
- Settings uses shadcn Select for all choices; the native `<select>` controls are gone and each
  trigger has a programmatic accessible name.
- (Historical) the app rail was 56px on desktop; removed 2026-10-31 for the top bar.

### Visual cleanup (2026-09-15)
- The purple accent is gone: `--brand-2`/`--brand-3` are cyan/sky in both themes, so gradients run
  teal → cyan instead of teal → violet. Mode switches tint their selected trigger (Exam red,
  Casual brand).
- **Cards have real depth against the page.** Light `--background` is `#f1efe9` against white
  cards; dark is `#0b0b0d` against `#19191d`. Attempt cards carry an explicit border plus the
  stronger `--shadow-card`; correction cards use `bg-card` + border + `shadow-sm`.
- The feedback panel's visible title is **Feedback** (was "Coach notes"; component and internal
  `coach-*` class names are unchanged).
- No Sparkles/`✨` icons anywhere; empty states use Mic/Check/MessageSquareText.
- Practice composer has zero outer bottom padding and sits flush against the window bottom.
- A single translation view renders its text without the redundant variant label; labels appear
  only in "Compare all three".
- Translation surfaces (variants, word breakdown, all three comparison panels) carry a brand tint
  (`color-mix(--brand 8%, --card)` plus a 20% brand ring) instead of `--surface-2`, which was
  almost identical to the page background and read as an accidental colour mismatch.

### Phase 1 implemented

SvelteKit migration (was a root-level Vite + Svelte app):
- SvelteKit 3: config lives in `vite.config.ts` (`sveltekit({ preprocess, adapter })`, no `svelte.config.js`) + `@sveltejs/adapter-static` 4 (`fallback: 'index.html'`, pure SPA).
- `src/routes/+layout.ts` with `ssr=false`, `prerender=false` → single `index.html`.
  Do **not** set `prerender=true`: it emits a second index.html the fallback overwrites.
- `src/app.html`, `src/app.css` (Tailwind v4 + `@tailwindcss/vite`), self-hosted
  `@fontsource` fonts (no font CDN — privacy).
- Design tokens: shadcn contract (`--background`, `--primary`, ...) plus onspot's own
  (`--brand`, `--warn`, `--good`, `--glow-*`). shadcn's `--accent` is the subtle hover
  surface, **not** the brand; the brand is `--brand`.
- `components.json` for shadcn-svelte; `cn()` in `src/lib/utils/cn.ts`.
- COOP/COEP set by a custom middleware plugin in `vite.config.ts` because SvelteKit's Vite
  plugin discards `server.headers`/`preview.headers`. Verified: `crossOriginIsolated === true`.

Tauri v2:
- `src-tauri/` generated by `tauri init`, identifier `app.onspot.desktop`, crate `onspot`.
- SQL plugin registered; `capabilities/default.json` has `sql:default` + `sql:allow-execute`.
- `src-tauri/.cargo/config.toml` pins linker `gcc` (Arch triple mismatch). `cargo check` clean.

Database layer (`src/lib/adapters/db/`):
- `types.ts` — `IDatabaseAdapter` + models (Prompt, Session, Attempt, Correction, AudioAsset,
  Setting, SyncMetadata) and the low-level `SqlDriver`.
- `schema.ts` — versioned migrations (v1), shared by both runtimes.
- `SqlDatabaseAdapter.ts` — all CRUD written once over `SqlDriver`; aliases rows to camelCase;
  corrections stored as a JSON array; `export`/`import` are a portable SQL dump.
- `TauriSqlAdapter.ts` — `@tauri-apps/plugin-sql`; translates `?` → `$1` (plugin's documented
  SQLite syntax).
- `OpfsSqliteAdapter.ts` + `sqlite.worker.ts` — `@sqlite.org/sqlite-wasm`, OPFS SAH-pool VFS in
  a Worker. Verified loading in headless Chromium.
- `index.ts` — `getDatabaseAdapter()` factory on `window.__TAURI_INTERNALS__`.

Lab UI (`src/App.svelte`, `src/lib/components/*`) was archived to
`.agents/handoff/archive/lab-ui-2026-09-13/`; the adapters, `lib/tts`, `lib/utils` and
`lib/types.ts` were kept. The prototype supersedes that UI.

### Phase 2 implemented (partial)

Adapter layout now matches the inception:
- `src/lib/adapters/stt/` — `BaseAdapter`, `engine` (device probe, download progress,
  `whisperTranscribe` sequential windows, `windowedTranscribe`), `WhisperAdapter`,
  `MoonshineTinyFrAdapter`, `WebSpeechAdapter`, `CustomHFAdapter`, `registry` (`sttRegistry`),
  and the new **`GroqWhisperAdapter`** (BYOK cloud STT; encodes 16 kHz PCM to WAV and POSTs it).
- `src/lib/adapters/tts/` — `BaseTTSAdapter`, `PiperAdapter` (4 French voices), `registry`
  (`ttsRegistry`), `cachedFetch`, `phonemize`, `roundTrip`, and the new **`OpenAITtsAdapter`**
  (BYOK cloud TTS, decoded to PCM).
- `src/lib/adapters/llm/` — `client` (OpenAI-compatible chat completions), `providers`, `prompt`
  (evaluation schema/rules), `translationPrompt` (shared strict translation semantics), `evaluate`
  (tolerant JSON extraction/normalization), and `translate` (focused retroactive regeneration).
- `src/lib/utils/wav.ts` — mono Float32 → 16-bit WAV.
- `src/lib/stores/settings.ts` — DB-backed preferences (level, exam, mode, stt/tts mode, LLM
  provider/model, voice). `src/lib/stores/secrets.ts` — **localStorage** API keys, deliberately
  never in the synced DB.

LLM JSON includes `{ correctedText, naturalSpeech, translations, summary, corrections[],
vocabulary[], connectors[] }`. `translations` v2 contains idiomatic, optional idiomatic variants,
literal, word-for-word, and (for focused regeneration) an ordered word breakdown.
Corrections use the 4 DB categories (`grammar`/`register`/`filler`/`style`); vocabulary upgrades
are intended to be persisted as `style` suggestions and connectors as `register`/`filler`, so the
prototype's insight columns keep working without new categories.

### Phase 2 continued: capture, worker, orchestration

- `src/lib/workers/stt.worker.ts` — **the local model now runs off the UI thread.** Handles
  `ping` / `load` / `transcribe`, relays `createDownloadProgress` and `onDeviceResolved`, and
  moves PCM in by transfer. This closes the lab's #1 open item.
- `src/lib/adapters/stt/WorkerWhisperAdapter.ts` — main-thread proxy implementing the
  `BaseSTTAdapter` contract. `dispose()` terminates the worker.
- `src/lib/adapters/stt/service.ts` — `transcribeFrench()` chooses local worker or Groq;
  `preloadLocalSTT()`; `sttDiagnostics()` (the worker `ping`).
- `src/lib/adapters/tts/service.ts` — `synthesizeFrench()` (worker-hosted Piper or OpenAI) → WAV
  URL; `listLocalVoices()`. Piper loads lazily in `tts.worker.ts`, serializes inference, transfers
  PCM without copying, keeps one voice resident, and disposes sessions after 90 seconds idle.
- `src/lib/utils/recorder.ts` — `VoiceRecorder`: MediaRecorder + live RMS level for the
  waveform, decode to 16 kHz mono on stop.
- `src/lib/utils/wav.ts`, `src/lib/utils/base64.ts` — WAV encoding and audio (de)serialisation.
- `src/lib/practice/prompts.ts` — 8 seed prompts, seeded into the DB on first run.
- `src/lib/stores/practice.ts` — the orchestration: prompt → record → transcribe → evaluate →
  persist Session/Attempt/Corrections/AudioAsset → speak `naturalSpeech`. Maps vocabulary and
  connectors into correction rows. `openSession()` reloads a past session.
- DB **migration v2**: `attempts.natural_speech`, `attempts.summary`.

### Phase 4 started: product UI

- `src/routes/+layout.svelte` — paper textures, theme provider, `initSettings()`; navigation is
  in `AppHeader.svelte` (rail removed 2026-10-31).
- `src/routes/+page.svelte` — Practice: prompt composer, live waveform + 1:00 timer, STT
  progress, transcript with correction highlights, feedback panel and session stats.
- `src/routes/settings/+page.svelte` — level/mode, BYOK provider + keys, an **enum-backed model
  dropdown** with "Refresh model list" and **"Test connection"** buttons plus provider guidance
  links, local/cloud STT and TTS, Piper voice. No target-exam field.
- `src/routes/history/+page.svelte` — session list; opens a session into Practice.
- `src/routes/insights/+page.svelte` — stat cards, recurring-pattern columns, and a
  per-pattern occurrence detail with a jump back into the session.
- `src/lib/insights.ts` — cross-session aggregation (style suggestions excluded from patterns).
- `src/lib/components/Toasts.svelte` + `src/lib/stores/toast.ts` — transient feedback.
- shadcn-svelte components installed under `src/lib/components/ui/` (button, card, input,
  label, textarea, badge). The registry imports `$lib/utils`; `src/lib/utils/index.ts` re-exports
  `cn` plus the registry's `WithElementRef`/`WithoutChildren` helper types.
- `src/lib/components/Transcript.svelte` — tokenizes the transcript and tags each word with its
  correction, so marks link to the feedback panel and every word is individually pronounceable.
  (Replaces the earlier, deleted `utils/highlight.ts` string-wrapping approach.)

### Dev tooling
- `src/app.css` excludes `docs/`, `.agents/`, `eval/` and `repomix/` from Tailwind's project-wide
  class scan via `@source not`. Tailwind registers every scanned file as a build dependency of
  `app.css`, and Vite full-reloads on any change it cannot HMR — so without the exclusions,
  writing in `docs/` (pure developer notes) reloaded the whole app.
- `src/routes/ui-sandbox/` is a standalone, **1:1 interactive** clone of the chat-history UI for
  an external UX/UI review. `components/MockTranscript.svelte`, `MockAttemptCard.svelte`,
  `MockAttemptStream.svelte` and `MockFeedbackPanel.svelte` copy production markup and **keep**
  all Svelte state, `{#if}` progressive disclosure and click/hover handlers, but drop stores,
  adapters and DB/LLM/TTS calls; those are replaced with local simulated state. Clicking cards,
  toggling translation variants, opening the segments panel and linking corrections all work.
- `+page.svelte` holds a hardcoded four-attempt live session including a French proverb, with
  bindable active-attempt/correction state.
- `AttemptStream.svelte`, `AttemptCard.svelte` and `stores/practice.ts` are **unmodified**; the
  sandbox imports nothing from them. `bun run bundle:ui` (repomix) packs only
  `src/routes/ui-sandbox/**/*.svelte` to `repomix/ui-sandbox-bundle.xml`. The `repomix/` folder is
  tracked (kept by `repomix/.gitkeep`); only the generated `repomix/*-bundle.*` output is
  gitignored, so nothing lands in the repo root and the folder persists after a clone.
- `bun run bundle -- <page|path|glob...>` (`repomix/bundle.mjs`) exports any page or section of
  the real app with repomix. Pages are discovered from `src/routes` (`home`, `history`,
  `insights`, `settings`, `ui-sandbox`; `--list`), so new routes need no setup. From the page's
  own route files it follows local imports (`#lib`, relative, `?worker`, `new URL(...,
  import.meta.url)`, CSS `@import`) and passes the file list to `repomix --stdin`. The root
  `+layout` (app shell) is opt-in via `--layout` because it pulls the practice store and every
  adapter into each page. Re-export-only barrels (shadcn `ui/x/index.ts`, `adapters/*/index.ts`)
  don't count toward `--depth`. Output: `repomix/<targets>-bundle.<ext>`, gitignored.

## Invariants (carried over, still true)
- All local inference is client-side. Device resolved at load time, never hardcoded. WASM default.
- Device stays WASM. WebGPU returns nonsense for quantized weights on the test machine.
- Quantization is a bandwidth lever, not a speed lever. q4 is the only quantized precision that
  loads; int8/uint8/q8 Whisper cannot build a session.
- Long audio uses sequential 30s windows seeking to the last emitted timestamp. No
  `chunk_length_s`/`stride_length_s`.
- Piper and Transformers.js keep separate ONNX Runtime instances.
- HF token lives only in `localStorage`; never in a `VITE_` var.
- The browser Cache API is per-origin.
