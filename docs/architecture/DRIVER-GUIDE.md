# Driver guide

How to put a UI or a process in front of onspot's core. The working examples are
the web/desktop driver in `bindings/onspot-bridge` (`src/lib/core-client` on the
TypeScript side) and the headless CLI in `drivers/cli`.

## What a driver is

A driver is everything the core is not: it draws or prints, it collects input,
it owns a process lifetime, and it maps core errors to words a learner can read.
It contains no business rule. If a driver starts deciding whether a take is
silent, which prompt to show or when to sync, that rule belongs in the core.

## The loop

1. **Initialise once.** The web/desktop driver calls `system.init` with a
   `CoreConfig` (database location, stored settings, planted environment facts),
   the host adapters the platform provides (see `PORTS.md`) and an event sink.
   The response carries the current view snapshot.
2. **Paint from the snapshot.** Keep it as fallback state.
3. **Send commands.** `{ cmd, v, payload }` in, `{ ok, data }` or
   `{ ok: false, error: { code } }` out. Never retry a command that reports a
   domain error; it will report the same one.
4. **Update from events.** Replace the snapshot fields the event names; do not
   re-request the whole state after each command.
5. **Map errors to copy.** `error.code` → the sentence the current app shows.
   The mapping lives in the driver (see `BRIDGE.md`); the core never returns
   learner-facing prose.

## Host adapters

`onspot_app::HostAdapters` is what a driver hands the core at boot. Leave a
field unset when the platform cannot provide it; commands that need it answer
`bridge.unavailable` instead of panicking.

| Field | What it is | Who sets it |
|---|---|---|
| `history`, `settings`, `records` | The repositories over the driver's `SqlDriver` (`onspot-adapter-repo-sql`) | every driver with storage; the core wraps `history`/`records` to count sync-relevant writes |
| `database_file` | Whole-database export/replace | native drivers (rusqlite); the browser leaves it unset and the core uses `db.export_bytes`/`db.import_bytes` host calls |
| `sql` | The engine itself, when the driver hosts it | the browser, so a restored or synced-down database is migrated |
| `device` | Device-local values that never enter the database (usage ledger, sync revision) | the CLI (a JSON file); unset means the core asks the host with `device.read`/`device.write` |

Engines the core reaches through `host_request` events (the driver replies
with `core.host_reply`): `capture.*`, `stt.transcribe`, `tts.synthesize`,
`http.request` (add the key of the request's `provider` slot; honour
`timeoutMs`), `http.sync`, `fs.save`/`fs.pick`, `oauth.*`, `language.*`, and
the `device.*`/`db.*` calls above. Keys never cross into the core: requests
name a key slot and carry only a key hash (`keyId`) for the usage ledger.

## Per-platform transports

| Platform | Use |
|---|---|
| Web SPA | The wasm exports of `onspot-bridge`; events through a JS callback. |
| Tauri desktop/Android | Thin `#[tauri::command]` wrappers calling the same dispatcher; events through `tauri::ipc::Channel`. |
| CLI | Call `onspot-app` use cases directly; events are structured stderr lines. |
| Rune desktop | The bridge's native dispatcher on a core thread inside the app; events become replies the window polls. |
| Rune web | The bridge's wasm dispatcher inside the shell's own wasm; the page answers host requests. |
| Another language (FFI) | The same JSON envelope over a C ABI; the catalog is the contract. |

## A driver in a day: the CLI

The CLI is the smallest complete driver because it skips capture, STT and TTS
(a headless process has no microphone or speaker). It lives in `drivers/cli` and
is deliberately boring:

- `src/db.rs` opens `RusqliteDriver`, runs the shared migrations and builds the
  three repositories (`SqlSettingsStore`, `SqlHistoryStore`, `SqlRecordsStore`)
  over one `SqlDriver`. This is the host side of the SQL port, not a second
  schema.
- `src/http.rs` implements `HttpClient` with `reqwest::blocking`. It adds the
  provider bearer token driver-side from `CliSecrets`; the core only sees an
  `HttpRequest`. Requests run on a worker thread and the loop polls
  `CancelToken`, so Ctrl-C cancels an in-flight call.
- `src/device.rs` is the CLI `DeviceStore`: a JSON file beside the keyfile
  holding the usage ledger, so `evaluate` is paced and counted like the GUI
  (`main.rs` builds the core's `UsageLedger` and `RequestPacer` over it).
- `src/secrets.rs` is the CLI `SecretStore`: environment variables first, then a
  JSON keyfile (`--keys-file`, `ONSPOT_KEYS_FILE`, or the default under the
  config directory). Keys never enter the database, a prompt, an export or the
  event log.
- `src/settings.rs`, `src/sessions.rs`, `src/insights.rs`, `src/evaluation.rs`
  and `src/exports.rs` are thin calls into `onspot-app` use cases. They contain
  no evaluation, merge or export rule.
- `src/main.rs` parses the small command set and prints results. There is no
  Svelte, no Tauri and no node.

The CLI exposes: `settings get/set`, `sessions list/show`, `evaluate`,
`insights`, `export session --format md`, and `export database --out`. The
integration tests in `drivers/cli/tests/cli.rs` run the binary against a
temporary database, a stub HTTP server and a ctrl-c cancellation.

### Adding a command

1. Add the use case in `crates/onspot-app` (or reuse one), with ports for any
   I/O. No driver-specific types.
2. Add the handler in `bindings/onspot-bridge` so web and desktop share it.
3. Regenerate the TypeScript types with `bun run bridge:types`; never hand-edit
   `src/lib/core-client/types.gen.ts` or `bindings/`.
4. Add a thin CLI subcommand only if the process needs it.
5. Add a cross-driver test. The CLI must produce the same core request and
   result as the GUI for the same input.

## Events and types

- Events are additive and named in `docs/architecture/BRIDGE.md`. A driver that
  does not know an event ignores it.
- Command payloads and generated response types are the contract. The catalog
  in `bindings/onspot-bridge` is the source; `scripts/bridge-types.mjs` writes
  `src/lib/core-client/types.gen.ts` and `src/lib/core-client/bindings/*.ts`.
- Every command has `v`, starting at 1. Adding an optional field is not
  breaking; removing or renaming one is. The toggle-era `VITE_CORE_BACKEND` and
  its command versions were removed in P8.

## Rune driver

`drivers/rune` is a second UI over the same core, written in Rust with
[Rune](https://github.com/anomalyco/rune) for desktop windows and desktop
browsers (WebGPU, with a CPU fallback). Phones keep the Svelte driver. It is
a driver exactly as the CLI is: it boots the core, paints the snapshot, sends
commands, follows events and maps codes to copy. Nothing in `crates/` or
`bindings/onspot-bridge` changed to make it possible.

- **Workspace.** A nested Cargo workspace with its own toolchain
  (`rust-toolchain.toml`) and one pinned Rune rev; `check_rune_pins.py`
  verifies the pins on every bump.
- **Layout.** `app.rs` holds the `State` and the view; `views/` draws each
  screen from it; `model.rs` is the portable `Request`/`Reply` model behind the
  `CoreLink` trait; feature folders such as `data/` (backup, restore, sync) own
  their state and the requests they send. `copy.rs` maps every error code to
  the learner's words.
- **Desktop host.** `core_host` runs the core on its own thread and answers its
  host requests on worker threads: Whisper speech-to-text, the Supertonic
  voice, microphone and speakers, HTTP over `ureq` (`http.request` and the
  binary `http.sync`), `fs.save`/`fs.pick` (the window asks with the native
  dialog first and sends the chosen path with the request), and `oauth.*`
  (Google's loopback flow with PKCE). Keys, the Google refresh token and the
  WebDAV login live in the system keychain.
- **Web host.** `web.rs` boots the bridge's wasm core inside the shell, and the
  page answers host requests by reusing the Svelte host (`lib/rune/bindings.ts`,
  `docs/architecture/RUNE-WEB.md`).
- **Device values.** The interface scale belongs to the device, never the
  database: `onspot-device.json` beside the desktop database, or the Svelte zoom
  store's `localStorage` key on the web.
- **Verification.** Tests drive the app headlessly through its real runtime and
  an in-memory database (`app_tests.rs`); `snapshots.sh` renders every scene to
  a PNG and an element tree, and `--check` compares the trees (locally: text is
  laid out with the system font). CI (`rune-checks.yml`) runs fmt, clippy for
  both targets and the tests; `bun run test:rune-web` checks the web shell in
  Chrome.

## C ABI / FFI (design note only)

A non-Rust, non-web driver uses the same JSON envelope over a small C ABI:
`onspot_init`, `onspot_command`, `onspot_subscribe` and `onspot_free`. The
bridge owns the `extern "C"` exports, the caller owns the strings, and every
call returns an owned JSON result or an error object. The command catalog is the
contract; do not define a second schema in the FFI layer.

## Where to start

- Contract: `docs/architecture/BRIDGE.md`
- Capabilities and their adapters: `docs/architecture/PORTS.md`
- Why the layering exists and what must not leak: `docs/architecture/hexagonal-blueprint.md`
- Live example: `drivers/cli/`
