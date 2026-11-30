<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->

# Rune UI Master Plan — onspot (v1, 2026-12-01)

Drop this into `docs/prompts/rune-migration/00-master-plan.md`, or paste phases to agents one at a time. Grammar follows the existing `docs/prompts/` convention: numbered invariants, path-level tasking, acceptance gates, every phase leaves CI valid.

---

## §1 Mission

Split onspot into exactly **two UI drivers on one unchanged core**:

- **Mobile driver — Svelte + Tauri (today's app, unchanged).** Android now; this driver inherits the unslop/Ark-UI redesign. iOS whenever Tauri iOS is ready.
- **Desktop + web driver — Rune** (`github.com/anomalyco/rune`). Native GPU-rendered desktop app (macOS/Windows/Linux) plus a wasm32/WebGPU browser build, calling the core **in-process**. No Tauri, no webview, no IPC on these targets.
- The SvelteKit web build is retained as the **fallback for browsers without WebGPU** until the Rune web build's browser matrix proves out (decision point in R5).
- End state: desktop installers are built from the Rune driver; Tauri is retired from desktop (kept for Android); the core crates never change for UI reasons.

## §2 Read before acting

1. `AGENTS.md` (pointer — never edit) → `.agents/handoff/` memory, rules, references.
2. `docs/architecture/`: `BRIDGE.md` (transports, `EventSink`, error-code rule), `DRIVER-GUIDE.md` (driver rules + the Rune design note), `hexagonal-blueprint.md`, `platforms.md` (COOP/COEP per origin).
3. `docs/prompts/hex-arch-migration/00-master-strategy-prompt.md` — the origin of I1–I10.
4. Toolchain: bun 1.3.x, Node 22, Rust 1.77.2 MSRV, edition 2021. All five CI workflows must stay green on every phase.
5. Every new Rust file carries the SPDX header; docs in British English.

## §3 Framework facts (verified 2026-12-01 — re-verify at spike time)

- Rune is **pre-release**: no semver on crates.io (`rune-ui 0.0.0-dev.N` snapshots); the supported way is a git dependency pinned to a `dev` rev. `dev` is never rewritten, but APIs move between revs.
- The adopting workspace must add `[patch.crates-io]` entries at the **same rev** (currently: winit, sctk-adwaita, parley_engine, wgpu-hal, naga, accesskit_windows, accesskit_macos, accesskit_atspi_common). Rune ships `scripts/check_rune_pins.py` — borrow it into CI.
- Platforms per the README headline: macOS, Windows, Linux, **iOS**, web. **Android is not listed** — one reason mobile keeps Tauri/Svelte.
- The web target renders over **WebGPU**; OpenCode Desktop ships a wasm32/WebGPU browser build as proof. Desktop needs no WebGPU (wgpu uses Metal/DX12/Vulkan).
- Agent verification workflow: headless render → PNG (`--snap`), element tree (`--tree`), scripted input (`--script`). Production precedent: OpenCode Desktop on Rune (announced 2026-11-27, "early version"), native + browser.
- License: MIT — compatible with onspot's AGPL-3.0.

## §4 Non-negotiable invariants

- **I1 — Always shippable.** After every phase: `bun run check && bun run build`; `cargo fmt/clippy -D warnings/test --workspace`; boundaries/SPDX/coupling green; the mobile APK and desktop installers still build; the live web app still runs the Rust core.
- **I2 — Core purity unchanged.** No crate under `crates/` gains tauri/wasm-bindgen/js-sys/web-sys/reqwest/tokio/svelte deps (`check-boundaries.mjs` keeps enforcing). A driver depends only on `onspot-bridge`, the `onspot-ports` traits it implements, and domain types via the bridge.
- **I3 — One bridge.** `BRIDGE_VERSION = "bridge.v1"` unchanged; commands/events only from the catalog; the Rune driver dispatches in-process (the CLI pattern: implement `EventSink`, `Core::with_hosts`, `dispatch`). Error-code → copy mapping lives in the driver.
- **I4 — Mobile freeze during the move.** R0's relocations are mechanical: no behavior changes and no redesign edits in the same commits as path moves.
- **I5 — Rev-pin discipline.** Exactly one `RUNE_REV` marker in the workspace root `Cargo.toml`; the pin checker runs in CI; rev bumps are dedicated commits with migration notes in `.agents/handoff/memory/decisions.md`.
- **I6 — Verify headlessly.** Every Rune screen has a headless PNG snapshot and element-tree dump committed under `drivers/rune/driver/snapshots/`; CI re-renders and diffs. No screen ships on vibes.
- **I7 — Behaviour parity gate.** A Rune screen replaces its Svelte counterpart for users only after its checklist (states, errors, keyboard/touch, taken from the Svelte screen) passes. Byte parity is not required; behaviour parity is.
- **I8 — Never break the fallback.** The Svelte web build stays buildable and deployable until R5's swap decision completes; `_headers`/COOP/COEP semantics preserved per origin (Pages relaxes COOP for the Google popup — keep that).
- **I9 — Small commits; mechanical moves isolated. I10 — English** (British English in docs).

## §5 Target layout

```
drivers/
  mobile/
    app/                    # moved src/  (SvelteKit; #lib alias retargeted)
    tauri/                  # moved src-tauri/ (shell + plugins/speech + gen/android)
  rune/
    driver/                 # crate onspot-rune-driver
      src/views/            #   screens (shared desktop + web)
      src/theme/            #   tokens ported from the chosen hardware design
      src/core.rs           #   in-process core host: EventSink → runtime channel
      src/speech/           #   desktop feature: whisper-rs STT, sherpa-rs TTS (R1)
      src/bin/desktop.rs    #   native entry (feature "desktop")
      src/bin/web.rs        #   wasm entry (feature "web", wasm-bindgen)
      snapshots/            #   headless PNGs + element trees (CI-checked)
  cli/                      # unchanged
crates/  bindings/          # unchanged
```

## §6 Phases

### R0 — Land unslop, then the mobile folder (mechanical)

**Mission:** bank the UI work, then create the two-driver layout with zero behaviour change.

**Tasks:**
1. Maintainer decisions first: pick hardware design A–D (or explicitly defer — the designs stay at `/dev/hardware/`); approve deletion of `v0.2.4-rust.1`/`.2`; then merge `unslop` to main and delete `refactor/hex-arch-p0` (it equals main).
2. Move `src/` → `drivers/mobile/app/` and `src-tauri/` → `drivers/mobile/tauri/` in one mechanical commit series. Fix, exhaustively:
   - `package.json` `"imports"`: `#lib/*` → `./drivers/mobile/app/lib/*`; `tsconfig.json` include/excludes; `vite.config.ts` watch-ignore and `fs.allow`.
   - Nine scripts with literal paths: `check-boundaries.mjs`, `coupling-audit.mjs`, `spdx.mjs` (exemptions), `bridge-types.mjs`, `capture-golden.mjs`, `check-endpoint-parity.mjs`, `export-language-catalog.mjs`, `export-provider-catalog.mjs`, `repomix/bundle.mjs`.
   - Workflows: `android.yml` (rust-cache `drivers/mobile/tauri -> target`; `keystore.properties` path; the `tauri.conf.json` read path; the APK find path), `architecture.yml` (the `src/lib/core-client` diff gate → new path), `release.yml` (rust-cache path; the bundle glob survives if the workspace membership is kept), `cloudflare.yml`/`pages.yml` (keep `bun run build` semantics by repointing package scripts).
   - `drivers/mobile/tauri/tauri.conf.json`: `frontendDist` recomputed (`"../../build"`), before-dev/build command cwd assumptions; `src-tauri` path deps become workspace deps; regenerate `tauri android init` gen (`rootDirRel`) and commit it.
   - `app.css` Tailwind `@source not` roots; `sync-desktop-check.mjs` and the browser checks' expected static paths.
3. Gate: all five workflows green on main; desktop + Android bundles build; APK installs on the test phone; web deploys to Workers staging. No version bump.

**Acceptance:** the move commits' diffs show only path/config edits; every check green; handoff updated (state/tasks/decisions).

### R1 — Desktop speech ports (P9, driver-side)

**Mission:** native STT/TTS the Rune desktop driver can call, independent of the Tauri plugin (ADR-013 makes engines a per-driver concern; the plugin is currently the only native speech).

**Tasks:**
1. In `drivers/rune/driver/src/speech/` (feature `desktop`), implement `onspot-ports::{SttEngine, TtsEngine, AudioCapture, AudioPlayback}`:
   - STT: `whisper-rs` loading the same `ggml-small-q5_1` file the plugin downloads — port the download/SHA-256/atomic-rename logic from `plugins/speech/src/models.rs` (it is plain Rust).
   - TTS: `sherpa-rs` (sherpa-onnx native) loading the same Supertonic/Piper model files the web worker uses (catalog `assets[]` already carries URLs + hashes).
   - Audio: `cpal` capture/playback; 16 kHz mono frames for STT.
2. A native harness (`cargo test` + `examples/transcribe.rs`): French clips from `eval/` → WER within tolerance of the `stt-bench` web numbers; speak a French Supertonic voice; verify reuse of an existing model directory.
3. Mobile keeps the Tauri plugin; web keeps the WASM engines. Nothing else changes.

**Acceptance:** cargo tests green (incl. speech) on macOS + Linux runners; no core crate touched; boundaries green. Pin `sherpa-rs` by rev in the pin checker.

### R2 — Extended Rune spike (decision gate for R3+)

**Mission:** prove desktop window, web render, and packaging on one screen before committing to the port.

**Tasks:**
1. Pin `RUNE_REV`; hello screen; the desktop binary opens a window (macOS + Linux CI runners at least); headless `--snap` PNG committed to `snapshots/`.
2. Web: `wasm32` build renders over WebGPU in Chromium (verify CI feasibility; else a manual gate); implement the no-WebGPU detection page.
3. **Packaging proof (critical, easily forgotten):** produce one runnable installer per OS from a hello Rune app — Linux: adapt `packaging/` AppImage/deb scripts to a plain binary; macOS: DMG (`cargo-packager` or an `hdiutil` script); Windows: NSIS/zip via `cargo-packager`. Choose the toolchain here; record it in `decisions.md`.
4. Verdict doc `drivers/rune/SPIKE-VERDICT.md`: gaps found (IME/text input, fonts, DPI, a11y via accesskit, animation smoothness), browser matrix tested, packaging toolchain chosen, go/no-go for R3. The core needs nothing for any of this — if it does, that is a decoupling bug: file it, fix it in the core, rerun.

**Acceptance:** maintainer approves the verdict → R3.

### R3 — Rune desktop skeleton (read paths)

**Mission:** a daily-openable desktop app: boot, settings, history, insights.

**Tasks:** boot the core in-process (recipe: `src-tauri/src/core_bridge.rs` + `drivers/cli` — `RusqliteDriver::open` → `migrate` → `HostAdapters` → `Core::with_hosts` → `dispatch`); `EventSink` → mpsc → view state; screens: Settings (all rows), History, Insights, About; theme: port the `relief.css` tokens (card-stock scale, radii, motion) to a Rune theme; error-code → copy table (English first, i18n later — as today); keyboard nav + text fields (IME tested here); CI snapshots for every screen.

**Acceptance:** on a real machine, a settings change round-trips through the core and persists to the same `onspot.db` the Svelte app reads (interop proof); snapshots stable.

### R4 — Practice loop on Rune desktop (write paths) + packaging switch

**Mission:** the full practice flow, then desktop releases from Rune.

**Tasks:** mic via cpal → `AudioCapture`; record / stop-and-analyze / cancel against the practice state machine (`practice.*` commands); live `audio_level` + `stt_progress` events → UI; feedback panel from evaluation events; downloads UI (`language.download` with progress folding); usage monitor; voice picker. Then: `release.yml` gains a Rune bundle matrix building the chosen installers; ship both Svelte-Tauri and Rune desktop installers for one release; the following release retires the Svelte desktop installers (mobile APK untouched).

**Acceptance:** a full take (record → feedback → saved → visible in History) on macOS/Windows/Linux; installers smoke-tested on a **fresh profile** (the 0.2.4 lesson); release notes updated.

### R5 — Rune web driver

**Tasks:** wasm entry (in-process core via the bridge's wasm path — the `static/core-bridge` pattern becomes internal); JS host shims via wasm-bindgen externals reusing today's TS glue (transformers-cache, `onspot-tts-cache`, the OPFS sqlite worker) rather than rewriting them; PWA rebuilt for the new shell (manifest, service worker, install prompt — reuse `static/` assets); COOP/COEP per origin; deploy to a staging Workers route; browser matrix checklist (desktop browsers — mobile browsers keep the Svelte app); swap the default when the parity checklist passes; keep the Svelte web build reachable as the no-WebGPU fallback.

**Acceptance:** a practice loop completes in Chromium over WebGPU; PWA install works; the fallback page is verified on a no-WebGPU browser; Cloudflare deploy green.

### R6 — Mobile-only closeout

**Tasks:** the Svelte driver slims to its mobile + fallback-web role (retire code paths only it no longer needs, per the R5 decision record); `release.yml` drops the retired Tauri desktop matrix; `android.yml` unchanged; `DRIVER-GUIDE.md` gains the Rune driver section; README platform table updated; stable version bump.

**Acceptance:** CI green; APK ships; desktop installers are Rune-built; the two-driver story is documented.

## §7 Risks

| Risk | Mitigation |
|---|---|
| Rune API churn between revs | Pin + pin checker + dedicated upgrade sessions; Rune types stay behind `views/`/`theme/` |
| WebGPU browser coverage | Svelte web stays as fallback (I8); capability-gate page |
| Packaging without Tauri | Proven in R2 before any port work |
| OAuth loopback (Drive sync) is Tauri-managed state | R4 re-implements the OAuthBroker port for the desktop driver (port the `oauth.rs` loopback logic) |
| Two UIs drift | Behaviour lives in the core; per-driver copy tables; I7 checklists; snapshots |
| Audio glue (cpal device quirks) | R1 harness on real hardware; CI can only smoke it |
| Secrets | Rune desktop uses the OS keychain (`keyring` crate) or the CLI's file store — keys never reach the core |

## §8 Effort estimate

R0 1–2 sessions · R1 3–5 · R2 2–3 · R3 4–6 · R4 8–12 · R5 6–10 · R6 1–2 → **≈ 25–40 agent sessions**, the same scale as the P0–P8 migration, with R4 the heavy phase (its P4 analogue).
