# Rune web driver (R5)

Status: branch `r5/rune-web` from `dad9342` (R4 merged). The wasm shell builds; the web core client is next.

## Goal

Run the same Rune views in a browser over WebGPU, against the existing wasm core bridge, while
the Svelte web build stays available as the no-WebGPU fallback. Mobile keeps the Svelte/Tauri app.

## Shape

The native driver is split in two:

- **Portable:** `app`, `views`, `theme`, `languages`, `copy`, shared model types.
- **Native only:** `core_host` (SQLite, worker thread, filesystem), `host` (microphone, Whisper,
  Supertonic, rodio, ureq), `speech`.

The web build gets a small `web_host` that implements the same `Request`/`Reply` surface over
JavaScript:

- `dispatch(command, payload)` → the existing `static/core-bridge` module (`dispatch_wasm`).
- The page's `core-client` host answers SQLite/OPFS, HTTP, files, secrets, audio, STT and TTS, so
  the TS glue is reused rather than rewritten.
- Events arrive through the existing `init_core_wasm` callback and fold into the same `Reply`s.

The core stays in one wasm module. The Rune UI is a second wasm module in the same page; it does not
link `onspot-adapter-repo-sql`, whisper-rs, sherpa-onnx, rodio or ureq.

## Build

This host has no rustup or wasm std. `drivers/rune` pins toolchain 1.99.1 and `rust-src` is
installed, so the web build uses the same `-Z build-std=std,panic_abort` fallback as
`scripts/bridge-wasm.sh`, through a cargo shim passed to Rune's `scripts/web-build.sh`:

```sh
drivers/rune/web-build.sh --dev
```

It finds Rune under `$CARGO_HOME/git/checkouts` and supplies the build-std shim. Output:
`drivers/rune/target/web`.

`wasm-bindgen` 0.2.130 is already installed and matches `drivers/rune/Cargo.lock`.

## Steps

1. Extract `CoreError`, `HistoryEntry`, `OfflineBadge`, `APP_VERSION`, `Request`, `Reply` and the
   client surface into a portable module; make `app` depend on a `CoreLink` trait, implemented by
   the native worker and a new web client.
2. Target-gate the native modules and dependencies in `Cargo.toml`; add a `cdylib` target and the
   wasm `start` entry.
3. Add `web_host` over `js_sys`/`wasm-bindgen-futures`; map `Request`s to the existing bridge
   commands and `Reply`s from its events.
4. Reuse the page's `core-client` host for SQLite/OPFS, fetch, files, audio, speech and keys. Add
   a small page script that starts the Rune wasm after `init_core_wasm`.
5. Build the PWA shell (manifest, service worker, install prompt) from `static/`; add the
   no-WebGPU fallback link to the Svelte build.
6. Serve a staging route under the existing Cloudflare origin; run the browser matrix and the
   practice parity checklist.

## Acceptance (from the master plan)

- A practice loop completes in Chromium over WebGPU.
- PWA install works.
- The no-WebGPU fallback page is verified.
- Cloudflare deploy is green.

## Current state

- `drivers/rune/driver/src/model.rs` holds the portable model (`Request`, `Reply`, `CoreError`,
  `Snapshot`, `HistoryEntry`, `OfflineBadge`, `LanguageDownloadOutcome`, `MAX_RECORDING_SECONDS`)
  and the `CoreLink` trait; `core_host` re-exports it and `CoreClient` implements it.
- `core_host`, `host` and `speech` are native-only; the native crates are target-gated in
  `drivers/rune/driver/Cargo.toml`.
- `src/web.rs` exports the wasm `start` and a `WebCore` `CoreLink`: it boots
  `init_core_wasm`, calls `dispatch_wasm` for settings, history, insights, readiness and language
  planning, and forwards core events. The shell builds; the app boots with the compiled catalog and
  the default settings, then updates from the core.
- `drivers/mobile/app/routes/rune/+page.svelte` sets `globalThis.onspotSqlHost` from the
  existing `createCoreSqlHost`, loads `/rune/app.js`, and calls `installRuneBindings`
  (`lib/rune/bindings.ts`) before starting it. Build the static files with `bun run rune:web`
  (dev) or `bun run rune:web:release`.
- One core per page. `installRuneBindings` first adopts a `CoreClient` over the shell's
  `rune_dispatch` as the page's core client (`adoptCoreClient`), and only then loads the Svelte
  stores, so the helpers the page reuses (read-back and its speech cache, stored recordings, usage
  records, settings) reach the shell's core instead of booting the Svelte core over the same
  database. Their commands wait for `onspotCoreReady`; `web.rs` also hands every core event to
  `onspotCoreEvent`, and the page reloads the Svelte settings store on `settings_changed` so capture
  and read-back follow the learner's choices.
- The shell reaches the page through `globalThis` functions:
  - `onspotHostHandle` — the Svelte `createCoreHost`: microphone capture, speech-to-text, HTTP,
    files, device values, OAuth and language downloads.
  - `onspotKeyStatus`, `onspotKeyIds`, `onspotSaveKey` — the Svelte secret store. The shell learns
    only whether a slot holds a key and its hash (`keyIdOf`, the core's `key_id`); practice
    configure/start build the same `PracticeConfig` as native with that hash. The WebDAV username
    and password are two more slots there.
  - `onspotSyncLogin` — the stored WebDAV login, which the shell adds to its `sync.*` requests;
    the page's host answers the core's `http.sync`, `oauth.*` (Google's web sign-in) and
    `fs.save`/`fs.pick` (the browser's own pickers) for Export, Restore and Cloud sync.
  - `onspotSpeakText`, `onspotPlayRecording`, `onspotStopAudio` — the Svelte speech service, so
    the browser's Supertonic/ElevenLabs read-back is reused.
  - `onspotReadAccount` — the ElevenLabs subscription and DeepSeek balance probes, returned as the
    core's `AccountReading`; with the key hashes they complete the usage monitor's input.
- The `/rune/` route is served by the existing PWA. Its shell files (script, fonts, wasm) are kept
  out of the precache, so installing the app stays small, and the service worker keeps each one
  after its first use, so `/rune/` opens offline after one visit. The layout registers the worker on
  `/rune/` too, so a first visit there installs the app. `rune-web.sh` drops the shell's own
  `index.html`: on a static host it would shadow the SvelteKit route (no SQL host, no manifest).
  The Svelte web build at `/` remains the no-WebGPU fallback.
- `bun run test:rune-pwa` checks a production build (`bun run rune:web:release`, then
  `bun run build`) with `vite preview`: the first visit to `/rune/` registers the worker, Chrome
  reports the app installable (no installability errors), and after one controlled visit `/rune/`
  opens offline with its prompt loaded from the core.
- `bun run test:rune-web` uses a fresh Chrome profile, waits for the Rune canvas and the Practice
  screen, and fails on page errors, on a failed shell command, and when a second core loads
  (`/core-bridge/`). It then selects DeepSeek with a dummy key, answers the balance API itself, and
  waits for the balance in Rune's Settings. Last, a full take through Rune's controls: cloud
  speech-to-text, a tone from Chrome's fake microphone, Space to record and stop, Groq's endpoints
  answered by the check and every other outside request refused, until the corrected sentence shows
  (and each Groq call must carry the saved key as its bearer token). Headless Chrome falls back to
  the CPU renderer; `RUNE_CHECK_WEBGPU=1` runs the same check on the machine's GPU (WebGPU over
  Vulkan) and fails on a CPU fallback — it passes on this Linux host's Intel GPU, which is the
  plan's "practice loop over WebGPU" gate (CI runners have no GPU). On failure the check prints
  Rune's on-screen text; `RUNE_CHECK_SCREENSHOT=<png>` also saves a screenshot.
- The interface scale is stored under the Svelte zoom store's key (`onspot.ui-zoom.v1`), so both
  UIs share it; Rune applies it itself, and the `/rune/` route cancels the root layout's CSS zoom,
  which would otherwise scale the canvas a second time.
- The web shell starts from the default settings and the stored ones arrive as a reply; the app's
  `follow_settings` re-derives the language-data check, usage and offline badge from whatever
  changed, the same step a Settings edit takes.

## Known blockers

- Native crates must not compile for wasm (the split above).
- The TS core host must be reachable from the Rune page; the existing SvelteKit core client is the
  first host to expose, before a standalone page bundles it.
- The Rune web build needs the build-std cargo shim on this host.
- The snapshot harness (`Runtime`) is native; the web page needs its own headless browser check.
