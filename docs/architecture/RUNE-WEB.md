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
  existing `createCoreSqlHost` and loads `/rune/app.js`. Build the static files with
  `bun run rune:web` (dev) or `bun run rune:web:release`; then `bun run test:rune-web`
  checks that Rune's canvas renders in headless Chrome.
- `web.rs` answers the core's `HostRequest` events through `globalThis.onspotHostHandle`, which the
  Svelte `createCoreHost` supplies: microphone capture, speech-to-text, HTTP, files, device values,
  OAuth and language downloads reuse the existing TS glue. Key status/save use the Svelte secret
  store; practice configure/start now build the same `PracticeConfig` as native.
- Read-back uses the Svelte speech service (`speakText`, `playStoredAudio`, `stopAudio`) through the
  same JS globals, so the browser's Supertonic/ElevenLabs path is reused.
- The usage monitor now calls `usage.snapshot` with the resolved settings and keyless ids, so the
  core's ledger meters render; the ElevenLabs/DeepSeek live account probes still need a JS bridge.
- The `/rune/` route is served by the existing PWA; its large wasm shell is excluded from the
  precache so installing the app stays small. The Svelte web build at `/` remains the no-WebGPU
  fallback.
- `bun run test:rune-web` uses a fresh Chrome profile, waits for the Rune canvas and the Practice
  screen, and fails on page errors (headless Chrome falls back to the CPU renderer).

## Known blockers

- Native crates must not compile for wasm (the split above).
- The TS core host must be reachable from the Rune page; the existing SvelteKit core client is the
  first host to expose, before a standalone page bundles it.
- The Rune web build needs the build-std cargo shim on this host.
- The snapshot harness (`Runtime`) is native; the web page needs its own headless browser check.
