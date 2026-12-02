# Decisions

## R4 cloud read-back and installers (2026-12-02, branch `r4/downloads-and-voices`)
- **Cloud read-back lives in the driver, as in Svelte.** The core's `SpeechPiece` carries only
  text, language, local voice id and mode; the Rune host keeps the latest `AppSettings` and
  chooses ElevenLabs or the OpenAI-compatible endpoint from `ttsCloudProvider`. No provider,
  endpoint or key reaches the core (I3).
- **MP3/WAV, not the web's Opus.** rodio decodes MP3, WAV and Vorbis only, so ElevenLabs is asked for
  `mp3_44100_128` and the OpenAI-compatible path asks for `mp3`, retrying `wav` on 400/415/422 (some
  self-hosted servers only speak WAV). The Svelte web cache can keep Opus; the desktop cache cannot.
- **Cloud speech calls are counted like the web's.** A successful Groq transcription records its
  audio seconds and a successful cloud synthesis records its UTF-16 characters, both directly
  through `Core::usage_ledger()` (the `usage.record_call` work without a second RPC). A keyless local
  speech server is bucketed as `no-key`; failed calls are not counted.
- **Native OS packaging, not `cargo-packager`.** Linux uses `dpkg-deb`/`appimagetool`, macOS
  `hdiutil` + ad-hoc `codesign`, Windows `Compress-Archive` + NSIS when present. This keeps the tool
  list on each runner visible and avoids a new cross-platform packaging dependency; the installers
  are built on their own OS.
- **Artifacts are `onspot-rune_*`; app id stays `app.onspot.desktop`.** A preview and the Svelte
  bundle can share one release without overwriting a name, while both drivers read the same
  config folder and `onspot.db` for the interop gate.
- **Preview workflow only for now.** `.github/workflows/rune-desktop.yml` is manual, builds all
  installers and uploads Actions artifacts; it does not touch `release.yml` or publish. Shipping
  both installer families (and later retiring the Svelte desktop ones) is the maintainer gate.
- **Both versions ship side by side (maintainer, 2026-12-02).** The desktop version is the Rune
  driver; the mobile version stays the existing Svelte/Tauri APK (and the web build remains the
  no-WebGPU fallback). R6 slims the Svelte driver to mobile + fallback-web and may retire only the
  Svelte *desktop* installers; the Android APK and web build are not retired. Release notes and the
  README download table must keep offering both the desktop and mobile versions.

## R4 host and keys (2026-12-01, branch `r4/practice-loop`)
- **The bridge's RPC ports, answered natively.** No core change for practice: `practice.configure`
  installs RPC ports; the Rune host answers `HostRequest`s in-process (one bridge, I3). Replies come
  from other threads because the core thread blocks while it waits.
- **Keys live in the OS credential store** (Keychain, Credential Manager, Secret Service via
  `rune::credentials`), never in the database or the core; the usage ledger counts by `key_id`.
- **The device file is shared with the CLI** (`<config>/onspot/device.json`), so both drivers count
  one budget per key on a machine.
- **Explanation markup uses the core's parser** (`onspot-adapter-llm-openai::explanation`) instead of
  a third implementation.

## R1 speech engines (2026-12-01, branch `r1/desktop-speech-ports`)
- **Plan fact corrected: native Piper cannot load the web's Piper files.** The catalog points at
  rhasspy `.onnx` files that sherpa-onnx rejects (no sherpa metadata, needs espeak-ng data); the
  web phonemises in JS. Native Piper needs sherpa's converted `vits-piper-*` assets added to the
  catalog with hashes. Until then a Piper voice reads with the language's Supertonic voice.
- **Prebuilt only.** sherpa-onnx comes from the official crate's release download (shared); only
  whisper.cpp builds from source, as the Tauri plugin already does.
- **One models folder.** The Rune driver reuses the Tauri app's `<data>/models/` (Whisper) and adds
  `models/supertonic/`, so a learner never downloads the same weights twice.
- **rodio for both directions.** Rune's own `Recorder` is macOS-only and `AudioOutput` Linux-only;
  rodio 0.23 (cpal) covers capture and playback on every desktop.

## R3 Rune driver shape (2026-12-01, branch `r3/rune-desktop-skeleton`)
- **`src/core_host/`, not `src/core.rs`.** The plan's name would shadow Rust's `core` crate inside
  the driver; the folder holds `database`, `reads` and `worker`.
- **The core runs on its own thread.** Rune forbids file I/O on the UI thread during frames and
  every command may touch SQLite. Requests are answered in order (a settings write is never dropped
  for a newer one, unlike `rune::Latest`); boot reads only settings and the language list.
- **Same database as the Tauri app.** `<config dir>/app.onspot.desktop/onspot.db` via `dirs`, as the
  CLI resolves it; `--db`/`ONSPOT_DB` override. Headless runs default to an in-memory DB so
  snapshots and scripts never touch a learner's file.
- **rune-kit for every control** (Sidebar, Select, SegmentedControl, Switch, TextInput, Button), at
  the same `RUNE_REV`, `default-features = false`. The study-desk look comes from a `Kit` built with
  `Kit::from_palette_focus` and overrides, plus a driver `Desk` for sheets and relief shadows.
- **Typed reads over bridge JSON.** Where the core type deserialises (`AppSettings`, `Catalog`,
  `InsightsData`, `OfflineReadiness`) the driver decodes it; `history.list` gets a private mirror.
- **Support groups are mirrored, not shared.** `languages.rs` copies the Svelte
  `languageSupportTier`; moving it into `onspot-language` for both drivers is a follow-up.
- **Driver version = product version** (0.2.4), set in `drivers/rune/driver/Cargo.toml`; no
  version-sync script exists, so a release bump must touch it too.

## L1 truth gates without demotion (2026-12-01, branch `l1/truth-gates`)
The plan's L1 gate says the 32 generated "approved" languages must be honestly demoted to
`candidate`, and the 2026-12-01 decision above says all 35 stay selectable with approvals and
options unchanged. The later maintainer decision wins:
- **No approval demotion or offering change.** L1 adds machine-checked truth instead of changing
  the candidate set: evidence paths exist, hashes/URLs are valid, local flags agree with model
  references, defaults resolve, LLM decisions are real provider models, and coverage tiers hold.
- **Evidence is a path, not prose.** Parenthetical notes are removed from `evidence` arrays (the
  explanatory prose stays in `decidedBy`), so `catalog:verify` can resolve every entry.
- **Download sizes are measured.** `catalog:measure` records live bytes from Hugging Face and
  unpkg; the legacy `languages.json` is regenerated from the TypeScript registry so L0 parity
  remains exact.
- **BUG-003** is fixed at the display layer: an approved voice reads "Approved", not
  "Listening-tested", because approval status names a decision, not a listening test.
- **CI split.** Per-push CI runs `catalog:verify` (offline); a weekly workflow link-checks the
  downloadable assets (network).

## Keep every language selectable; group the picker (2026-12-01, branch `l1/language-support-groups`)
The maintainer, after seeing the proposed L1 demotion: "i want all 32 to be selectable and have all
supports and the option of languages in the app dosnt change, only their classification changes",
with the picker grouped as full support, offline + online support, and only online support.
- **No demotion.** `OFFERED_LANGUAGES`, approvals, local flags and voice lists stay as they are.
  All 35 languages remain choosable; the 32 generated languages are not hidden or disabled.
- **Classification is derived, not stored.** `languageSupportTier()` reads the existing language
  approval, STT approval, default-voice approval and local flags. No catalog/JSON/approval edit is
  needed, and the classification moves automatically when reviews change.
- **Group rule.** `full` = local STT/TTS/correction and approved STT + default voice; `hybrid` =
  local STT present (including pending reviews); `online` = no local STT (Persian). The picker
  shows the three sections in that order; the instruction-language picker keeps its flat list.
- **This supersedes** the earlier L1 approval to keep only French/Japanese/Persian and demote the
  other 32.

## L0 language catalog shape and parity (2026-12-01, branch `l0/language-crate`)
- **Shared STT rows, per-language reference.** `catalog.json` stores
  `shared.sttModels["whisper-small"]` once and each language carries `stt.localModel` (null for
  cloud-only Persian). The loader resolves that reference into the public `LanguageStt.local`
  and still fills `LanguageStt.models` from the shared row so the legacy exporter/planner sees
  the old shape.
- **Supertonic is authored once per language.** A voice spec is
  `{ "engine": "supertonic", "language": "ar" }`; Rust expands it into the ten F1–F5/M1–M5
  voices with shared files and approval. The 310 duplicated rows are gone from the source.
- **Piper facts stay split where they are shared.** The Piper base URL and sample rate are
  top-level shared facts; Piper-plus G2P (URL, bytes, transfer bytes) is shared. Each voice keeps
  its own path/id/approval/profile because those are genuinely per voice.
- **Parity is exact, not sampled.** The test rebuilds the legacy `languages.json` and compares
  every object/array recursively; missing and extra keys and length mismatches fail. Whole-number
  `f64` values use a private `number` serializer so `500` stays `500`, not `500.0`.
- **Ready types are generated but not bridge commands yet.** `Readiness`, `LlmReadiness` and
  `OfflineReadiness` produce per-type binding files; `types.gen.ts` stays on the same 67-type
  list because the bridge does not expose them until L3.
- **Legacy files stay for L0.** `crates/onspot-app/assets/languages.json` and the hand-written TS
  registry remain; L2 flips codegen and L3 makes the command live. L0 only proves the new crate
  can reproduce the old data.

## R0 path corrections and branch name (2026-12-01, branch `r0/mobile-restructure`)
- **Branch** renamed from `rune/r0-mobile-layout` to `r0/mobile-restructure`: R0 moves the
  existing Svelte/Tauri mobile app; it does not put Rune on mobile. Rune desktop lives in
  `drivers/rune/` in R3–R4.
- **Plan correction:** Plan A §6 says `tauri.conf.json` `frontendDist` becomes `../../build`.
  From `drivers/mobile/tauri` the repo root is three levels up, so it is `../../../build` (and
  `$schema` is `../../../node_modules/...`). The plan's literal path is wrong; the moved config
  is correct.
- **SvelteKit source root:** used `files: { src: 'drivers/mobile/app' }` instead of overriding
  every `files.*`; SvelteKit 3 supports it (deprecated). The watcher ignores the Tauri shell so
  Rust/Gradle writes do not reload the page.
- **Tauri hook cwd:** `beforeDevCommand`/`beforeBuildCommand` are objects with `cwd: "../../.."`;
  Tauri resolves the hook `cwd` after `set_current_dir(tauri_dir)`, so `../..` would land in
  `drivers/`, not the repo root.
- **Two pre-existing gate fixes:** the dev storage check now expects schema 13 (migrations
  reached 13; it still asserted 12), and `PermissionsPrompt`'s `allowButton` starts `null` so
  `bind:ref` is legal with `Button`'s `$bindable(null)`.
- **Tauri auto-discovery:** the CLI finds `drivers/mobile/tauri` from the repo root (lookup depth
  3; one tracked `tauri.conf.json`), so `bun run tauri ...` needs no `--config` or path.

## Keep the live theme; reject the hardware designs (2026-12-01, R0)
The maintainer, answering R0 step 1a: "i dont like any of the designs at hardware/ . i prefer the
current live theme over them all".
- **No hardware skin is adopted.** Designs A–D (`FlatDraft`, `BakeliteNickel`, `AmpFaceplate`,
  `LetterpressBrass`) stay rejected; the `ui/` parts keep their current live styling, and the
  existing tokens (`src/app.css`, `src/relief.css`) remain the look.
- **`/dev/hardware/` is left in place as a dev-only sheet** until the maintainer asks for it to be
  removed. It is never mounted by the product layout.
- **R3's Rune theme port follows this decision**: it ports the existing tokens, not a hardware
  design. This supersedes the earlier "Maintainer picks a hardware design at `/dev/hardware/`"
  task in `memory/tasks.md`.

## Ark UI for every part, neo-svelte removed (2026-11-23, branch `unslop`)
The plan `docs/prompts/claude_plan_ui_fix.md` approved only a select pilot; the maintainer then said
"i authorise you for all components, we are shifting to ark ui 100 percent" and "i dont just want to
replace neo but use ark ui as the basis for all components used in the svelte frontend".
- **Ark over Bits and Flowbite** (the plan's table): a shared engine (Zag) with a team behind it,
  parts Bits lacks (Toast, PasswordInput, Drawer, AngleSlider), and a positioning hook
  (`positioning.updatePosition`) that lets one module place every floating part right under the
  interface scale. Flowbite ships its own look; Melt has no menu builder.
- **By component type, not by page**: four agents each owned one type across every file (buttons
  and surfaces, floating parts, form controls, disclosure parts), then the lead removed the theme
  provider, the `app.css` bridge, `neo.ts`, `neo-depth.css` and the packages.
- **The zoom hook**: `ui/positioning.ts` runs Zag's own update first (it keeps Zag's observers
  alive), then places the part with the zoom-aware floating-ui maths from `utils/floatingZoom.ts`
  and writes `--x`/`--y`. Selects at zoom 0.8–1.5 on desktop and phone: 0px off screen in 24/24
  cases (neo: 1px off at phone 150%), the list 6px × zoom from its field, opening in 29–156ms (neo
  46–335ms).
- **Ark has no button, card or divider**: `ui/Button` is plain HTML that composes as an Ark
  `asChild` target; cards, tags and dividers are plain elements. Toggle keys are Ark Toggle /
  ToggleGroup.
- **The phone Feedback sheet stays our own** (`gestures/swipeToDismiss.ts`, `sheetMotion.ts`):
  Ark Drawer cannot be the desktop's pinned panel, settle at the finger's release speed, ignore the
  mouse, give way to the stats sheet's and the severity swipes, or let the bar's keys pull it up.
- **The database restore picker stays the core's** (`restore.pick` through the host), not Ark
  FileUpload; the History and Data JSON pickers are `ui/FileButton` (Ark FileUpload).
- **Looks were not carried over**: midway the maintainer said "i hate the current look of the
  buttons and components" ("generic shapes, too many boxes, looks hella ai generated … bare bones
  html and css"), so the parts carry placeholder styling from the tokens, and behaviour was kept
  exactly. The attempt cards stayed pixel-identical (0 changed pixels across 48 crops).
- **Bundle** (production build, app only, gzip): JS 900 → 913 KiB, CSS 70 → 49 KiB, total −8 KiB.

## Controls as hardware on paper (2026-11-23, open)
"i wanted neumorphic components like on guitar amps, a mix of neumorphism and skeuomorphism, it
goes really well with the study diy paper textures"; of the first draft: "i somewhat like the
neumorphism of it … the skeuomorphism is not really that good … looks like early skeuomorphic design
… i want more texture … looks like something made with adobe flash player"; then "keep showing me
new designs in hardware section until i decide on one".
- This reverses the unslop pass's "relief is card stock, not neumorphism" for controls: that was my
  reading of "AI slop", not theirs.
- Designs live side by side at `/dev/hardware/` (`src/routes/dev/hardware/designs/`): A first draft
  (kept for comparison), B bakelite & nickel, C amp faceplate, D letterpress & brass. Each part is
  built as the object is (a cap on side walls sinking into a housing, one light from the top left)
  with material textures from `scripts/textures.sh` (`--tex-grain`, `--tex-mottle`,
  `--tex-brushed`, `--tex-spun`: grey centred on 50%, blended soft-light/overlay).
- Once one is chosen, its skin goes into `src/lib/components/ui/` (the parts expose the hooks:
  `data-variant`, `data-shape`, `data-pressed`, `data-state`, `[data-part='cap']`, a lamp span).

## About page restored (2026-11-23)
"i had handcrafed the about section, i want that back. the only problem that had was the github card
was buggy". The pre-unslop page is back (`refs/unslop/baseline`), with its original soft sheet
shadow, emboss and badge relief pinned on the page. The GitHub card's bugs, measured: its lift slid
it out from under the pointer (and the hero's tilt did too), so hover flickered at its bottom edge;
its shine was a rotated, blurred box whose straight sides drew a hard line across the card; a tap
left it lit on phones. Now the hover comes from a still wrapper whose hover zone reaches 10px past the
card, the shine is a diagonal gradient over the whole face, and hover looks need `(hover: hover)`.
One line of its copy is inaccurate ("the cloud speech provider you choose": Groq is the only one);
left as written, flagged to the maintainer.

## Unslop pass (2026-11-22, branch `unslop`)
The maintainer: "a lot of the sections in the app are sloppy. it looks like ai generated slop. i like
the attempt cards that i made … and the scrolling animation of the attempt cards", "remember our brand
theme tho, paper texture, arts and crafts diy theme, sticky notes … journal book … a study session",
and "unslop things behind progressive disclosure like drop down menus, pop up modals, expanding
things". Method: the unslop skill (github.com/heydamir/unslop, CC BY 4.0, by Damir Sokolovsky).
- **Direction.** World: a study desk mid-session (lined exercise book, index cards, sticky notes,
  masking tape, pencil, red pen, highlighter). Character: studious, handmade, unhurried. Moments: the
  attempt card (the reference, untouched); History as an exercise-book index; Insights as the
  teacher's notes; About's one paper collage; Settings has none (a quiet notebook form).
  **Signature: masking tape** (`.masking-tape`), once per page on its one primary sheet.
- **Relief is card stock, not neumorphism** (supersedes "stronger concave/convex", 2026-09-24):
  `src/neo-depth.css` is hand-written now: lit top edge + 1px lip + ≤6px shadow for raised, a shallow
  inset + hairline for wells. Still raised and recessed, no longer soft pillows.
- **No frosted glass**: every neo blur variable is `none`, cards are opaque `--card`, dialogs dim
  the page. `--sheet-frost` is gone.
- **Corners by size**: tag/tooltip 4px, control 6px (neo's `rounded` resolves here), sheet/menu/toast
  8px, dialog 12px. The attempt stage keeps neo's round keys (`.attempt-stage` restores the capsule).
- **Light controls are paper**, not sea-glass (`--control #e9e3d6`, ink text). Accent budget: the
  current nav key, the selected segment/toggle, the one primary action (`.primary-action`), the record
  button. Not links, counts, tags or empty states. Focus ring is ink, so teal never means "focus".
- **Exam's status red is a darker brick** (`#9b2c1c` / `#f6a796`) so an error never equals the
  Exam accent.
- **Section names are sentence case** (`.section-label`); `.eyebrow` (uppercase tracked) survives only
  as the attempt card's printed field labels.
- **One confirm dialog** (`ConfirmDialog.svelte`), one logo (`AppLogo.svelte`, one ink, no disc or
  glare, as `brand-assets/v2/README.md` says), one plural helper (`utils/plural.ts`), switches are
  neo's `NeoSwitch` (`SettingToggle`).
- **Kept on purpose**: the Practice glare (the maintainer's idea, 2026-11-06), the paper texture, the
  attempt card and stack animation, the feedback panel's taped notes and severity card stocks.
- **Practice**: the mode switch shows only in a new session (the session line names a fixed mode);
  the phone's Feedback key and the desktop bookmark both count **errors only**; the card's "…" menu
  shows one "Voice" row that opens the voices in place (14 French voices overflowed a phone).
- **Menus never reverse** when they open upward (`flip: false` in `neo.ts`), so a phone menu keeps
  the desktop order (Delete stays last).


## Phone audit fixes (2026-11-22)
- **Model text is folded at the reply boundary** (`llm-openai/typography.rs`): U+2010/U+2011 → `-`
  before any parser sees it; migration 13 folds saved replies once. Dashes are kept.
- **History's rename and delete go through the practice controller** when one is installed, so
  the open session follows; the core no longer awaits a mic release with no take in progress.
- **A Feedback card's heading is core work** (`CorrectionView.title`, flattened into the
  correction): a category word is dropped only as a tag (`Grammar: …`, or a label that is only
  metadata). The TS rule is deleted.
- **No transition suspension on theme switch.** A bare switch starts no transitions any more, and
  the class cost a second full restyle; touch screens switch without a view transition.
- **Feedback is a sidebar on a phone on its side** (`practice/layout.ts`; CSS repeats the
  condition with MQ4 `or`/`not`, marked `SIDEBAR_LAYOUT`); it opens by default only from 1024 px.
- **Discard asks after 3 s** (`DISCARD_WITHOUT_ASKING_SEC`); shorter takes go at once.
- **Unspaced scripts gloss with the page's words** (UTF-16 spans from `Intl.Segmenter`) rather
  than ICU4X in the core, which would add its CJ dictionary to the wasm core.
- **Kept as they are**: the 36 px touch floor (your decision; 31–32 px at 90 % scale), levels
  A2–C1 (the prompt Worker validates them), Regex search and the UI sandbox link (your features),
  restoring a session's languages on open (2026-11-08 decision).

## Linux smoothness fixes (2026-11-21)

The maintainer: "fix all the issues" from the Linux audit (`references/bugs.md`), and "our codebase
is now rust not typescript so dont go and try coding in ts". Logic went to Rust; the Svelte/CSS view
layer (which WebKit animates, and which Rust cannot reach) got view-only changes.
- **Power-saver stays honoured.** WebKitGTK halves its frame rate under the OS power-saver profile
  and has no opt-out; the app does not fight a system power choice. Every fix below makes frames
  cheap enough that 30 fps is at least even.
- **No transitions during a theme switch** (`html.theme-switching`, `theme.svelte.ts`): one switch
  started 7,316 colour transitions. The theme icon is two icons shown by `dark:` CSS, not a keyed
  `{#key}` fade (Svelte's `fade` read the computed style of the whole freshly themed page).
- **Moving cards never change paint properties.** The take stack's per-frame `box-shadow` (it
  repainted the whole card each frame) became two fixed shadow layers crossfaded by opacity
  (`CardPose.lift`); blur/brightness stay (the compositor applies them). Transcript words have no
  transitions, and their hover padding is cancelled by a negative margin (punctuation sits against
  its word).
- **The mic level is not practice state.** `micLevel` is its own store on `PracticeSession`; in the
  practice store it re-ran every reader 25×/s. The waveform scales as one element.
- **The glare drift is stepped, not animated** (`slowDrift.ts`): its CSS animations stay paused and
  their clocks move twice a second (≈1 px steps on a soft blob). The `:has()` tooltip pause rule
  went with it.
- **Desktop Feedback panel: slide and reflow are sequenced** (`coachShown`, `coachColumnOpen` in
  `PracticeScreen`): close slides out then gives the column away; open takes the column then slides
  in. Phones/tablets unchanged.
- **Paper textures: IndexedDB (`idb-keyval`), rendered at screen size.** The Cache API rejects
  `tauri://`, so desktop never kept a texture; screen-size rendering means maximise never renders.
  World-size uniforms are only sent when set.
- **Provider failures are worded in Rust.** `onspot_app::providers::{provider_said,
  failure_message}` (moved from `llm-openai`, now also reading ElevenLabs' `detail.message`);
  webview engines (Groq STT, ElevenLabs/OpenAI TTS) ask the core via `providers.failure_message`.
- **The Linux shell reloads a page whose web process died** (`src-tauri/src/page_recovery.rs`, up to
  3 reloads a minute); the window used to stay blank.
- **`title` hints are app tooltips** (`TitleTooltips.svelte`): the title moves into one shared
  NeoTooltip while hovered (no engine tooltip), and comes back on leave. Touch is left alone.
- **No native `prompt`/`confirm` anywhere**: History renames and deletes in NeoDialogs.
- **Not changed, by design:** modal dialogs (neo `showModal()`) keep the window bar inert; toasts may
  briefly cover content; the `derived_inert` warning comes from neo-svelte 1.2.0's notification exit
  transition, not app code.

## Migration completion (2026-11-16)

- **ADR-011:** the usage ledger and the LLM rate-limit pacing live in `onspot-app`, one per `Core`;
  `onspot-adapter-llm-openai` depends on `onspot-app` (still inward). Device-local values go through
  the new `DeviceStore` port, under the keys the web driver already used.
- **ADR-012:** one database connection per runtime; the core owns every query, the migrations and the
  sync content revision (repositories wrapped so prompt/session/take writes count).
- **ADR-013:** speech engines stay behind the host; the never-used `native-stt` stub is removed.
- **Key slots, not hosts:** an endpoint's `provider` names which stored key the host adds; a URL
  never decides which key is sent.
- **Dev harnesses live on `/dev/` routes**, never in the product layout (constraints: no test-only
  branches in product routes).

## P8 follow-up: prompt generation and legacy import live in Rust (2026-11-15)

- **Prompt-topic generation moved, not the fallback.** `llm-openai::prompt_topic` owns the
  system/user prompt, JSON parse, title/text/word caps, script check and recent-topic check.
  The bridge supplies it through an LLM-backed `PromptSource`; the host `prompt.write` RPC and
  the unused `evaluation.evaluate` RPC are removed. Catalogue candidates still cross the
  boundary as data. `PracticeConfig.llmConfigured` is driver-computed because only the driver
  knows whether a key is present; the core uses it to skip a request that would return 401.
- **Language scripts are exported data.** `scripts` was added to the TypeScript language
  registry and flows into `assets/languages.json`, so `couldBeWrittenIn` is a Rust function over
  the catalogue (`onspot-dsp::text_language`) instead of a second TS copy.
- **Legacy JSON import is a core use case.** `onspot-app::legacy_import`, exposed as
  `restore.legacy_json`, parses and merges format-1 backups through the repositories. The driver
  only reads the file and supplies `now`; settings are reloaded driver-side when the result says
  any were imported.
- **Nothing depends on `deprecated/` (user directive, 2026-11-16).** The former "historic capture
  exception" is gone: `scripts/capture-golden.mjs` regenerates only the fixtures whose TypeScript
  source is still live (history search, capWords, sameWords, usage format, sentence chunks). The
  fixtures of retired TypeScript are frozen P0 captures that the Rust tests replay; nothing
  rebuilds them. CI, scripts and the build would pass with the folder deleted.
- **GitHub language stats:** `.gitattributes` marks `deprecated/` not detectable, the ts-rs
  bindings and `src-tauri/gen/` generated, and `prototype/` documentation, so Linguist counts the
  shipping code (Rust largest).

## P8 cutover: legacy TypeScript is archived, not deleted (2026-11-14)

- **User directive:** when P8 removes the legacy paths, move the TypeScript modules into the
  top-level `deprecated/` folder instead of deleting them. Use `git mv` and mirror the original
  path (`deprecated/src/lib/stores/practice.ts`, `deprecated/src/lib/adapters/llm/...`), keeping
  the SPDX headers and history. The folder is outside `src/`, so Vite, `svelte-check` and
  `tsconfig` do not compile it; its `#lib`/`$lib` imports are intentionally left dangling.
- **Live code must not import from `deprecated/`.** P8's "zero references" gate becomes zero
  imports/references from the live tree (and `scripts/check-boundaries.mjs` should reject a
  `deprecated/` import), not zero files on disk. Tests and scripts must point at `core-client`,
  never at the archived copies.
- **Archival is not a fallback.** `VITE_CORE_BACKEND` and the legacy branches still go away, so
  the archived code is frozen reference material; delete it only after a later release proves the
  cutover. The empty `deprecated/` folder already exists at the repo root.

## P8 boundaries: explicit host-shim allowlists (2026-11-14, narrowed 2026-11-16)

- **2026-11-16:** the lists now name the exact files that import `svelte/store` or Tauri outside
  the view layer and `core-client` (no whole `usage/`, `platform/` or `adapters/sync/` folders for
  `svelte/store`; only `transport.ts`/`coreHost.ts` in `core-client` for Tauri). A new importer
  must be added by name, which is the review moment.

- `svelte/store` is allowed in `src/lib/stores/`, `core-client/`, `platform/`, `usage/`, the
  prompt-submission store, the TTS service, `adapters/llm/pacing.ts`, `adapters/sync/`, components
  and routes. These are view-state holders or host shims that read them; domain modules still get
  data as arguments and the rule fails a new import anywhere else.
- `@tauri-apps/*` and `plugin:speech` are allowed only in the core-client transport, platform
  shims, the Tauri SQL adapter/schema/types, the HTTP LLM client, sync transports, the native STT
  engine, export/save utilities and the title bar. This is narrower than "anywhere in adapters"
  and catches a stray plugin import in new domain code.
- `deprecated/` imports are always errors in live code; the archive is outside `src/` and is not
  compiled by Vite, svelte-check or tsconfig.


## P7 driver host: one install with the core client (2026-11-14)

- **The host belongs to the client, not to Practice.** `getCoreClient` now installs the single
  `createCoreHost` and answers every `host_request` with `core.host_reply`; practice keeps a
  reference for its microphone cancel but no longer owns the wiring. The host covers sync
  (`http.sync`), database bytes (`db.*`), file dialogs (`fs.*`), OAuth (`oauth.*`), language
  workers and the practice shims. Without this, any screen that used the core before Practice
  booted (fresh install → Settings → Sync, database export, language download) waited forever for
  a reply that no listener would send.
- **The Tauri shell boots the core at startup; the web stays lazy.** On desktop/Android the Rust
  core already runs in the process, so initialising the client early only subscribes its event
  channel; it removes the race where the UI can issue a command before a feature screen mounted.
  The browser build still loads the wasm package only when a core feature asks, per ADR-002.
- **Reminders keep the driver's notification mechanism.** The core owns the due-state math
  (`reminders.state`) but `platform/notifications.ts`, the five-minute check, the visibility
  listener and the snooze keys stay in the webview. A `NotificationScheduler` port would wrap a
  capability that only exists on the driver (and the browser only notifies while the page is
  alive), so the useful boundary is the decision, not the scheduler.

- **The desktop restore needs `dialog:allow-open`, not just save.** The capability had
  `dialog:allow-save` (export) but not `dialog:allow-open`, so `restore.pick` was rejected before
  the GTK picker appeared and the button looked dead. The dialog plugin adds the chosen path to
  the filesystem scope at runtime, so the existing `fs:allow-read-file`/`write-file` permissions
  then cover the read/write; no broad static path scope is needed. `test:portability:desktop`
  guards the button and both native dialogs.
- **The desktop smoke waits for the app's first screen.** The old check pinged the bridge and
  immediately issued `sync.connect`, which could emit `host_request` before settings hydration
  finished installing the host. The event was lost and the core waited forever. Waiting for the
  first rendered screen (which settings hydration gates) makes the smoke deterministic.

## P7 sync ports: core policy, driver transport and credentials (2026-11-13)

- **`run_sync` takes the revision, it does not read it.** The content revision and
  `onspot.sync.synced.*` live in `localStorage`, which the core cannot see on either runtime, so the
  driver passes both numbers and writes the synced revision after the call
  (`replaced_local` tells it the import bumped the revision). The core still owns the comparison,
  the decision and the metadata row through the narrow `SyncStore` port.
- **OAuth stays in the webview, behind an `OAuthBroker` shim.** Desktop already runs the loopback
  flow through `src-tauri/src/oauth.rs`; the host shim calls the same `oauth.ts` the legacy path
  uses, so Drive's token cache, Google Identity Services on web and the refresh token in
  `localStorage` are unchanged. The core gets only an access token string. The client ids
  therefore stay `VITE_GOOGLE_CLIENT_ID_*` in the webview rather than moving into `CoreConfig`:
  the authorization URL, PKCE verifier, loopback redirect and token exchange all happen in the
  driver, so the core would hold config it cannot use. This is the one P7 config-plumbing item
  intentionally not moved; the `OAuthBroker` boundary is the useful part.
- **Binary bodies need their own HTTP method.** `HttpClient::send` returns text, and casting a
  database image through a string would corrupt it. `send_bytes` uses `http.sync` on both runtimes
  and base64 on the JSON envelope, mirroring the backup/restore commands.
- **Corrupt remotes are rejected before either restore path.** `run_sync` checks the header and the
  onspot tables before `DatabaseFile::import_bytes`, so a foreign image never reaches the web
  rollback or the native online backup. The driver's restore keeps its own checks as the last line
  of defence.
- **WebDAV exists without the `webdav` npm package.** The Rust adapter performs PROPFIND / MKCOL /
  PUT / GET itself, so the native build (where `webdav@5` hard-wires its own fetch) and the browser
  send identical requests; CORS stays the browser's problem, documented in the settings copy.


## P7 language downloads: core sequencing, worker bytes (2026-11-12)

- **The core sequences, the driver fetches.** `RunLanguageDownload` calls the
  `LanguageDataInstaller` port; the bridge implementation turns each part into one host call
  (`language.download_stt` / `language.download_voice`). The worker and Cache API never leave the
  driver, and Cancel reaches the worker through a `language.cancel` host call because Rust cannot
  terminate a Web Worker.
- **Progress flows back through a command, not the host reply.** The driver's `onProgress` calls
  `language.download_progress` while the download host call is still pending; the core folds the
  part into the combined figure and emits `download_progress`. This mirrors the practice loop's
  `audio_level`/`stt_progress` pattern and keeps one event for the existing bar.
- **Byte counts on the wire are `u32`.** serde-wasm-bindgen turns `u64` into a JS `bigint`, which
  would break the store's arithmetic (the same reason `UiEvent` sequences are `u32`). The catalog
  still stores `u64`; the planner clamps into `u32` at the boundary, which covers every approved
  download.
- **The planner is authoritative for pending/readiness.** `refreshLanguageData` keeps the driver's
  cache check for installed booleans and asks `language.plan` for the sizes; if planning fails, the
  legacy cache-derived pending figures remain the fallback. The checked-in catalog now carries each
  voice's individual assets, so the core sums them, counts a URL shared by the target and
  explanation voices once (Supertonic's model, the Japanese dictionary), and keeps `transfer`
  distinct from `storage` where the CDN compresses a file (Japanese G2P: 60 MB on disk, ~20 MB over
  the network). Partial caches are priced exactly: the driver passes the cached asset URLs in
  `cachedAssets`, so a shared model already present (another Supertonic style) or a finished file
  from an interrupted download is not counted again. The installed booleans stay all-or-nothing
  readiness; the cached URLs only refine the pending byte counts.
- **The asset list lives with the registry.** `voiceAssets`/`voiceModelUrl` moved from
  `speech/tts/local/assets.ts` into `languages/voices.ts` (the module that already owns the voice
  data), so the export script and the adapters read the same list. `assets.ts` was deleted and its
  importers now use the registry directly.
- **The catalog is a generated, checked artefact.** `bun run catalog:export` rewrites
  `crates/onspot-app/assets/languages.json`; `bun run catalog:check` fails when it differs from the
  TypeScript registry, alongside `bridge:types` as the generation-diff gate.

## P7 database backups: core flow, driver bytes (2026-11-12)

- **The core owns the flow, the driver owns the bytes.** `export.database`,
  `restore.pick`, `restore.confirm` and `restore.cancel` live in `onspot-app::portability`;
  dialogs and files are `FileSystemSink`, the image is `DatabaseFile`. The web host implements
  the latter over the existing sqlite-wasm worker; desktop supplies `RusqliteDriver` directly.
- **Restore is two steps.** `restore.pick` validates and stages the chosen file in `Core`;
  the learner confirms the file name; `restore.confirm` consumes the staged bytes once.
  This keeps the "never replaces a device without asking" promise while letting the core
  own the format check.
- **Native import uses SQLite's online backup, not a file swap.** The legacy adapter had to
  close its pool, rewrite `onspot.db` and reopen. The core's rusqlite connection shares the
  file with that pool, so `RusqliteDriver::import_bytes` opens the picked image read-only and
  copies it through `rusqlite::backup`, then runs the migration chain. Old snapshots still
  open (the v0.2.4 fixture proves it) and no connection is left pointing at a replaced file.
- **Backup bytes cross the bridge as base64.** The envelope is JSON on both transports; an
  array of byte numbers would be much larger and slower. Only the backup and restore commands
  carry the encoded image.
- **The web restore reuses `restoreSqliteBytes`.** That split (from `importSqliteBytes`) keeps
  the header check, storage pre-check, rollback and rescue path, but leaves the in-memory
  settings/session reload to the driver after the command returns. Sync still calls the
  rehydrating wrapper.

## P7 session Markdown and wasm clocks (2026-11-12)

- **The document is assembled in the core; only saving is driver-side.** `export.session_markdown`
  reads the session, attempts and corrections through `RecordsStore`, returns the text and file
  name, and the existing Tauri/browser save path writes it. This keeps History and Practice on one
  document builder.
- **Dates use the learner's local timezone.** The app formats stored ISO timestamps with chrono
  `Local`; `%B` names are English to match the legacy `en-GB` long date. The footer accepts the
  current timestamp from `export_timestamp()`.
- **chrono on wasm needs `wasmbind`.** With only the `clock` feature, `Utc::now()` never returned in
  the browser bridge and the export command hung; adding `wasmbind` fixed it.
- **The file stem is part of the core contract.** NFKD + combining-mark removal + lowercase ASCII
  slug, capped at 60 characters, matching `sessionTranscript.ts`; the driver only opens the save
  dialog.


## P4 LLM transport and scope (2026-11-12)

- **HTTP is a host capability; the key never crosses the bridge.** `HttpRequest` carries a
  provider id, not a key. The host adds `Authorization` and uses `fetch` on web / the Tauri HTTP
  plugin on desktop, so local servers work where CORS would otherwise block them. ADR-010.
- **The Rust evaluator lives behind the existing `EvaluationPort`.** `EvaluatorPort` wraps
  `OpenAiEvaluator`, so P3's state machine did not grow a second LLM path; the bridge now supplies
  the Rust evaluator and `evaluation.test_connection` covers Settings.
- **Pacing is a core token bucket, not the P6 ledger.** It reproduces continuous refill and the
  120 ms margin (`8002/8000 → 15 ms + margin`); header learning, daily windows and model quotas
  stay with the usage ledger in P6.
- **Provider catalogs and DeepSeek balance stay in the driver.** They are Settings/display data;
  P7 moves catalogs and P6 owns balance/usage. The Rust client labels models with the same
  fallback rule (id after the vendor slash) but does not duplicate the dropdown table.
- **Prompt templates use replacement tokens.** Literal JSON braces make `format!` fragile; the
  109-case golden matrix is the byte-parity authority.

## P4 pure LLM port (2026-11-12)

- **Prompt templates use replacement tokens, not `format!`.** The templates contain literal JSON
  braces, so `{{language}}`/`{{translationTarget}}` tokens are replaced after copying the TS text;
  the golden hash test is the authority on byte parity.
- **`once_cell::sync::Lazy` instead of `LazyLock`.** The workspace MSRV is 1.77 and `LazyLock`
  stabilised in 1.80; clippy enforces the MSRV.
- **`fancy-regex` for the two patterns Rust's regex engine cannot express.** JSON repair needs
  look-ahead; explanation tags need a backreference. All other patterns stay on `regex`.
- **Word helpers live in `onspot-dsp`.** The explanation composer and parser share the exact
  comparison semantics; the TS `Intl.Segmenter` branch is approximated by letter/number runs, which
  is enough for the stored comparison rules and pinned by fixtures.

## P3 host RPC and driver-owned audio (2026-11-12)

- **Host calls are request/response events.** A port in the bridge emits
  `host_request { id, method, payload }` and awaits `core.host_reply`. This is the only way the same
  Rust loop can call webview capture/STT/evaluation/prompt code on both wasm and Tauri; the core
  names no transport. The captured frame is cached by the driver after `capture.stop`, so STT does
  not send the PCM back.
- **Playback is intent-driven.** The core emits `speak_track`/`play_segment`/`speak_text`/
  `play_recording`; the driver uses its existing TTS cache and audio player. This avoids a byte
  round trip for every clip and keeps the current playback quality.
- **The driver owns the interval.** `practice.tick` advances the core clock; the core enforces the
  60 s deadline. Core crates still name no async runtime.
- **One page, one core.** The dev probe and storage check must never call `init_core_wasm`
  separately. The fixture check imports the wasm module with a unique query so wasm-bindgen gives it
  its own thread-local core; ordinary features use `getCoreClient`.
- **The legacy practice body stays until P8.** `VITE_CORE_BACKEND=legacy` selects it; P3's exit is
  the core path passing its gates, not deleting the old code under the toggle.

## P3 practice core (2026-11-12)

- **Prompt choice is split.** Catalogue data and LLM generation stay in the driver during P3;
  `next_prompt(candidates, englishFallback)` owns the between-takes guard and the random choice.
  A generated prompt reaches the core through `set_prompt` after the driver stores it. P7 moves the
  catalogue.
- **Resume is a core use case.** `PracticePorts` gained `HistoryStore` alongside `RecordsStore`;
  `resume_last_session()` reads the newest session, its takes and each take's corrections. This is
  why tests construct both stores over one in-memory driver.
- **The view has its own error type.** `ErrorView { code, message }` keeps `PracticeSnapshot`
  serializable/TS without pulling `CoreError` or the ports crate into the wire schema.
- **Events carry a boxed snapshot.** `PracticeStateChanged` boxes `PracticeSnapshot` to keep
  `UiEvent` small; ts-rs still emits the snapshot type directly. Level and recognizer progress are
  separate `audio_level` / `transcription_progress` events so the full snapshot is not cloned at
  audio-frame cadence.

## Browser storage and the toggle flip (P2, 2026-11-12)

- **The web SQL host is a JS object over the existing worker**, passed to `init_core_wasm`; Rust keeps
  the SQL text, schema and repositories, the page keeps the OPFS connection. `dispatch` became async
  and the port traits split into native `Send + Sync` and wasm `?Send` flavours (ADR-007).
- **Secrets stay driver-side** (`core-client/secrets.ts`, same `localStorage` keys) and are not bridge
  commands: a Rust Tauri command cannot reach the webview's storage synchronously, and a file-backed
  store would move existing keys and weaken I3. The browser check asserts settings and a whole-db
  export never contain a key.
- **Default flipped to `core`** for settings and history after the browser and fixture gates passed;
  `VITE_CORE_BACKEND=legacy` still selects the old path. The settings store falls back to the legacy
  adapter (with an error log) if the bridge is unavailable, so a build without the wasm package still
  opens. Release builds must run `bun run bridge:wasm` before `bun run build` to actually use the core.
- **Settings defaults/merge remain in TypeScript for now.** P2 moved their rows behind the bridge but
  the typed document depends on the language/voice registry, which is a P7 concern; porting it now
  would duplicate that table in Rust. This is the known P2 gap.

## Storage foundation (P2, 2026-11-12)

- **Native SQL is rusqlite 0.32 `bundled`, not 0.37.** `libsqlite3-sys` is `links = "sqlite3"`, so
  exactly one version may be in the graph. plugin-sql 2.0 (sqlx 0.8) locks the 0.30 generation;
  rusqlite 0.37 needs 0.35 and made Cargo downgrade sqlx. The pinned pair keeps the legacy path
  byte-for-byte and is recorded in ADR-005. Revisit when P8 removes plugin-sql.
- **tauri-plugin-sql stays registered until P8.** The core's rusqlite connection and the plugin's
  pool open the same `onspot.db`; migrations are idempotent and `schema_migrations` decides, so
  either path may boot first. No pragma that changes the file layout was added.
- **`batch` stays optional.** rusqlite commits a real transaction; a driver without
  connection-scoped transactions reports unsupported and `migrate()` applies statements in order,
  matching the legacy fallback exactly.
- **Search parity is pinned, not emulated.** Literal escaping, trimming, empty query and case
  handling match the page; lookaround/backrefs are Rust compile errors and `\b` differs by Unicode
  awareness. ADR-006 lists the gaps; fixtures cover the common ground.
- **Secrets did not move.** Keys are browser-storage values on web and desktop (`localStorage`),
  and a Rust file store would change where they live and whether they survive an app upgrade.
  `SettingsService` nevertheless refuses the `onspot.key.` prefix so a restored/hand-edited database
  cannot leak key material through `settings.list`/`get`. The `SecretStore` port waits for the
  screen rewire (P4), when the host shim can keep the same storage.
- **Settings are rows here, typed defaults later.** P2 exposes the key/value rows the legacy store
  reads (`onspot.setting.*` JSON values); defaults, merge and sanitising stay in
  `stores/settings.ts` until the settings screen moves, so no behaviour changes in this phase.

### The core is a cargo workspace rooted at the repo, with src-tauri as a member (2026-11-12, P0)
The master plan's tree was kept; the adjustments are all about coexisting with the existing shell.
- **One workspace, one lock.** `src-tauri` and `src-tauri/plugins/speech` are members of the root
  workspace, so the bridge can be a path dependency later without two dependency graphs. The
  nested `src-tauri/Cargo.lock` was deleted and the release profile moved to the root, because
  Cargo ignores `[profile.*]` inside a member; its values are unchanged so release output stays
  the same. `.cargo/config.toml` (host linker pin) moved to the root for the same single-source
  reason. See `docs/architecture/adr/001-crate-layout.md`.
- **Adapter packages take a prefix, directories do not.** `crates/adapters/llm-openai` is package
  `onspot-adapter-llm-openai`; `cargo tree` and error output stay unambiguous.
- **P0 crates are empty but real.** Smoke test, SPDX header, path dependencies that encode the
  allowed direction. No pre-declared serde/rusqlite/reqwest: the phase that needs a dependency
  adds it, and `check-boundaries.mjs` fails if it is a forbidden one.

### Guards start at warn, and the matrix is generated (2026-11-12, P0)
- **Rust boundaries are hard failures from day one**, because the core crates are empty (I2). The
  TypeScript layer rules only warn: they report adapter→component imports and `.svelte` imports
  from outside the view layer, and `--strict` exists for the phase that clears them. There are
  zero such imports today, so the rule is a tripwire, not a cleanup backlog.
- **The coupling matrix is a generated artefact** (`node scripts/coupling-audit.mjs --check` in
  CI). It ranks layer coupling, not fan-out: `stores/practice.ts` is the biggest orchestrator and
  does not reach the top, which is recorded in the blueprint as a known limitation of the metric
  rather than papered over by changing weights.

### Golden fixtures run on bun and live beside the ported crate (2026-11-12, P0)
- **No test framework was added.** `scripts/capture-golden.mjs` imports the `.ts` modules directly
  and writes one JSON file per source function into `crates/<crate>/tests/golden/`; Rust reads it
  with `serde_json` (dev-dependency). Format, refresh policy and the `isSilent` source-extraction
  exception are in `docs/architecture/adr/003-golden-fixtures.md`. Two runs must be byte-identical;
  CI fails on a diff.
- **`isSilent` is extracted from `stores/practice.ts`**, because that module cannot load outside a
  browser. The extraction fails loudly if the function moves; P3 replaces it with a normal import
  when the function lands in `onspot-dsp`.

### The About page is a sheet of paper, not a wall of raised keys (2026-11-11)
The prototype's look was right, but its large cards used `--key`, the colour of a raised button.
On dark that read as a muddy used-key surface, out of step with the app's cards.
- **Large sheets use `--card` + `--paper-key`.** This keeps them on the app's surface ladder while
  preserving the fine card-stock fibre. Small taped scope cards and the repo card use `--key`, so
  they read as separate scraps of paper.
- **One scroller, one observer root.** The page is `flex h-full flex-col` with the header as a
  sibling; the page body is the only `overflow-y: auto` element. The reveal observer is rooted to it,
  and the footer's layout has enough room below the `-2%` margin to enter.
- **Source Serif 4 carries the reading text.** The app already bundles it; a serif face makes the
  page read like a printed note rather than another settings screen. Mono stays on numbers, tape
  tags, eyebrows and the colophon.
- **Compositor-only motion.** Reveals, tilt, tape lifts and card hovers animate transform/opacity
  only. The old shadow/colour transitions were removed; changing those repaints the textured sheets.

### Historical word POS is filled lazily, and the parser must keep it (2026-11-11)
The user wants noun/verb labels on words in previous sessions, not only newly fetched ones.
- **On hover, not a bulk migration.** Glossing a whole history would make many paid LLM calls the
  learner did not ask for. The first hover on a section that lacks POS re-requests that section with
  `withPos` and merges the labels into the saved meanings, so the next hovers are instant.
- **`posSections` is a separate record from `sections`.** Meanings can exist without labels (they
  were fetched before the setting existed, or with it off). Remembering a POS request separately
  lets the store ask once, and lets a blank model answer be remembered instead of re-requested
  forever.
- **The DB parser is part of the feature.** `parseWordGlosses` used to keep `words`, `phrases` and
  `sections` only; POS was written to JSON and dropped on every load. Any new optional field in
  `TextGlosses` must be added there too.
- **The setting controls display, not just fetching.** Turning `showWordPos` off hides labels that
  are already stored; turning it on backfills them on the next hover.

### Prompt contributions are opt-out, queued locally, and sent on reconnect (2026-11-11)
The user asked for generated prompts on devices to reach the shared database as soon as the device is
online, then corrected the model: sharing is opt-out, not opt-in.
- **Opt-out, default on.** Generated topics are shared unless the learner turns sharing off in
  Settings → Data. Nothing is queued or sent while it is off, and queueing/flushing wait for
  `settingsReady` so a stored opt-out is applied before any upload. `/about`, README, Settings and
  the Worker README state this plainly; only prompt fields leave the device.
- **No retroactive backfill.** Prompts generated while sharing was off stay local; turning it back on
  drains the existing outbox but does not upload prompts from the off period.
- **A local outbox, not a fire-and-forget POST.** A phone that closes mid-upload or loses the
  connection must not lose the prompt. `prompt_submissions` keeps the batch until a 2xx; the server's
  content hash makes retries harmless. The queue stores prompt fields only.
- **Force a retry on `online`, keep backoff for server errors.** A failed batch backs off 30 s→1 h, but
  a fresh connection is evidence the network is back, so it bypasses the wait. Without this, the
  first reconnect could still wait half a minute.
- **The Worker stores review rows, never serves prompts.** Approved contributions are copied into
  `promptCatalogue.ts` by a maintainer; serving user-generated text to learners unreviewed would put
  arbitrary content in the practice bar. Content dedupe keeps the queue small.
- **Russian is bundled, not generated-only.** The complaint that Russian prompts "weren't generated"
  was really a missing catalogue + no model. Eight hand-written `ru` entries make the common case work
  offline; generation remains the way to expand coverage.
- **Six words, not a sentence.** The practice bar shows a task, not a paragraph. Generation asks for
  5–6 words and the validator rejects more than 6; the character cap still catches one runaway
  token in a language with long words.

### Prompts are stored by language of instruction and generated before translated (2026-11-10)
The user rejected the English-seed model: a prompt translated at session start made English the
source every language depended on, and put the curated text in the wrong place.
- **One catalogue keyed by `instructionLanguage`** (`practice/promptCatalogue.ts`). English is an
  ordinary `en` entry. Target-only topics carry `targetLanguages` instead of duplicating lists on
  `LanguageDefinition`. `promptCatalogue` is the place to add a reviewed prompt in any language.
- **Generation is primary when an LLM is configured, the catalogue is the fallback.** One small call
  per explicit New prompt / session start, never on load; the result is stored so it can be reused.
  A catalogue-first order was rejected because it would never exercise generation in English, and
  because the user asked for the hybrid model explicitly.
- **Fallbacks are ordered stored prompts for the pair → English catalogue**, and the English one is
  announced in the bar ("Shown in English: …"). Silently passing English off as the instruction
  language was the thing the redesign was meant to stop; a silent fallback would reintroduce it.
- **Prompt changes wait for `idle`/`error`.** Generation takes seconds; switching the prompt under a
  recording would evaluate the take against a topic the learner never saw. `openSession` also bumps
  the request counter so a generation for the previous view cannot land on the session being opened.
- **Instruction-language changes affect drafts only.** A session with takes keeps the prompt it was
  recorded with (the take's `promptText` must stay truthful); the next prompt and next session use
  the new language.
- **`Prompt.language` stays the studied language; `instructionLanguage` is separate.** Migration 11
  defaults every legacy row to `en`, which is what those rows really are.

### Tooltips wait for the pointer to settle, and hand over between neighbours (2026-11-08)
The user, after their position was fixed: "the tooltips animation is still fucked". Frames: 60 ms rest
(a passing pointer set them off), opacity 0 → 0.55 in one frame (90 ms, quart), a cut on the way out
(50 ms), a ~70 ms gap of nothing between neighbouring keys.
- **250 ms rest, not 60 and not neo's 600** (the user called neo's delays "such a huge delay" on
  2026-09-24). Within 300 ms of another tooltip closing it opens at once (`tooltipWarmth.svelte.ts`).
- **Fade only, 150 ms in on a sine curve, 110 ms out; a neighbour's takes over with a 90 ms fade,
  crossfading.** The user then: "hit or miss, jittery on some, and on other not". Stepping a 0.96
  scale frame by frame showed letters reversing direction by up to 0.7 px, 4 times on one label and
  never on another (it depends on the width), so **nothing floating scales now**: `quickPop` (menus,
  selects) is a 110/80 ms fade too. Dialogs still scale (not reported).
- **Floating surfaces close when what is under them scrolls** (`ancestorScroll`, all neo presets): the
  user saw an open dropdown stay put while the page moved. One whose trigger did not move stays open.
- **The Practice glare holds still while a floating surface is up, or the phone sheet is open**
  (`PracticeScreen.svelte`, `:has`). The drift is the user's idea (2026-11-06), so it stays; running, it
  costs 23 ms frames against 16.7 paused (software compositor) and stuttered everything on that page.
- **No `backdrop-filter` on `.neo-tooltip`**: the background is opaque, so the blur was invisible work.
- `quickTooltip.hoverDelay` is a getter reading a rune: neo reads it inside a `$derived`, so spread the
  preset directly (`{...quickTooltip}`), never copy it into another object.

### Floating surfaces are placed at once, and sheets move on a curve chosen by frame steps (2026-11-08)
The user: "serious ui issues with drop down menus", tooltips "come out of nowhere", and the feedback
sheet's swipe-up "so fast it looks buggy". Recorded frame by frame in Chromium.
- **`.neo-tooltip` has no `translate` transition** (`app.css`). neo positions floating surfaces with
  `translate`, and the global "compositor properties only" rule animated it: every menu, list and
  tooltip slid in from (0, 0) and again on each re-placement. Their scale/fade pop is unaffected.
- **All neo floating surfaces go through `placedUnderZoom` and are portaled** (`neo.ts`).
- **Select lists keep their order when they open upwards (`flip: false`) and open at the current
  choice** (`SettingSelect`), as native pickers do.
- **Feedback sheet (phones, tablets): 420 ms up, 260 ms down, `cubic-bezier(0.35, 0.1, 0.3, 1)`.**
  Picked by the steps it takes per frame on a 700 px rise: the old 180 ms curve moved 263 px in its
  first frame, vaul's (0.32, 0.72, 0, 1) still peaks at 111 px; this one starts 11, 17, 25, 34 and
  peaks at 61. Desktop's sidebar stays at 180 ms (a short sideways slide, not reported).
- **After a swipe (`settleMotion`):** duration from the distance left (0.6 ms/px, 200–420 ms), and
  the curve's start slope from the finger's speed, so the sheet neither lurches nor stalls on release.

### Every on-device clip is leveled to −20 LUFS when it is made (2026-11-08)
The user: "some voices are too loud and some are too quiet … not just pure dB normalisation since
a single spike can prevent proper normalisation … without noticeable latency", then "implement it".
- **Per clip, offline, in `processPcm`**, not a live filter on the output: every clip exists whole
  before it plays, so it is measured exactly and costs no playback delay (~5 ms per second of
  speech, once, before storage). A live compressor/AGC cannot know a clip's loudness ahead, so it
  pumps or needs look-ahead delay, and cannot lift quiet voices without lifting their noise.
- **Order:** tone (approved EQ + compressor, learner's EQ) → one gain to −20 LUFS (BS.1770
  integrated, `utils/loudness.ts`) → learner's volume → look-ahead limiter at 0.89
  (`utils/peakLimiter.ts`) → one top-up pass for what the limiter took (spread 1.05 → 0.39 dB).
  Measuring after the tone stage means the learner's EQ changes tone, not level; the volume fader
  stays the level control.
- **−20, not −18 or −23:** at −20 the limiter touches 26/51 voices (median 2.3 dB, worst 4.6) and
  Supertonic stays near where it was; −18 touches 36 (worst 6.6). See `docs/benchmarks/tts.md#loudness`.
- **Removed:** `AudioProcessingProfile.targetPeak` and `makeupGainDb` (leveling cancels both), the
  explanation voice's borrowed `loudnessOnly` chain (it now gets its own approved profile; both
  voices meet at −20 per piece), the chain's dry path for unprofiled voices (they are leveled too).
- **Pieces are trimmed before they are processed**, so a one-word piece is leveled as speech, not
  as speech plus the voice's padding.
- **Cache keys** of every processed on-device clip carry `lufs-20` (`LEVELING_TAG`); older clips are
  made again on their next play. Raw (preview) clips keep their key.
- **Not leveled:** cloud clips (a streamed clip plays before it can be measured).

### A session keeps the setup it was practised with; voices are remembered per language (2026-11-08)
The user: going back to a session done in another target language and language of instruction
should use the TTS and config it was started with (hover meanings came in the new instruction
language); and switching languages should bring back the voices chosen for each language.
- **The open session's setup is Settings.** Opening a session puts its setup into Settings (with a
  toast) instead of keeping a second, per-view language context: every path that reads Settings
  (recording, evaluation, voices, glosses, translations, the data gate) is then right without
  being rewritten, and a take recorded into a reopened session uses its languages.
- **Startup never changes languages:** the newest session is reopened only when its languages
  equal Settings'; otherwise the app starts fresh and the session waits in History.
- **While open, the session follows Settings** (a voice or pace chosen then becomes its setup); a
  new studied language starts a new session, as before.
- **Older sessions** get a setup inferred once from their takes and stored.
- **Voices per language and role** live in Settings, so they also work with no session open. A
  language never chosen before: read-back gets its default voice; the explanation voice stays
  empty (picked by ear, as decided for explanations), so its notice still appears once.

### The word popup accounts for CSS zoom (2026-11-08)
Reported as "the popup appears elsewhere for Persian": at an interface scale other than 100 % the
popup drifted in proportion to the word's distance from the left edge (right-aligned Persian
lines most). floating-ui 1.8 measures the reference and window in zoomed px but the floating
element's size in CSS px, and its `left`/`top` are scaled again by the zoom. `WordGloss` passes a
platform whose `getDimensions` is × zoom and divides the result by the zoom.

### One bundled Naskh face for all Arabic-script text; wrong-language follow-ups are dropped (2026-11-08)
The user: Urdu text rendered broken (and suspected encoding or zero-width characters), and a
Persian learner taught in Urdu got the follow-up question in Urdu, read by the Persian voice.
- **Rendering:** the code points were right (the same Urdu rendered correctly in the follow-up,
  which used the Persian stack); nothing inserts zero-width characters. Instruction-language text
  used the Latin UI faces, and the system fallback lacked ہ and ے, so those letters came from a
  second font and did not join. Fix: bundle Noto Naskh Arabic (Arabic subset, 53 KB per weight,
  no Latin glyphs) in every stack. Naskh rather than Nastaliq for Urdu: it needs no `lang`
  plumbing and keeps the ruled card lines; Nastaliq stays an option.
- **`..`:** `asSentence` added `.` after `۔` (it knew only `.!?…`). One shared list of sentence and
  clause marks in `segments.ts` now serves explanations, corrected passages and speech pauses.
- **Follow-up language:** the prompt now says "never in <instruction language>", and the result is
  checked: `couldBeWrittenIn` judges from the letters only (script share ≥ 50 %, letters only
  another language uses). A failing question is dropped, not swapped: a swap could put the other
  language back in the voice when the translation has no telling letters.

### Urdu and Bengali speak on the device with Piper (2026-11-08)
The user: "there is a good urdu model in piper". rhasspy/piper-voices lists `ur_PK-fasih-medium`
(M, MIT, v2 October 2026), `ur_PK-aegis_female-medium` (F, MIT) and `bn_BD-google-medium`
(16 speakers; OpenSLR 37 CC BY-SA 4.0 + CMU Indic). All use eSpeak (`ur`, `bn`), whose
dictionaries the vendored piper-wasm data already holds, so nothing new is vendored. Added as
candidates; the voice check passes 3/3. Fasih is Urdu's default only because it is the newer
training; the user picks by ear. The earlier "cloud for Urdu/Bengali" call came from not checking
Piper's full voice list (it was checked for Persian and Chinese only).

### Every language an on-device voice speaks is offered, unreviewed, at the user's request (2026-11-08)
The user: "add all the languages that the offline tts supports in the target language and the
language of instruction section", and tell the learner when their cloud API or offline model does
not support a selected language.
- **Lists:** one fact table (`LANGUAGE_FACTS`) feeds both lists, so a language is added once.
  Study languages are the codes in `VOICES_BY_LANGUAGE` (33); instruction languages add Urdu and
  Bengali (35). The 21 earlier instruction languages kept their names and web shares.
- **Honest approval:** the new languages are `approved` so production offers them, with a by-line
  saying they were offered at the user's request and are not reviewed (`REQUESTED_LANGUAGE_APPROVAL`);
  their Whisper approval stays `candidate` (`WHISPER_NOT_REVIEWED`). Same exception as Persian.
- **Japanese** joins them (its pending gate was the same unreviewed state). **Persian** read-back
  on the device: its five Piper voices passed the browser voice check, which was the plan's gate.
- **Support notices** come from a pure function over the settings (`languages/support.ts`): no
  on-device voice for the target or instruction language; ElevenLabs model language lists
  (Multilingual v2 29; Flash/Turbo v2.5 adds hu, no, vi; from ElevenLabs' help page); OpenAI's own
  speech API list; nothing claimed for a custom endpoint. Each message names the engine, the
  language, and what to choose instead.
- **Instruction fallback:** an English learner cannot be taught in English, so the default becomes
  the language with the most web text after English (Russian), by rule rather than a hard-coded pick.

### Menus cap their list, not only the floating wrapper (2026-11-08)
The card's voice menu ran past the window: neo's `NeoTooltip` rewrites its style attribute (style
directives for size) whenever it moves, which dropped the `max-height` that `onScreen`'s size
middleware had set. The cap now also goes on the floating element's first child (the menu list,
which scrolls). neo's own `height: 'available'` was not usable, since `onScreen` replaces neo's
middleware and with it the measurement that strategy reads.

### The target language has a learner speaking pace, default 90% (2026-11-08)
The user: the target language is spoken too fast (Supertonic was at Supertone's reference speed
1.05). Settings → Text-to-speech → **Speaking pace** (`targetSpeechPace`, `SPEECH_PACES` 80/90/100/110 %,
default 90 %). The voices slow down when they make the audio (Supertonic `speed = 1.05 × pace`,
Piper and piper-plus `length_scale / pace`), not at playback. It applies to everything the target
voice says (read-back, corrections, tapped and prepared words, target words of explanations, the
preview and the library's Try); the explanation voice keeps its natural pace. Cache keys carry the
pace (`paceTag`). Verified: one sentence 4.20 → 4.66 → 5.25 s (Supertonic) and 3.58 → 3.94 → 4.45 s
(Piper Tom) at 100/90/80 %. Also: word preparation now runs right after the explanation, before the
sentence clips, since a tap is the wait a learner feels.

### Tapped words are prepared ahead, not made on tap (2026-11-08)
The user: tapping a word took too long. Measured (Supertonic, model loaded): one word costs 2.3 s at
3 steps, 3.3 s at 5, 5.2 s at 8 (about 1.4 s is fixed: the model pads every clip with ~1 s of
silence); a cold worker adds a 2.6 s model reload, and a tap waits for the clip being prepared.
No step count makes a first tap instant, so the take being read now gets its words prepared in the
background queue (`practice.ts` `takesWithWords`, after its sentence clips): every distinct word of
the correct version and the follow-up question, spoken with `wordSpeechOptions`
(`stores/pronunciation.ts`), the same options a tap uses, so a tap finds the stored clip (measured
2–3 ms). Only that take, not the whole session, to bound background work. A tap on a word not yet
prepared still jumps the queue.

### The on-device voice choice is a library beside the settings, grouped by model (2026-11-08)
The user asked for the voice selector to open as a window to the side of Settings (the settings
moving left) instead of a modal, with more detail, voices grouped by model, and a download and a
way to try each from there.
- **Placement:** `VoiceLibraryPanel` is hosted by the Settings page. From 1100 px of page width
  (`bind:clientWidth`, so the interface scale counts) it is a column beside the settings; below,
  a sheet over them (`role=dialog`, the page `inert`, full width on phones). Escape, Back, Done and
  the scrim close it; focus returns to the trigger. It closes on leaving the Learning tab or when
  text-to-speech goes to Cloud. Cloud voice pickers (ElevenLabs/OpenAI) stay `VoicePicker` modals.
- **Grouping:** `groupVoicesByModel` (stores/voiceLibrary.ts) by `engine`, described by
  `VOICE_MODELS` in languages/voices.ts. A group whose voices share every file (Supertonic) gets
  one Download for the group; otherwise each voice has its own (Piper, piper-plus).
- **Download / try:** downloads go through `preloadLocalVoice` (one at a time, Cancel ends the voice
  worker like Language data's Cancel) and refresh the language-data state. **Try** speaks
  `VOICE_SAMPLE_SENTENCES[code]` on the device (`synthesizeVoiceSample`, cached and processed like
  a read-back); before a download, Piper voices play their rhasspy hosted **Sample**. Playback uses
  Web Audio resumed in the click (Safari autoplay).
- **Supertonic failure the user hit ("19949696"):** an escaped C++ exception arrives as a bare
  pointer. A truncated model file reproduces it (`N3Ort9ExceptionE`). Every Supertonic file is now
  SHA-256-checked after fetch (a bad cached copy is dropped and downloaded again), and escaped
  exceptions become readable errors with the C++ type in the console. Root cause on the user's
  machine not yet confirmed.

### On-device voices for any language: Supertonic 3 first, Piper for the gaps (2026-11-08)
The user wants any instruction language with any target language, under 300 MB RAM and 500 MB
storage, quick, high quality, web and Tauri. They listened to spike clips and chose Supertonic 3
("sounds really good"). Evidence and every number: `docs/benchmarks/tts.md` (Supertonic section).
- **Order per language:** Supertonic 3 (one ~145 MB int8 model, 31 languages, 10 styles) → Piper
  (existing fr/en voices; Persian `fa_IR` ×5 and Chinese Huayan, which Supertonic lacks) → cloud
  (ur, bn, …). Voices are data in `src/lib/languages/voices.ts`, keyed by language code, and serve
  both roles (target read-back and explanation voice). `LanguageDefinition.voices` and
  `EXPLANATION_VOICES` are gone; `voicesFor` (target, gated by `local.tts`) and
  `explanationVoicesFor` read the table.
- **Runtime:** the official prebuilt sherpa-onnx v2.0.1 WASM, unmodified, run inside the existing
  module worker (indirect `eval` of its classic glue; an empty `getPreloadedPackage` buffer skips
  its baked demo model). No custom build, no second worker, no new scheduler: `SupertonicAdapter`
  is one more adapter in `speech/tts/local/registry.ts`. Two Supertonic voices share one model
  (language and style are per call); the last one disposed calls `free()`.
- **Steps/speed:** Supertone's reference, 8 steps and speed 1.05 (`SUPERTONIC_STEPS`/`_SPEED` in
  languages/voices.ts). 3 steps sounded watery (8–17 % energy above 5 kHz); 5 is only sherpa's API
  default, not the model's. Cache keys carry both (`voiceRendition`). Cost: rtf ~1.6 per sentence and
  slow many-piece explanations; the user decides 5 vs 8 by ear (seeded A/B clips).
- **Piece trimming is relative (−40 dB, 30 ms margin)** in `speechPieces.ts`: the fixed 0.01 level cut
  up to 180 ms of the first/last word of each explanation piece. Raw peaks above 0.95 are scaled down.
- **Memory promise:** ~262 MB when both voices are Supertonic. A pair with a Piper voice is
  300–490 MB; documented, freed by the 90 s idle shutdown.
- **Piper stays on onnxruntime-web + piper-wasm.** Moving Piper to sherpa measured no faster, ~165 MB
  heavier, and needs re-exported voice files (sherpa exits on rhasspy's), so every learner would
  re-download. Japanese/piper-plus untouched (separate ticket).
- **Rejected:** a custom sherpa-onnx build (user: no overkill), Kokoro-82M as the top tier
  (8–9 languages, weak French, same speed problem), MMS-TTS and Phonon multilingual (CC-BY-NC), a
  language detector/router (the app knows each segment's language), eSpeak formant voices as a
  fallback tier (not high quality), WebGPU fp32 Supertonic (reasoned: its 400 MB model goes through
  ORT-web's WASM heap; not measured).
- **Production trap:** the classic glue must run via `globalThis.eval(...)`. The bundler inlined
  `const evaluate = eval; evaluate(src)` into a direct `eval` (strict, function-scoped), so the
  glue would never see the `Module` hooks; caught in `bun run build` output, fixed, and the built
  app re-verified.
- **Verified:** `bun run check` 0/0, SPDX, production build; voice check 48/48 voices pass on the dev
  server, 2/2 on the served production build; product read-back, clip-cache replay and a
  Supertonic+Supertonic explanation; Settings at 1280 px and 390 px (no overflow, picker lists
  Supertonic). Not verified: real phones/Safari/Tauri webviews, a live LLM take, listening per
  language beyond fr/en/ko/ja.

### Persian ships cloud-only, and RTL is decided by the script (2026-11-07)
User asked to add Persian, using cloud APIs only for STT, TTS and the LLM, and to handle
right-to-left properly before looking for local models.
- **Cloud-only is registry data, not UI state:** `LanguageDefinition.local = { stt, tts, correction }`
  marks which engines may run on the device. Persian sets all three `false`. Choosing the language
  switches Local → Cloud (first-run picker and `setTargetLanguage`), `initSettings` repairs stale
  or restored settings, Settings → Processing locks its switches to Cloud with a hint, and
  `processing.ts`/`languageData.ts` never request local data. No download is offered.
- **Approval:** Persian's `approval.status` is `approved` (so production offers it) with an honest
  `by` line saying this is cloud-only support at the user's request, not a model-quality approval.
- **RTL is content-driven:** `directionForText()` (Arabic/Hebrew script → `rtl`, else `auto`) drives
  `dir` on transcripts, follow-up questions, corrections and word pairs, so an old Persian take
  stays RTL after switching language and Latin sample text stays LTR. `LanguageDefinition.direction`
  records the language's own direction. Arabic-script text gets `--font-persian`.
- **Typography/tokenisation:** Persian sentence and clause splitting accept `؟`, `،`, `؛`; word
  tokens keep U+200C inside a word; Persian rules (script/ZWNJ, formal vs colloquial Tehrani,
  را/ezafe, contrastive example) live in `adapters/llm/languageGuidance.ts`.
- **Verified:** `bun run check` 0/0 and a production build; Playwright: Persian persists across
  reload, all three Settings rows lock to Cloud with cloud-only hints, no "Install data" gate on
  Practice, Text size preview renders the Persian sample RTL with the Persian font. No live Groq/
  LLM/ElevenLabs call was made.

### Global interface scale uses root `zoom` with viewport-aware compensation (2026-11-07)
The user asked for a global fractional-scaling adjustor alongside the existing per-part Text size.
Use CSS `zoom` on the root, 80–150% in 5% steps, remembered per device (`onspot.ui-zoom.v1`) and
applied before first paint. It scales text, cards, spacing and px-sized controls together, unlike
root font-size (which leaves px controls behind) or `transform` (which does not reflow).
- The root exposes `--ui-vw: calc(100vw / var(--ui-zoom))` and
  `--ui-vh: calc(100dvh / var(--ui-zoom))`; `html` and `main` use `--ui-vh`,
  `main.under-window-bar` subtracts the window bar after the division, and fixed overlays that used
  `100vw`/`100dvh` use the divided helpers. Without this, `zoom` makes the page taller than the
  window and pushes fixed cards off-screen.
- The Settings control uses NeoRange with 5% steps, zoom-out/in keys and Reset; on phones the
  track takes its own row because NeoRange's default 20rem floor squeezed it. The install card is
  capped at `--ui-vh - 84px` with a scrolling body at 150%.
- Text size stays a separate per-part multiplier; interface scale is device display, not synced
  settings.
- Not verified on real Safari/WebKit, Firefox, Android WebView or the Tauri window bar at 150%;
  deploy with `scripts/cf-deploy.sh` when the user asks.

### iOS ships as a PWA, not through the App Store (2026-11-06)
User: onspot is completely free and is on every platform except iOS, "because it requires a paid
apple dev account which i dont want to do". Decided: iPhone and iPad get the existing static web
build as an installable home-screen app (manifest, service worker, iPhone layout, an in-app
install guide), not a Tauri iOS build. Rejected: the App Store and TestFlight (paid account),
free sideloading via Xcode, AltStore or SideStore (expires every 7 days, 3-app cap), the EU
marketplaces (still need the paid account), Apple's fee waiver (organisations only). Known costs:
no background work or system reminders without a push server, downloads only while the app is on
screen, local Whisper probably too heavy for iOS memory (about 2 GB, `docs/research/model_problem.md`),
and Safari has never been tested. The hosting must move off GitHub Pages before learners install,
because a PWA's storage belongs to its origin. Live at
**https://onspot.khizardevelops.workers.dev** as Cloudflare Workers static assets; not
device-verified. The brief is `docs/prompts/ios-focused-pwa.md`, tracked in
`docs/planning/ideas.md`. This replaces the Tauri iOS route in "iOS is deferred, not partially
built" (2026-10-25) below.

### The PWA is deployed as Cloudflare Workers static assets via `cf` (2026-11-06)
User chose Cloudflare (over Netlify/GitHub Pages), has no iPhone/iPad yet (only a macOS VM on an
external drive), wants iOS launch images, and wants local STT/voice downloads kept while cloud is
recommended on iPhone. The original Pages plan was superseded by the `cf` CLI's current path:
- **Host:** `cf pages deploy` reports legacy Pages unsupported; `cf deploy` detects SvelteKit and
  refuses to build it. `cf deploy --prebuilt` accepts a Build Output Specification, so
  `scripts/cf-deploy.sh` builds the SPA, assembles `.cloudflare/output/v0`, and deploys a Worker
  named `onspot` at the account's `workers.dev` origin. The legacy Pages project
  `onspot-4k1.pages.dev` created while probing is empty and unused; `wrangler.toml` was removed.
- **SPA fallback:** `worker.config.json` uses
  `assets.notFoundHandling: "single-page-application"`. The Pages `_redirects` rule is rejected as
  an infinite loop by Workers assets and was removed. `static/_headers` **is** applied (verified
  live).
- **Headers:** COOP `same-origin-allow-popups` + COEP `credentialless` keeps the Google Identity
  Services popup working, at the cost of cross-origin isolation. Local WASM stays single-threaded
  on production. Do not switch to `same-origin` without testing Drive in Chrome and Safari.
- **Asset limit:** Workers caps a file at 25 MiB. The WebGPU-only ORT binary is 26.5 MiB and is
  omitted; the default WASM runtime (23.5 MiB) stays. Local WebGPU is unavailable on this host.
- **Service worker API:** SvelteKit 3 removed `$service-worker`; use
  `$app/service-worker` (`self`), `$app/manifest` (`immutable`/`assets`) and `$app/env`
  (`version`), with `resolve('/')` for the registration path. It registers only in production web
  builds (`serviceWorker.register: false` + manual registration), never dev/Tauri.
- **Precache policy:** small app shell only. Exclude `piper-wasm`, launch images, sample audio/MP3s
  and the ORT runtimes; cache WASM runtimes on first use. Never cache cross-origin API/model
  traffic. Offline navigations get a cached shell with an absolute app-root `<base>`.
- **Updates wait:** no automatic `skipWaiting`; the learner presses Reload. A waiting worker
  prompts, first install does not.
- **Install UI:** a dismissible card on Apple touch browser tabs (hidden on welcome/Settings and
  once installed), plus a permanent Settings → iPhone and iPad section. Local models remain
  offered; cloud speech is a recommendation, not a forced default.
- **Icons/launch:** generated from `src-tauri/icons/ios/AppIcon-512@2x.png` by
  `scripts/pwa-assets.sh`; splash images are wanted, so 28 portrait/landscape files are committed.
- **CI:** `.github/workflows/cloudflare.yml` installs `cf`, runs the deploy script, and stays
  warning-only until `CLOUDFLARE_API_TOKEN`/`CLOUDFLARE_ACCOUNT_ID` secrets exist. GitHub Pages
  stays up as the old origin until an export-and-move notice and migration period are agreed.

### First run is a `/welcome/` guide, and a key is saved only after it answers (2026-11-06)
User's idea: a first-run onboarding flow asking for a free Groq key, or a ChatGPT / Claude /
DeepSeek / custom key, an ElevenLabs key only if they want cloud TTS, an honest note that cloud TTS
sounds better, and a way back if skipped. Built as a **route**, not a modal: it can be deep-linked,
reopened from Settings → Learning → **Setup guide**, and used by Practice's "Set up LLM" gate. The
`onspot.onboarding.v1` localStorage flag holds `done` or `skipped`; the root layout redirects after
settings and Practice load only when the flag is null and `llmConfigured` is false. The top action
marks skipped only if the guide was never completed, so reopening a finished guide cannot undo it.
The coach step tests the key with `testConnection` on a temporary endpoint; it writes settings only
after a successful answer (or when the learner explicitly chooses "Skip the check"), so a failed
key is never saved. Groq can also become the speech-to-text provider from the same key; the other
providers leave speech local and the final step links to the one-time language-data download. The
voice step asks for ElevenLabs only when cloud is chosen, and says plainly that cloud voices sound
better while on-device voices are private, free and flatter. **Claude is honest:** there is no native
Anthropic adapter in the app, so the "Claude · custom endpoint" card uses an OpenAI-compatible gateway
(OpenRouter or another), states that, and points local servers to Settings → LLM → Local.

### Practice glare follows the live mode and drifts slowly (2026-11-06)
User's idea: blue-green glare in casual, red in exam, app accent outside a session; then "changing
the session mode from exam to casual should change the background glare"; then the red read dimmer
than the blue and should move slowly like Apple's tinted backgrounds. `PracticeScreen` sets
`data-glare` from `$practice.mode` directly: `casual` (brand + brand-2 + brand-3) or `exam` (error
+ destructive). The mode switch only exists in a draft, so the glare reacts there; once a session
has takes the mode is locked. Three large soft blobs sit low in the visible page under the cards and
drift on transform-only animations (38s/46s/52s, negative delays, `will-change: transform`), so the
compositor moves them and the paper never repaints; `prefers-reduced-motion` stops them. Red has a
lower perceived lightness than cyan, so exam uses higher colour strengths (22/18/16%) than casual
(14/12/10%) and a stronger top-left wash (16% vs 10%). The earlier "accent outside a session" state
was superseded by the mode-switch follow-up; the base `--glare-*` values remain only as a fallback.

### Dark depth is a surface ladder plus white catchlights, not shadow (2026-11-06)
User: light mode has depth; dark mode looked like one filter over everything, with components hard
to separate. Measured in the browser: the dark paper texture rendered around `#2c2823` (its
`colorShadow` `#3d3830` lifted it) while the attempt card was `#24211c` and sheets `#1e1c19`; every
surface was within a couple of lightness steps, and black drop shadows are invisible on dark.
Decision: depth comes from **surface lightness**, with a small white catchlight because shadow cannot
describe an edge. The ladder is page `#12110f` → sheet/card `#24211d` → raised key `#332e27`; insets
`#1a1815` and wells `#0d0c0b` sit below the sheet. Borders are light (`#3d372f`, sheet/key lines at
12%) and `--sheet-frost` is 90% card so the blurred paper cannot flatten a card back toward the page.
The dark paper params were darkened (`PAGE.dark` `#12110f / #141210 / #26231f`, `KEY.dark` shadow
`#211d18`). White catchlights: `--shade-light` 0.20, `--glass-shade-light` 0.18, a lit top border on
glass cards, top highlights on attempt/feedback cards, and light header seams. Light tokens and
unshared component styles are deliberately untouched (the `--index-highlight` and `--paper-top-light`
defaults are transparent). Contrast re-checked: foreground/card 13.6:1, muted 7.2:1, faint 5.8:1,
brand 6.2:1, error 6.0:1, warn 8.3:1, good 7.4:1.

### The translation note is a paged sticky note (2026-11-06)
User: take inspiration from a sticky-note mockup (washi tape, folded corner, tab header, typewriter
source, stitched word pairs); then put "Each word" at the far right; then keep alternatives from
stacking when long. Implemented:
- **Paper and tool header.** Pastel note paper, washi tape at the top-left, folded bottom-right
  corner, a slight `-0.4deg` tilt (none on phones), dashed header rule. The active variant is a
  dark ink tab (light tab in dark); "Translation" is muted; the disclosure controls are handwritten
  Caveat in wavy blue.
- **Order.** The close X leads the header; the variant control gets `margin-inline-start: auto` and
  ends exactly at the note's right edge (verified at 390px: toggle right = heading right = 357px).
  On phones the decorative mark is hidden so the longer "Hide each word" label still fits the row.
- **Type.** Translation lines use Courier Prime regular (400 face imported); word-pair source and
  meaning stay bold for mapping clarity. The connector is one clean 1.5px line fading at both ends,
  not a dashed/dotted stitched line, which rendered badly at small sizes.
- **Variants are paged, primary first.** Every idiomatic rendering is a page: page 1 is
  `translations.idiomatic`, pages 2+ are `idiomaticVariants`. Only the current page is rendered
  (`idiomaticPageIndex`, `currentIdiomatic`) with a compact `‹ 1 / 4 ›` pager at the right of the
  note header. The default is page 1; the pager resets on a view change or translation regeneration,
  wraps at both ends, and the note height stays constant. Alternatives after page 1 carry the small "or" prefix;
  a single rendering has no pager. Controls are 24px on desktop and the 36px touch floor on coarse
  pointers. The translation line is `aria-live="polite"`. The old "+N alternatives" disclosure was
  removed: the pager itself is the progressive disclosure, and it saves more space.

### Reminders are checked when the app is open; voice is a setting, not a default (2026-11-06)
User idea: optional Duolingo-like practice reminders, off/on, frequent or infrequent. Built as an
opt-in, off-by-default preference: Frequent ≈ one day, Infrequent ≈ three days after the last take.
The clock is the newest saved session's latest attempt (plus a device-local timestamp written when
a take is saved, so it resets immediately). A due reminder shows in Practice's normal notice strip
with **Start speaking** and **Not now** (snooze one cadence); it is checked on launch, on return to
visibility and every five minutes. With notification permission, one system notification per due
period is sent only while the app is hidden (`platform/notifications.ts`). Deliberately **not**
built: background scheduling while the app is closed, which would need a Tauri notification plugin
and platform scheduling (and web push needs a server). The Settings copy says the nudge appears when
onspot is opened, so it does not promise a wake-up. Download completion uses the same notification
path plus a 6 s toast, because the progress bar may be out of sight.

### Word-for-word mapping reads left to right (2026-11-06)
The **Each word** breakdown under a Word-for-word translation is a wrapping row of columns, not a
vertical list: each column holds the source word, a 1px rule, then its translation, all centred
(`AttemptCard.svelte` `.vocab-list` / `.vocab-entry`). The pairs follow the sentence order, which a
vertical list lost. The same layout is used on phones; a five-pair example fits one row at 390px.
The learner asked to see the mobile result and may later want phones reverted to the earlier
vertical list; that would be a `@media (max-width: 640px)` override, not a change to the markup.

### A session export is Markdown, built from the stored take (2026-11-06)
Session transcript export (`utils/sessionTranscript.ts`) reads the session, its attempts and each
attempt's corrections from the database rather than the live view, so History and Practice export
the same thing. It writes Markdown: title/date/mode, then each take's prompt, "You said", the
correct version, the explanation with tags stripped (`speakableExplanation`), the follow-up, stored
translation variants and the correction list. Markdown was chosen over `.txt` because headings and
bold labels stay readable in a browser, an editor or a printout. It uses the Tauri save dialog where
one exists and `browser-fs-access` elsewhere, matching the database export. The capability guide
lives in Settings → Learning because it describes the coach itself, not a per-session action.

### Automatic model choice replaces manual picking and the rotation setting (2026-11-01)
User: "why tf is this even an error warning? … look at all the daily and per minute limits and
intelligently rotate … in order of accuracy", then "the user shouldn't really have to manually
select … auto select based on the text size, current limits, and if the target language requires
higher frontier models". The warning came from a saved `openai/gpt-oss-safeguard-20b` (a
classifier, 2K TPM). Decided: `llmModel: 'auto'` (Automatic, the default; a picked model pins
that model alone; `llmRotation` removed). Candidates per provider in `providers.ts`
(`automaticModels`): Groq most accurate first (120B > Qwen 3.8 27B > 20B: free, limit-bound),
DeepSeek cheapest first (Flash > V4 Pro: paid per token). Each model has the least-resourced
language level it is trusted with; a language's level is its Common Crawl share (CC-MAIN-2026-43:
≥1 % high, ≥0.1 % medium, else low; `webTextPercent` in the registry), and a request's level is
the lower of the studied and instruction languages, so Urdu explanations use only 120B /
V4 Pro. `pacing.ts` takes the first candidate with room within the task's patience; Groq's
published limits plus refusal-stated ones (Qwen 3.8 OTPM 1,000) and the day's use (live headers,
else this device's ledger) only *steer* (models expected to lack room go last, never refused), so
a paid plan is not throttled to free numbers. The monitor warns only when every candidate is low
or out. Migration: a saved preset model or a non-chat model → Automatic once
(`onspot.migration.automatic-model` marker), so a later explicit pick of 120B stays. The
trust levels are a judgement from model size, not measured: see assumptions.md.

### "Did you mean" shows or hides the changes (2026-11-01)
User: a toggle to see "the final corrected version or the version with the mistakes correction
visible in it". `AttemptCard` "Show changes / Hide changes" beside "Whole text / Fixes only":
changes view (default, as before) puts the said words struck through right before each fix
(`replacedBefore` from the `correctedPassages.ts` word diff; `.said-words`), clean view has no
marks.

### Own title bar on the desktop; the AppImage on X11 (2026-11-01)
User: the system title bar is "too thick and ugly … a custom minimal thin window bar which will
change colour with dark mode and light mode"; then the AppImage's maximise/restore left the page at
its old size and resizing lagged. Reproduced with KWin scripting (maximise/restore on monitor 2,
screen captures): the AppImage runs native Wayland with its bundled Ubuntu 22.04 GTK 3.24.33 and
WebKitGTK, which mis-size the page after restore; the same AppImage with `GDK_BACKEND=x11`, the
Flatpak (GNOME 51) and the host-library debug build all resize correctly. Decided:
`display_backend.rs` sets `GDK_BACKEND=x11` only inside an AppImage (and only if unset and an X
server exists), so the other packages keep Wayland. The title bar: `decorations: false` on
Windows/Linux and `WindowBar.svelte` (28 px = macOS's title bar height, page paper, `--sheet-line`
hairline, 44 px controls, Windows 11 close red); macOS keeps native traffic lights via an overlay
title bar in `tauri.macos.conf.json` instead of imitation buttons. No app name or logo in the bar:
the page header below already carries the mark.

### Pace LLM requests and rotate Groq models instead of failing on 429 (2026-11-01)
User: "better error handling and also error preventing by rotating the groq models … if the prompt
is longer then allowed tokens per limit then we need to chunk it". Groq's per-minute allowances
refill continuously ("2 tokens over → try again in 15ms"), so `adapters/llm/pacing.ts` keeps a
token bucket per key+model (TPM, and OTPM where stated), charges each request before sending,
waits the moment it needs, or moves to the next model of `GROQ_ROTATION_MODELS` (120B → Qwen 3.8 →
20B). Only limits the provider stated are paced (a paid plan must not be throttled to free limits);
the first refusal teaches them (ledger, 24 h). Feedback waits up to 45 s for the learner's model
(20B broke JSON and lost corrections on a long take); translations/meanings rotate after 3 s.
Setting "When a model is busy" (`llmRotation`, Groq only). Long work is split instead of enlarged:
evaluation in ≤260-word parts (joined: corrections in order, first note, mistakes interleaved, last
follow-up), translations in ≤80-word parts, hover meanings per ~90-word section on demand.

### Translations only when the learner asks (2026-11-01)
User: "the translation should not be auto generated, only when the user deliberately choose to
generate translation". The `translationMode` setting and the evaluation's `includeTranslations`
path are removed; cards start with translation off; a shown-but-empty note offers "Translate".

### Translate what the learner meant, not what was transcribed (2026-10-31)
User: translations should be of "Did you mean to say?", not the attempt "which can contain utter
nonsense"; with no errors, "You said" = "Did you mean to say?". Version 3 sets mark the change;
old transcript translations are hidden and replaced lazily (active card or on request) to avoid a
burst of LLM calls when an old session opens.

### Phones get the bar at the bottom (2026-10-31)
User, after the composer merged into the top bar: "the fix for mobile should be that the whole
navbar should be at the bottom". On every page at <=640px the bar is a bottom bar (thumb reach
for the mic and navigation); desktop and tablets keep it at the top.

### The composer merged into the top bar (2026-10-31)
User: merge the navbar and the bottom prompt bar to save room. The prompt became the page heading
(the session title, which mostly repeated the prompt's topic, moved to the line under it). The
prompt stays visible while recording, because the learner talks about it; the live level and
progress go beside it (desktop) or in the bar's second row (phones). Navigation folds into ☰ under
900px of bar width rather than only on phones. Trade-off noted: on phones the mic is now at the top
of the screen instead of under the thumb.

### The Feedback bookmark is a paper tab on the sidebar's edge (2026-10-31, replaces the ribbon below)
User: the bookmark pokes out from the side, attached to the sidebar, tucked behind it while open and
untucked with animation on collapse; it must be paper (not a satin ribbon) and poke out less. Hence a
30px divider tab under the sidebar, riding its edge. The error filter keeps neo's round track and
keys (the user asked to undo squaring them); the stats/close keys beside it stay 4px.

### Collapsed Feedback is a bookmark, not a rail (2026-10-31)
User: collapsing should hide the panel completely, leaving only a bookmark poking out with the error
count. The 64px desktop rail and 36px tablet handle are gone; the takes get the full width. The
ribbon hangs from under the top bar at the right gutter (above the paper timeline, right of the
cards) and is teal at zero errors so a clean take does not look alarming.

### Feedback panel follows the user's notebook mockup, adapted (2026-10-31)
Kept from the mockup: notebook page, pinned header with paperclip, icon-only inset filter track with
badges, taped white cards with one-line corrections, bottom-sheet stats in one row. Adapted: the
by-type filter (no place in the mockup) lives behind the header's filter name; a close control was
added (the panel collapses on desktop and is a sheet on phones); the panel's duplicate playback
buttons were removed; app fonts and tokens replace Lora/Google Fonts; dark-mode variants added; the
mockup's centred 420px demo container does not apply (the panel is already a 330–440px column).
**Trap found:** the root layout styles `:global(.paper-key)` (the hidden paper-texture canvas) with
`visibility: hidden; pointer-events: none`; any element given class `paper-key` vanishes and leaves
the accessibility tree. Header keys use `header-key`.

### Jumps and locks use the stack's timed scroll, never native smooth scrolling (2026-10-31)
User: a timeline click took too long and the card crawled "at the speed of an ant" into place. That
was `scrollTo({ behavior: 'smooth' })`: long distances and a long ease-out tail. Timeline jumps,
clicks on the pile and the lock after a scroll now call `animateTo` (stack positions, easeInOutCubic)
with `240ms + 45ms × cards`, capped at 650ms. Measured: neighbour 315ms, 19 cards 645ms, the last
30px in under 20ms; a wheel notch is locked on the next card within ~465ms. The new-take drop keeps
its deliberate 1050ms.

### The pile scrolls like text: down digs into older takes (2026-10-31)
User: inside a long card scrolling is "inverted" relative to the cards. With the demo's mapping,
scrolling down moved the text up but dropped the next card down. Rather than change the look (cards
still drop from the slot, newest on top), the mapping is reversed: scrolling down lifts the top card
up and away (older takes beneath), scrolling up drops newer ones back. Both motions now follow the
wheel and the finger, the newest take is at scroll 0 (no scrolling to the end on load), and the
timeline lists newest first so its dot moves with the scroll. The demo's position math is otherwise
unchanged (only `scrollProgress` is mirrored).

### Translations sit on a yellow sticky note (2026-10-31, replaces the plain notes below)
The plain margin-labelled lines were too subtle: on a ruled card they read as the take's own text
(user, angrily: "no UI to indicate that these phrases are now translation"). The section is now a
sticky note stuck on the card (own pale-yellow paper over the rules, bottom lift, folded corner,
amber "Translation" header and labels; dark: muted olive paper). Note: the user's screenshot of the
plain version also showed the *old* markup without its old CSS, a half-applied hot update in their
tab; the dev server was serving the new component. A reload fixes that state.

### Translations are notes on the card, not boxes (2026-10-31)
User: the translation UI "is really bad and does not match". Teal-tinted rounded boxes and raised
chips read as a different app on the paper cards. Variants are now margin-labelled lines in the
explanation's ink, toggles are pencil-underlined text, the word breakdown is a notebook vocabulary
list. The follow-up's Show English uses the same `.pencil-link`.

### Phones: secondary panels open from the top bar; 36px touch floor (2026-10-31)
User: the phone timeline strip and the Feedback handle took too much room, the prompt card was too
big, the buttons were too big, the bar too tall. On phones the timeline and Feedback are top-bar
buttons (the paper drops from the top of the stage; Feedback stays the existing bottom sheet), the
composer is a single row with icon-only round actions (their labels become `aria-label`s), and
Exam/Casual lives in the ⋯ menu. The touch floor is 36px, deliberately under the 44pt/48dp
guidance, because the user asked for smaller buttons; it is one token (`--touch-target`) to raise
again. The timeline toggle carries `data-timeline-toggle` so the paper's outside-tap close does not
fight it.

### Attempt cards are paper index cards (2026-10-31)
User: "the cards need to look like they're made of paper; the theme is stationery, paper, DIY". The
paper lives on AttemptCard (the card's own look) and the tape and shadow on the pile's shell
(physical placement). Ruled lines are a body background so they scroll with the text; they are
faint enough to read as texture, since text sizes do not line up with them.

### Navigation moved from the rail into a per-page top bar (2026-10-31)
User: remove the vertical navbar, move its buttons into the top bar (which had a lot of empty space),
free the rail's width; and "the whole app needs to work on a phone". Only Practice had a top bar, so
`AppHeader.svelte` is shared and **each page renders its own** rather than the layout owning one: a
layout-wide bar would have pushed the Feedback panel down by its height, while a page-level bar sits
above the attempt stack only. Navigation is on the bar's left so it stays in the same place on every
page (a right-aligned cluster would jump between Practice's stage column and the full-width pages).
Icon keys with tooltips, as on the rail; text labels did not fit Practice's 694px stage at 1024px.
Phones keep the disclosed ☰ menu, now inline at the bar's end instead of a fixed overlay. Measured
at 1280×900: the attempt stage grew from 833px to 883px wide and the bar is 67px (the old session
header was 79px).

### Timeline hover: hover the static sheet, move only its inner lift (2026-10-31)
The hovered element itself slid 12px left and scaled, so a pointer near its right edge ended up
outside it, the hover ended, it slid back under the pointer, and it looped. Hover now lives on an
outer element that never transforms; the visual lift is a child (the hover still covers the moved
paper, because hit-testing a transformed child counts for its ancestors). Touch gets an explicit
tap-to-open state, and `:hover` expansion is limited to `(hover: hover)` so phones do not get sticky
emulated hover.

### Selections are drawn as a highlighter, per token (2026-10-31)
User: "the selection highlight should be like an actual highlighter". `::selection` and the Custom
Highlight API only allow colours, not shapes, so the native selection colour is made transparent and
the selected words are inked with classes on their own elements. Wrapping the range in one `<mark>`
was rejected: re-parenting the word nodes would destroy the live selection (it is anchored in them).
So every token keeps its element (gaps became spans), the band is identical on each so it joins without
seams, and only the first and last tokens get the pooled ink and the chisel `clip-path`. The ends
overrun the words by 0.22em using a negative margin plus equal padding, so layout never shifts. A
stroke that wraps keeps flat ends at the line break (detecting wraps was not worth it).

### Attempts are a stack of index cards with a paper timeline (2026-10-31)
User request, from their HTML demo (`~/Downloads/card-scroll+timeline-component.html`): takes drop
from a slot under the header onto a pile; the card beneath blurs only after the drop is 35% along
(not linear); a torn aged-paper timeline on the right is the mini-map. The demo's scroll math is kept
as-is in `components/cardStack.ts` (`stackPosition`, `cardPose`, `scrollTopForCard`). Adapted to the
app: the scroll container is the Practice stage, not the window (so no `--header-height`; the
session header is already fixed above it); cards are capped to the stage and scroll inside
themselves (takes run to 5 minutes; the demo's cards are short); the timeline sits on the stage's
right edge with room reserved beside the cards, and is hidden under 560px of stage width.
Additions the demo lacks, each for a reason:
- **Locking onto a card when scrolling stops.** Free scrolling left half-dropped stacks, and a tall
  card on top could capture the wheel mid-drop. CSS `scroll-snap-type: y mandatory` was tried first
  and dropped: Chromium's precise wheel deltas snapped straight back (one 100px notch never moved a
  410px card) and WebKit's behaviour differs again. A JS lock 120 ms after the last scroll event
  (`lockedCard`: >10% of a card in a direction goes on, less falls back) works the same everywhere;
  a held finger/button defers it.
- **The card on top is the selected take** (supersedes "scrolling never selects an attempt", which
  made sense for a list with several visible cards).
- **Buried cards fade out past depth 3** and stop being painted, so a long session does not composite
  dozens of 8px-blurred layers; tall deep cards would otherwise also stick out of the pile.
- **The timeline's drop shadow is a `filter: drop-shadow` on a wrapper:** the demo's `box-shadow` sits
  under a `clip-path` and is clipped away, so it never showed.
- Arrival animates in stack positions, not pixels: the composer changes height as the take lands,
  and the stage's resize otherwise derailed the drop (seen as a stutter in testing).
- Fonts are self-hosted (`@fontsource/caveat`, `@fontsource/courier-prime`, OFL); Linux has no
  Courier New or Caveat, and no font CDN is allowed.

### Selection snaps to whole words; touch keeps native handles (2026-10-31)
A word is the atomic unit (user request: like double-click-and-drag). With a mouse the app owns the
drag (preventDefault on mousedown, word under the pointer via `elementFromPoint`, native selection
set to word boundaries), so the selection is word-granular while dragging, still a real selection
(copy works), and a press under 4 px of movement stays a click that plays the word. On touch, taking
over the gesture would break scrolling, so the long-press handles stay and the selection is snapped
to whole words after a 350 ms pause. The "skip the next click" flag expires after the current input
event, because a drag that ends on another word sends its click to their parent, not to a word.

### Phrases: model-found expressions plus any range the learner selects (2026-10-30)
Word-by-word glosses mislead on multi-word units ("il y a" = "he there has", "pommes de terre" =
"apples of earth"). The gloss call returns expressions with the words; a first prompt over-grouped
ordinary phrases ("avec ma sœur", "nous avons acheté"), so the rule now says an expression is only one
whose word-by-word reading is wrong, with counter-examples, and the label always keeps the hovered
word's own meaning on a second line, so grouping never hides a word. Custom ranges use the native
Selection API (mouse drag, double-click, phone long-press handles all work) mapped to word indexes
via `data-word-index` + `range.intersectsNode`, read after a 350 ms settle; the label goes below a
selection, clear of the phone's selection menu. A drag-select inside a card no longer selects/lifts
the card (`AttemptStream.selectCard` ignores clicks with a non-collapsed selection in the card).
Stored format changed to `{ words, phrases }` per text; the first word-only format is treated as not
fetched, so those takes are glossed again once.

### Word meanings come from the learner's LLM, once per take (2026-10-30)
Hover translations must be in-context ("allé" → "went") and text may leave the device only through
the learner's configured endpoint, so a dictionary API is out. The first hover glosses every word of
the take's texts in one call (numbered words in, `{ texts: [{ glosses }] }` out, padded/cut to the
word count so indexes always align) and stores them on the attempt. Lazy, not per take: a gloss call
right after each evaluation would compete for Groq's per-minute budget and cost tokens for takes
nobody hovers. Mistaken words get the likely meaning in brackets ("[went?]"). Only one label shows at
a time (a module-level owner in `Transcript.svelte`), and it is portalled to `<body>` because cards
sit in a scrolling, 3D-transformed list.

### The explanation speaks like a teacher; the app checks each line (2026-10-30, revised)
Composing every sentence from a template ("You said X. Say Y: Incorrect article usage …") read like
a report (user feedback). Now the model writes the words: `explanation: { note, mistakes: [{ said,
say, line }] }`, where `line` is one natural spoken sentence (≤25 words) and `note` an opening
reaction (≤15 words, never previewing a mistake). The app still validates `said`/`say` (identical,
overlapping, more than three → dropped), keeps a line only if it names the fix and stays under 40
words, adds missing `<wrong>`/`<right>` highlights, and otherwise falls back to a plain sentence
("You said …; say … instead."). Prompt examples must not match a real learner sentence: the model
copied an example's wording verbatim when the input was the example's own scenario.

### The explanation is composed by the app from the model's mistake data (2026-10-30)
Free-text explanations produced, in testing and for the user: "You said X. Say X" (an unclear
phrase reported as a mistake), "Say  (remove it)" (empty fix), invented fixes, and the same mistake
twice. Prose cannot be validated, so the model now returns `explanation: { mistakes: [{ said, say,
why }], note }` and `composeExplanation` (`adapters/llm/explanation.ts`) drops fixes with the same
words (`sameWords`), mistakes overlapping one already named (`overlappingWords`), keeps three, and
writes "You said <wrong>…</wrong>. Say <right>…</right>: why." / "Leave out <wrong>…</wrong>: why." /
the note / "That was all correct." The fixed English phrases are the language of instruction's;
another instruction language means translating them. Corrections with the same words as their
original are dropped too. A model that still returns prose is accepted as markup. Stored format is
unchanged. Remaining variance is judgment (whether an odd phrase is a mistake), not broken output.

### Replies auto-play reliably: prime the player in the tap, never fail silently (2026-10-30)
WebKit (Safari, the Tauri desktop webviews) lets an element play sound on its own only after it
played inside a user gesture; the app's `play().catch(() => {})` hid refusals. Start and Stop now
call `primeAudioPlayback()` synchronously (0.1 s of silence on the shared element, once, ignored by
the player state), and a `NotAllowedError` shows "Tap ▶ to listen". Verified: real take under
Chromium's normal policy auto-plays; the refusal notice with a stubbed `play()`. Playwright's
scripted calls count as user activation, so a real WebKit refusal was not reproducible here.

### An attempt has three spoken tracks; the explanation is tagged text (2026-10-30)
- **You said** speaks the transcript verbatim (mistakes included) with the target voice.
- **Did you mean to say?** is `correctedText`: the learner's sentence with every error and warning
  fixed, natural but faithful (no added/dropped content, no optional suggestions); identical to the
  transcript when nothing needs fixing, in which case the row is replaced by a "Correct" pill. It
  replaced the free `naturalSpeech` rewrite, which could differ even for a correct take.
- **Explanation** is in the language of instruction (`translationTarget`), ≤60 words, the three most
  important mistakes, and always ends with a target-language follow-up question. Every
  target-language span is wrapped in `<wrong>`, `<right>`, `<key>` or `<ask>`: the tags drive the
  highlights and mark language, so a future local voice can route tagged spans to the target voice.
  Inline tags were chosen over a JSON segment array: fewer tokens, natural for LLMs, and a tolerant
  regex parser (unknown/unclosed/nested tags dropped) keeps malformed replies readable.
- Storage: migration 7 **adds** `explanation` and copies `summary`; `summary`/`natural_speech` stay
  as unused columns so an older app version can still open a synced database (renaming would break
  it). The explanation auto-plays after a take; without cloud TTS the correct version plays.
- The follow-up question is its own field, `followUp: { question, translation }` (migration 8), not an
  `<ask>` tag: the translation (language of instruction) is hidden until the learner reveals it, so
  they try the target language first. The spoken explanation ends with the question; the translation
  is never spoken. Old `<ask>` markup is still parsed and lifted into the same block.
- Explanation audio is **cloud-only** for now (user decision, 2026-10-30): Piper voices only speak
  the target language, and the user will decide the local approach.

### ElevenLabs: free plans cannot use Voice Library voices; no hard-coded voice ids (2026-10-30)
Free accounts get HTTP 402 `paid_plan_required` for library voices. `/v2/voices` gives no plan
requirement (`available_for_tiers: []`), but library copies carry `sharing.status: "copied"`. The
picker therefore reads the plan from `/v1/user/subscription` and hides those on `free`. The old
"built-in" ids were wrong by now: `21m00Tcm4TlvDq8ikWAM` (Rachel) resolves to "Janet",
`AZnzlk…` to "Elara", `MF3mGy…` to "Peter", `TxGEqn…` to "Craig" (all paid library voices). Premade
voices (category `premade`) work on every plan; the default is Alice `Xb7hH8MSUJpSbSDYk0k2`.
Because a key restricted to text-to-speech cannot read its plan, library voices are listed only when
the plan is **known** paid, and a 402 at speech time self-heals (remember the key, switch to Alice,
retry, toast) rather than surfacing an error after the learner has spoken.

### Usage monitor: provider granularity, labelled sources, counted where unreadable (2026-10-30)
Limits are shown the way providers enforce them (Groq/OpenAI per model per organization,
ElevenLabs/DeepSeek per account). Browsers cannot read `x-ratelimit-*` (not CORS-exposed), and even
the headers never carry tokens/day or audio limits, so a device-local ledger counts usage against
Groq's dated published limits; live headers (Tauri), refusal bodies and account APIs override counts
where available, and every figure says which source it is. Linear refill (measured) ages readings.
Groq is shown **per model** with a picker defaulting to the model in use (user request), because
each model has its own budget and ceilings; Groq's Free and Developer tables are both kept and the
plan is inferred from live headers. The ledger lives in `localStorage` keyed by a key hash, never the
synced DB. Estimates convert
limits into takes/read-alouds/minutes because that is the decision a learner makes. A rejected
alternative was a "Check now" probe call: in the browser it cannot read the headers either, and on
desktop every real call already refreshes them.

### A voice list is a modal, not a dropdown (2026-10-25)
An ElevenLabs account can hold 100 voices and every option needs a metadata line, so a popover grew
taller than the section it belonged to and covered the API key, model and preview. Voices therefore
use `components/settings/VoicePicker.svelte`: a compact row trigger (selected name + one detail line)
that opens a dialog with a search field, a scrolling list and a pinned footer for the section's own
actions plus Done. Rules that come with it:
- Only the list scrolls; the dialog caps at `min(38rem, calc(100dvh - 4rem))` so a short phone
  viewport still reaches Done.
- Arrow keys/Home/End walk options; Home/End stay with the text field while searching.
- The search field auto-focuses **only on `pointer: fine`**. Auto-focus on touch opens the keyboard
  over a list the learner is usually just scanning. neo's dialog focuses its first control after a
  100 ms debounce, so the focus call waits ~130 ms and backs off if focus already moved inside.
- The 12px detail line cannot use `--muted-foreground`: it measured 3.91:1 on the tinted selected
  row in light mode. It uses `color-mix(in srgb, var(--foreground) 62%, var(--muted-foreground))`
  (7.65–9.93:1). Any future small secondary text on a tinted surface needs the same check.

A plain `SettingSelect` is still correct for short, label-only lists (provider, model, level).

### Settings hydration never reverts a choice the learner just made (2026-10-25)
`initSettings()` reads the database on startup and after a restore, then assigned the whole snapshot
with `store.set(loaded)`. On a cold start the read takes long enough that a click on a Local/Cloud
switch could land first and be silently undone, which is a real data-loss-shaped bug (the learner
sees the toggle move back, and the next render disagrees with what they chose). Settings now:
- records any field that changed while `hydrated` is false (`pending`),
- re-applies those fields over the loaded snapshot,
- sets `applying` around the hydration write so it is never persisted back (which would bump the
  sync revision right after a download).

Every write to settings in the app is user-initiated (`setSetting` from a control, or the first-run
picker), so nothing in the background can sneak into `pending`. The `hydrated` gate still keeps
defaults for fields a restored database lacks from being written.

### Each step is Local or Cloud; no global preset (2026-10-25)
The app names the three steps **Speech-to-text**, **LLM** and **Text-to-speech** (the internal
`sttMode`/`correctionMode`/`ttsMode` names are unchanged). They are independent choices:
- **Speech-to-text:** Local Whisper, or Cloud Groq `whisper-large-v3-turbo`.
- **LLM:** a cloud LLM (Groq/DeepSeek/custom), or a **local OpenAI-compatible server**
  (LM Studio, llama.cpp, Ollama, vLLM, …). The local option is an endpoint, not an embedded model;
  its key is optional. `chatCompletion`/`listModels` do not require a key, and the LLM client
  uses the Tauri HTTP plugin on desktop so a local server does not need CORS.
- **Text-to-speech:** Local Piper, **ElevenLabs**, or an OpenAI-compatible speech API (OpenAI
  official or a local server). Both cloud providers remain first-class. Their keys, models and
  voices are stored in separate fields (`elevenLabsModel`/`elevenLabsVoiceId` vs
  `ttsApiBaseUrl`/`ttsApiModel`/`ttsApiVoice`) so switching never destroys the other setup.
  ElevenLabs uses `POST /v1/text-to-speech/{voice_id}` with `xi-api-key`, `eleven_multilingual_v2`
  (or turbo v2.5), and `output_format=mp3_44100_128`; voices come from `GET /v2/voices`. The MP3 is
  decoded with `AudioContext` and cached like every other spoken reply.

`stores/processing.ts` derives the requirements; the Settings rows, download footer and Practice gate
all consume it, so they cannot disagree. `stores/languageData.ts` checks/downloads **only the local
parts the current choices need**; cloud-only setups need no speech downloads.

**No global preset.** The earlier Balanced/Cloud/Private shortcuts were removed: a preset hid the
per-step choice the learner is actually making. Settings has two tabs, **Learning** and **Data**;
Learning contains the language card and one row per step. Each row has a Local/Cloud segmented
control and an inline disclosure; the rows are independent, only one detail is open at a time, and
changing a row's mode opens that row. The disclosure uses a `0fr`/`1fr` grid transition so the
detail components stay mounted, and the inactive detail is `inert`. The first-run picker asks for
the three Local/Cloud choices after the language. Practice links to `#speech-to-text`, `#llm` or
`#text-to-speech`; the older `#transcription`, `#ai-provider` and `#voice` anchors still focus the
same rows.

**neo-svelte 1.2.0 trap:** a `NeoSelect` (our `SettingSelect`) sets `indeterminate`/`focused` in its
cleanup, which Svelte rejects as `state_unsafe_mutation` if it unmounts during a tab/mode switch.
Keep tab content and the correction/read-back branches mounted and hide inactive ones with CSS.
Transient **model** lists use a text input plus clickable fetched options instead of swapping in
a select (voices use the `VoicePicker` modal, see above). This is why the Settings page uses
`class:hidden` rather than `{#if}` for those regions.

### Cloud sync is a whole-database snapshot with a content revision (2026-10-25)
Sync moves the same `.sqlite` image as Export/Import. Both sides are compared before anything is
written; upload is safe, and a download (which replaces local data) needs an explicit choice.
Change detection uses a **device-local monotonic revision** in `localStorage`
(`src/lib/adapters/db/revision.ts`), bumped by every `SqlDatabaseAdapter` write that changes learner
data; `setSyncMetadata` does not bump it. `sync_metadata` still stores the remote id/etag and a
readable copy of the revision.

Byte hashing was tried and rejected: three consecutive exports of an unchanged database differed in
the header change counter (offset 24) and free-page contents (~90 bytes), so a raw-image hash always
looked like a local edit. A logical fingerprint would work but costs a full dump on every sync; the
counter is exact and O(1). The synced revision is captured **before** an upload so a write during
the transfer is caught by the next sync. A download goes through `importSqliteBytes()`, which
reuses the restore header/schema checks, storage pre-check, rollback and rehydration; the native
path additionally scans the schema text (`isOnspotDatabase`) because only the web worker validates
with SQLite itself.

### Google Drive sync: appDataFolder, desktop loopback PKCE, web Google Identity Services (2026-10-25)
The backup lives in `appDataFolder` with the `drive.appdata` scope, so it is app-private and does
not appear in the learner's normal Drive listing. Upload is resumable because the database carries
base64 audio.

Desktop uses the installed-app authorization-code flow with PKCE and a loopback redirect:
`src-tauri/src/oauth.rs` binds `127.0.0.1:0`, the system browser handles consent, and the webview
exchanges the code and keeps a refresh token in `localStorage`. The **web build uses Google
Identity Services' token client** instead: Google's public web clients cannot exchange an
authorization code without a client secret, so PKCE is not available there. That is the one
deliberate deviation from the inception's "PKCE" wording; the web token lasts about an hour and the
learner reconnects. Client ids are build-time (`VITE_GOOGLE_CLIENT_ID_DESKTOP/_WEB`), not secrets.
Mobile Drive sync is deferred; the UI hides it on Android/iOS.

### WebDAV: `webdav` in the browser, Tauri HTTP transport elsewhere (2026-10-25)
The browser uses the `webdav` package and therefore needs the server to allow the app origin via
CORS. `webdav@5.10` imports `@buttercup/fetch` directly and exposes no transport hook; a Tauri
webview `fetch` is subject to the origin policy, so the desktop/mobile path implements only
PROPFIND/MKCOL/PUT/GET over the Tauri HTTP plugin. Basic auth credentials live in `localStorage`,
never in the synced database. The HTTP capability is broad (`https://*`, `http://*`) because the
learner supplies the server URL; keep it in mind when reviewing permissions.

### iOS is deferred, not partially built (2026-10-25)
The inception lists mobile as a later iteration. Android is built and verified; iOS needs macOS +
Xcode, `tauri ios init`, microphone usage descriptions, code signing and a whisper.cpp CMake build
for iOS. This Linux machine cannot produce or test any of that, so there is no iOS project and no
claim that it works. `currentRuntime()` reports `ios` and Google Drive is hidden there so the shared
code is ready. See `docs/architecture/platforms.md`.

### Linux desktop microphone: the app grants WebKit's user-media requests (2026-10-06)
WebKitGTK (the Linux Tauri webview) denies `getUserMedia` unless the app handles its
`permission-request` signal; the desktop app showed "Not allowed: the microphone".
`src-tauri/src/microphone.rs` (Linux only) enables media streams and allows only
`UserMediaPermissionRequest`s. Windows/macOS/Android use the OS prompt. Verified via tauri-driver.

### bun is the package manager; Node stays the runtime (2026-10-06)
`bun install` / `bun run` / `bunx` replace npm (lockfile migrated from package-lock.json with
identical top-level versions). The benefit is install speed and one tool; it does not affect the
app (WebView + Rust). Vite/SvelteKit are not run on the bun runtime (`--bun`): SvelteKit 3 / Vite 8
were freshly migrated and the app leans on workers, WASM and Tauri, so that is risk without gain.
The four packages with install scripts (sharp, onnxruntime-node, protobufjs, @parcel/watcher) were
already blocked under npm 12 and are equally skipped by bun; the app needs none of them. CI uses
oven-sh/setup-bun.

### STT: native whisper.cpp in the desktop and Android apps (2026-10-04)
The apps run whisper.cpp natively through the in-repo Tauri plugin `src-tauri/plugins/speech`
(whisper-rs 0.16, `ggml-small-q5_1.bin`, 190 MB). Measured: WER 5.8% on desktop and phone,
rtf ~0.75 on the phone (S24 FE) and below 1 on a busy laptop, ~600 MB for the whole Android app
with the model loaded, against ~1.9–2.1 GB extra for Transformers.js. The browser build keeps
Transformers.js. `src/lib/speech/stt/localEngine.ts` is the only place that picks the engine.
Supersedes the 2026-09-30 "stay on Transformers.js" and the WebGPU-spike decisions. CPU only for
now; Vulkan is a later step.

### Android IPC and TLS traps (2026-10-04)
- Android's Tauri IPC has no binary channel: a `Uint8Array` body reaches Rust as a JSON array of
  numbers, not `InvokeBody::Raw`. `commands.rs::body_bytes` accepts both.
- reqwest's default rustls platform verifier panics on Android without a JNI init step (download
  hangs at 0%; a release build would abort). Model downloads use bundled Mozilla roots
  (`webpki-root-certs` + `tls_certs_only`).
- Tauri rejects commands with the Rust error as a *string*; the practice screen only shows
  `Error` messages, so `nativeEngine.ts` rethrows strings as `Error`.

### LLM: GPT-OSS uses reasoning_effort=low (2026-10-04)
At default effort gpt-oss-120b's reasoning used ~2100 of the 3072-token evaluation budget and the
JSON answer was truncated (`json_validate_failed`). `client.ts` sends `reasoning_effort: 'low'` to
GPT-OSS models only: 3/3 valid, ~4 s.

### STT on WebGPU: whisper.cpp + ggml WebGPU passes on desktop, blocked on Android (2026-10-04)
Spike on branch `spike/whisper-webgpu`: 190 MB vs 299 MB, +0.57/+1.0 GB vs +1.9/+2.1 GB RAM,
rtf ~0.2 vs ~1.9, WER 5.8% vs 5.5% (docs/benchmarks/stt.md). Not yet adopted: Chrome/WebView
blocklist WebGPU on many Android GPUs (Samsung Xclipse confirmed), and the WebView lacks
cross-origin isolation. Adopting it needs a fallback plan for Android (native whisper.cpp in
Tauri, or Transformers.js). Ratchet rejected (dormant since 2024-11); Candle official WASM is
CPU-only.

### SvelteKit 3 migration (2026-10-04, branch `migration`)
Migrated with `npx sv migrate sveltekit-3 --tasks all`. Kit 3.0.0, adapter-static 4, Svelte
5.57.1, Vite 8.3.2, vite-plugin-svelte 7.3.1. TypeScript stays 6.x: Kit 3 and svelte-check peer
`^6` (npm `latest` is 7). Imports use `#lib/...` (package.json `imports`) with explicit
extensions (`.js` for `.ts` modules, `.svelte`); `$lib` no longer exists. tsconfig extends
`$app/tsconfig`, includes `src` + `vite.config.ts`, and excludes the vendored piper-plus glue
`.js` (the new base config type-checks it; it must stay byte-matched, its `.d.ts` types it).
Other deps deliberately not bumped: Tauri JS plugins must track the Rust crates' minor versions,
`onnxruntime-web`/transformers need browser re-verification, `piper-plus`/neo are pinned.

### Practice requires a configured LLM before recording (2026-10-03)
User decision: Start speaking is replaced by "Add API key" (→ `/settings/#ai-provider`) until the
selected provider is usable — Groq/DeepSeek need a key, custom needs URL + model (key optional).
Every take is evaluated by the LLM, so recording without one only fails after the learner speaks.
`startRecording()` enforces the same rule.

### Wrong-language takes are one whole-transcript error (2026-10-03)
User decision: answering in another language must never read as a "Clean take". The LLM reports
`spokenLanguage`; `normalizeEvaluation` replaces the corrections with a single grammar error
("Answered in X instead of <language>") so totals and Insights count it. No schema migration.

### STT runtime: stay on Transformers.js, not whisper.cpp / wllama (2026-09-30)
wllama is llama.cpp for GGUF LLMs; it cannot run Whisper or Piper and there is no local LLM.
whisper.cpp (`@transcribe/shout`) was measured on `/stt-bench/`: ~0.6 GB browser PSS vs
~2.4 GB, 190/264 MB vs 299 MB, q8_0 same WER on eval2 — but rtf 14.6 (q5_1) / 22.7 (q8_0)
against 1.81 on the same machine, and it needs SharedArrayBuffer (absent in the Android
WebView). Evidence: `docs/benchmarks/stt.md`. Revisit only if a WASM whisper.cpp build is
shown to run near real time.

### Japanese TTS: piper-plus engine, not Piper + jpreprocess (2026-09-25)
No jpreprocess WASM exists for the browser; the official Piper Japanese voice needs Piper 1.7's
own OpenJTalk scheme and is non-commercial. piper-plus (MIT) ships exactly the requested
technology (jpreprocess/OpenJTalk G2P in WASM + VITS) and MIT/Apache/PD-data voices. It runs as a
second adapter in the existing TTS worker on our ORT instance; its `PiperPlus` class is not used
(it re-downloads without cache/progress and silently drops Japanese if G2P fails). The 60 MB
phonemizer is fetched from unpkg and SHA-256-verified, never bundled.

Settled calls and the evidence behind them. Reversing one needs new evidence, not a hunch. Raw
measurements live in `docs/benchmarks/`; the summaries below link there rather than repeat tables.

## STT model: `whisper-small q4` (299 MB)
5.5% aggregate WER over three clips, stable across them (4.5-6.8%). The alternatives:
base fp32 9.9%, base q4 11.0%, French fine-tune 21.7%. Costs rtf 1.48 — slower than real time,
accepted because transcript quality is what this app needs.

## Long-form decoding: sequential windows, not pipeline chunking
Transformers.js' overlap merge drops whole chunks without timestamps and swings from 8.0% to
63.2% WER over a two-second stride change; `stride >= chunk/2` never terminates. Sequential
windows seeking to the last emitted timestamp: 7.2%, and ~2x faster.

## Device: WASM, not WebGPU
WebGPU is available here and builds sessions, but returns 92% WER at q4 and 68.8% at int8
against 9.6% on WASM. This reverses an approved decision; the approval was conditional on
quantized weights needing WebGPU, and they do not.

## Precision: q4 only
int8/uint8/q8 all fail to build a session — one broken export under three names, with a 4-bit
`embed_tokens` missing its scale. Confirmed across `whisper-base`, `whisper-base-ONNX` and
`whisper-small`. fp16 fails separately (no float16 path on WASM).

## TTS voice: `Piper Tom (M, medium)`, decided by listening test
STT-style benchmarks (rtf, round-trip WER) measure speed and intelligibility, not how a voice
sounds — so the TTS choice was made by ear, not by the numbers `docs/benchmarks/tts.md` tracks.
Ranked 2026-09-13: 1) Piper Tom (M, medium) — needs an EQ boost in the high end and more
loudness; 2) Piper UPMC, jessica (#0); 3) Piper Siwis (F, medium); 4) Piper UPMC, pierre (#1).
`Piper MLS (medium)` (125 speakers) kept unranked for later individual auditioning. Removed
from the registry entirely (not just unranked): `Piper Siwis (F, low)`, MMS-TTS French at all
three precisions, Audio8 TTS 0.6B (remote), Web Speech API — each lost the listening test or a
technical gate. Their evidence stays in `docs/benchmarks/tts.md`.

## Rejected: `whisper-small-cv11-french`
Best single-clip score of any model (2.4% on set1) and the worst aggregate (21.7%). Truncates,
emits filler dots, mangles proper nouns. Kept out of the registry with a comment saying why.

## Rejected: Kokoro-82M for French
kokoro-js ships a frozen English-only voice registry; `ff_siwis` downloads but cannot be
registered. Its own model card grades French **B- on <11 hours**, a single voice. Its G2P
dependency (`phonemizer`) is English-only too.

## Rejected: Matcha-TTS
No French model exists anywhere. sherpa-onnx's French offering *is* Piper.

## French G2P: `@diffusionstudio/piper-wasm`
The only browser eSpeak build carrying French data. 18 MB, gitignored, shared by every Piper
voice. Call it with the input as a JSON **array**; a bare object aborts with an opaque
emscripten pointer.

## Piper implemented directly, not via `piper-tts-web`
That package pins onnxruntime-web 1.20 and Transformers 3.3. With kokoro-js also present that
would be three Transformers copies and two ORT versions in one page.

## Separate ONNX Runtimes for Piper and Transformers.js
Sharing one via `globalThis[Symbol.for('onnxruntime')]` makes Transformers.js take a branch
that never populates `supportedDevices`, breaking every model load.

## One card per download
Voice, precision and repo differences are separate cards. Speaker-within-a-voice and OS-voice
pickers stay as card config, because they reuse the same weights.

## `eval/` is the single source of truth for test data
Discovered by `import.meta.glob`; never copied into `public/` or inlined into source. Four
genuine transcript errors in set1 and one in eval3 were corrected; `Et bien`/`Eh bien` was
deliberately left alone as contested and acoustically identical.

---

## Product architecture (Phase 1)

### SvelteKit SPA, not the Vite+Svelte starter
The inception requires `@sveltejs/adapter-static` with `fallback: 'index.html'` for a purely
client-side app. Migrated the root Vite project in place, keeping the adapters and utilities.
`prerender` is **false**: `prerender = true` makes adapter-static write a second `index.html`
that the fallback then overwrites.

### COOP/COEP via a Vite middleware, not `server.headers`
SvelteKit's Vite plugin installs its own dev/preview servers and drops `server.headers` /
`preview.headers`. A `configureServer`/`configurePreviewServer` middleware sets them instead.
Verified `crossOriginIsolated === true` in headless Chromium.

### DB abstraction: one CRUD layer over a `SqlDriver`
`IDatabaseAdapter` is implemented once in `SqlDatabaseAdapter`; Tauri and OPFS supply only a
driver. This keeps the two runtimes from drifting and keeps SQL out of stores/components.
`TauriSqlAdapter` translates `?` → `$1` (the plugin documents `$#` for SQLite). Audio is stored as
base64 `TEXT`, not `BLOB`, so both drivers behave identically. `export`/`import` are a portable
SQL dump; a raw `.sqlite` page image is a possible later optimisation for Tauri.

### OPFS uses the SAH-pool VFS in a Worker
OPFS synchronous access handles are worker-only. The SAH pool avoids the async-proxy worker and
is the current recommended backend. It works without cross-origin isolation, but isolation is
still required for ORT-Web `SharedArrayBuffer`, so both are kept.

### Arch linker pin
`src-tauri/.cargo/config.toml` sets `linker = "gcc"`. GCC reports `x86_64-pc-linux-gnu` while
Rust's host triple is `x86_64-unknown-linux-gnu`, so the toolchain looked for a non-existent
`x86_64-linux-gnu-gcc`. Scoped to the host target so other platforms are unaffected.

### API keys live in localStorage, not the database
The database is the thing that gets exported and synced to Google Drive / WebDAV. BYOK keys
(Groq, DeepSeek, OpenAI, HF) are therefore kept in `localStorage` under `onspot.key.*`
(`stores/secrets.ts`), and only non-secret preferences go in the DB (`stores/settings.ts`).
This is the same rule the lab already applied to the HF token: never commit it, never put it in a
`VITE_` variable.

### One OpenAI-compatible LLM client for Groq and DeepSeek
Both providers implement `POST {baseUrl}/chat/completions` with a bearer key, so a single client
(`adapters/llm/client.ts`) serves both plus any custom OpenAI-compatible endpoint. The evaluation
prompt requests `response_format: { type: 'json_object' }` but the parser also strips code fences
and scans for the outer `{...}`, because not every provider honours JSON mode.

### LLM output maps onto the prototype's four categories
The evaluation JSON has `corrections`, `vocabulary` and `connectors`, but only the four existing
correction categories (`grammar`/`register`/`filler`/`style`) are persisted, so the prototype's
insight columns and DB schema do not need to change. Vocabulary upgrades become `style`
suggestions; connector advice becomes `register`/`filler`.

### Local STT runs in a Web Worker
The lab left main-thread inference open because the tab froze hard enough that Playwright could
not click during a load. The product needs a responsive UI (live waveform, progress bar), so
`speech/stt/transformers/stt.worker.ts` now owns the pipeline and the decode loop; `WorkerWhisperAdapter` is the
main-thread proxy. PCM is moved in by transfer (the caller's array is sliced first, because a
transfer detaches the buffer). Verified: the worker imports Transformers.js and relays real
download progress with no main-thread block.

### UI: shadcn-svelte for primitives, prototype for layout
shadcn-svelte is installed (button, card, input, label, textarea, badge) and its `cn` helper plus
element-ref types live in `src/lib/utils/index.ts` (the registry imports `$lib/utils`). The
bespoke prototype look (rail, composer, serif transcript, feedback panel) is built directly with
Tailwind against the tokens in `src/app.css`, rather than forcing the prototype into stock
shadcn styling.

### No "target exam" setting
The prototype/settings originally carried a "Target exam" select (DELF B1, TCF, …). Removed at the
user's request: the LLM prompt now states only the CEFR level. The Exam/Casual *mode* is separate
and stays — it drives the register/filler advice and the exam-status badges.

### LLM model is an enum-backed dropdown, not free text
`adapters/llm/providers.ts` defines `LLM_MODELS` (the enum) and `LlmModelId`. The Settings model
field is a `<select>` per provider, plus a "Refresh model list" button that calls
`GET {baseUrl}/models` with the key and merges unknown ids in as "From your account". The custom
provider keeps free-text base URL + model inputs. Each provider carries a `note` and links
(`keyUrl`, `modelsUrl`) so a user who cannot see a model is told to enable it under Groq's Model
Permissions (or the equivalent) rather than being left stuck.

### DeepSeek model names moved on
The inception named `deepseek-chat` / `deepseek-reasoner`. DeepSeek's current API (checked
2026-09) serves `deepseek-flash` and `deepseek-v4-pro` (legacy names still accepted). The enum and
default use the current names.

### Settings has a real connection test
`testConnection()` in `adapters/llm/client.ts` sends the smallest possible chat completion
(`max_tokens: 16`, "reply OK") with a 20s timeout, rather than calling `GET /models`. That
exercises the exact path evaluation uses — auth, base URL and model availability together — and
returns the model's reply so the user can see it actually produced output. The endpoint is built
by `stores/llm.ts` `currentLlmEndpoint()`, now shared with practice evaluation instead of being
duplicated. Browser-verified: no key → "Add an API key first."; invalid key → Groq's 401
"Invalid API Key" is surfaced verbatim.

### Per-word pronunciation: synthesize on click and cache, do not slice the sentence
Clicking a word in the transcript plays it; hover only highlights. The tempting "synthesize the sentence once and split
the audio at word boundaries" needs forced alignment and fights French liaisons and the absence of
inter-word silence. Since Piper's VITS is deterministic, `stores/pronunciation.ts` synthesizes a
word once, caches the WAV object URL, and reuses it; `components/Transcript.svelte` renders each
word as a token with click and keyboard handlers. The
token approach also carries the correction colour instead of nesting correction markup around
already-hoverable words. `utils/highlight.ts` was deleted.

### A session's mode is locked once it starts
`PracticeState.mode` is the live mode. `setSessionMode()` is a no-op once `sessionId` is set, and
the header switch is disabled. `openSession()` restores the stored session mode. A draft session
can still switch, which also updates the default setting. The rail `+` button (`newSession()`)
clears the session and unlocks the mode. Evaluation now uses the session mode, not the global
setting.

### Translation display is controlled per attempt
The evaluation prompt returns translations in the normal call. Each attempt card owns its display
state and exposes a labelled Translate menu; the removed global Practice-header toggle no longer
controls every card. `translationMode` only seeds a card's initial view. DB migration v3 added the
legacy single `attempts.translation`; migration v4 added the JSON `attempts.translations` column.

### Provider model list: curated chat models + filtered live list
The old curated Groq list included Llama 3.1/3.3, which are Enterprise-only and 404 on a standard
key. The curated list is now `openai/gpt-oss-120b` (default) and `openai/gpt-oss-20b`. The
"Refresh model list" result is filtered to chat models — whisper (STT), orpheus (TTS),
prompt-guard/safeguard (classifiers) are removed. `stripThinking()` drops `<think>` blocks from
GPT-OSS replies before display and before JSON extraction.

### Provider errors are shown in full
`chatCompletion`/`listModels` kept only 300 characters of a provider error body, which cut the
actionable tail off Groq's messages. The cap is now 2000, and the UI wraps and scrolls the text
(`max-h-40 overflow-y-auto break-words whitespace-pre-wrap`) instead of clipping it.

### The LLM output cap is derived from 60s of fast speech
A learner answers for at most 60s. Conversational French is ~120-150 wpm and fast speakers reach
~200, so the liberal ceiling is **240 words** (200 wpm + 20% headroom), in `src/lib/config.ts`.
Transcripts are truncated to it (`capWords`) before evaluation, and `MAX_EVALUATION_TOKENS`
(2048) sizes the output budget: correctedText + naturalSpeech + English translation all mirror
the transcript, plus a short summary and a bounded correction list. Requesting far more than the
answer can contain is what tripped low output-tokens-per-minute provider limits (the
`Requested 1110, Limit 1000` 429).

### Phase 4 views: Insights, History polish, toasts
- `/insights/` (rail `BarChart3`) aggregates all attempts and corrections client-side
  (`src/lib/insights.ts`): 4 stat cards and recurring patterns grouped by `category|label`,
  style excluded. Clicking a pattern shows every occurrence grouped by session, with an
  "open session" jump. Data comes from a new `listAllCorrections()` on the DB adapter.
- History gained search (title + transcript), replay of the last recording, rename and delete.
  `deleteSession()` removes attempts, corrections and audio explicitly rather than trusting
  `ON DELETE CASCADE`, because the Tauri plugin may run statements on different pooled
  connections where `PRAGMA foreign_keys` was not set.
- A small toast store/component (`stores/toast.ts`, `components/Toasts.svelte`) gives feedback
  for those actions.

### Phase 4 finished: linked correction marks, regex history, header session actions
- `Transcript.svelte` now tags tokens with their correction id and takes `activeCorrectionId` /
  `onSelect`, so a mark highlights and selects its correction and the feedback row highlights the
  mark. **Trap:** the transcript sits inside the attempt's select `<button>`, so the mark click
  must `stopPropagation()` or the parent handler immediately re-selects the attempt and clears the
  correction.
- History search is a `{ sessions, error }` derived: literal substring by default, `RegExp` when
  Regex is on, case toggled; an invalid pattern returns the message instead of throwing, and
  literal matches are highlighted in the snippet.
- Practice header has rename/delete for the current session (`renameSession`/`deleteSession` +
  toasts); delete then starts a fresh session.

### Groq account model probe (2026-09-14)
One `max_tokens: 1` chat completion was sent to every model the key lists, to populate dashboard
metrics and read the `x-ratelimit-*` headers. Full results live in
[`docs/benchmarks/llm-providers.md`](../../../docs/benchmarks/llm-providers.md) — that file is
authoritative; do not copy its table here. Headlines: the gpt-oss/qwen tier is **8 000 TPM** (one
evaluation approaches it);
Llama 3.1/3.3 are Enterprise-only and absent from the account; `whisper-*` are STT, `orpheus-*`
are TTS (terms required), `prompt-guard` is a classifier. The key was read from a local file and
never printed.

### Attempt UX rollout: audio caching, translations, compact corrections
- **Superseded wheel prototype** (`components/AttemptWheel.svelte`): only the current attempt was
  interactive, neighbours are rotated/scaled/faded off-centre. Wheel/keyboard/chevrons move
  between attempts. It was replaced by `AttemptStream.svelte`; the current behavior is documented
  below.
- **TTS is cached in the database** (`speech/tts/service.ts`) keyed by
  `tts:<mode>:<voice>:<hash(text)>`. Repeats cost no model call and survive reload; changing the
  voice is a new key, which is what makes retroactive re-render work. `attempts.tts_voice`
  remembers the last voice used. Agent cards expose a "Play corrected audio" button, a
  sentence-segments toggle, and (local mode) a voice selector that re-renders.
- **Translations**: the LLM returns versioned variants stored as JSON on the attempt. Each card's
  labelled menu controls its own view; `translationMode` only supplies the initial view.
- **Corrections** now carry `replacementTranslation` so `ici → dans ce pays` also teaches what the
  replacement means. The card is compact: category + label + a speaker **icon**, old → new,
  the translation, then a short explanation.
- **Word audio no longer auto-plays on hover** — clicking a word plays it; hover only highlights.
- **Export my data**: Settings → Storage downloads a JSON of sessions, attempts, corrections,
  prompts, settings and base64 recordings (`utils/export.ts`). The TTS cache is excluded
  (regenerable).
- DB migration **v4**: `attempts.translations`, `attempts.tts_voice`,
  `corrections.replacement_translation`. The evaluation output cap rose to **3072** tokens for the
  extra translation variants.

### Superseded prototype: fanned vertical conveyor
After the centered wheel was rejected, `components/AttemptWheel.svelte` briefly used this design:
the **active attempt is flat at the top**, full width; the previous attempts sit **directly
beneath it** in the scroll flow, each rotated around its top edge (`rotateX(offset * 30deg)`,
`transform-origin: top center`) with decreasing opacity, forming a curved glance of the belt.
Scrolling/wheel/↑↓/chevrons/drag move the belt; changing attempts runs a `lay-flat` keyframe on
the newly active card. Cards use the full parent width (the earlier `max-w-2xl` centering is
gone). The wheel only rolls once the active card has hit its own scroll edge.

### Attempt list is a free-scrolling chat with a conveyor exit (superseded 2026-10-31 by the card stack)
The current design (`components/AttemptStream.svelte`,
replacing `AttemptWheel.svelte`):
- A normal `overflow-y-auto` **flat chat list**, oldest → newest, no fixed grid.
- Scroll-linked conveyor: a card gets `rotateX`/`translateY`/opacity only as its top crosses
  above the viewport top (`progress = -relativeTop / 150`), so old cards are pushed up and out
  with the curve, and scrolling back brings them down flat. Fully visible cards are flat.
- A **bottom spacer** = `viewportHeight - lastCardHeight - 24` makes the newest card settle at
  the **top of the viewport when scrolled to the end**, so only the current attempt is on screen.
- Scrolling is visual only and never changes the active attempt. Card click selects explicitly;
  adding a new attempt selects it and settles it at the top.
- New attempts measure the floor spacer, wait for layout, then animate to their final offset.

### Attempt stream: compositor animation, per-card translation, click-to-select
Fixes after the first stream attempt felt glitchy:
- **Animation moved to the compositor.** The per-frame JS transforms were replaced with CSS
  scroll-driven animation (`animation-timeline: view(); animation-range: exit 0% exit 100%`) on
  `.attempt-slot`, wrapped in `@supports`. Cards stay flat until they start exiting the top, then
  curve away; reversing is smooth. No JS writes transforms per scroll; a `ResizeObserver` only
  keeps the floor spacer correct as card content changes.
- **New-card lift uses a timed scroll, not native smooth scrolling.** Browser `behavior: smooth`
  has unspecified timing and snapped when the new card and floor spacer changed layout together.
  `AttemptStream` now eases `scrollTop` over 1050ms and adds a matching inner-card arrival; user
  wheel/touch/pointer input cancels it immediately. The scroll-linked 3D transform stays in CSS.
- **Per-card translation control is visibly labelled `Translate`**, not an icon-only action. Its
  menu offers Idiomatic / Literal / Word-for-word / Compare all three / Hide and explains the
  purpose of every variant. Every menu option remains selectable; choosing a view on an old or
  versionless set runs a focused translation request and persists a complete v2 set. The
  global header toggle was removed; the `translationMode` setting only seeds a card's initial view.
- **No horizontal scrollbar**: the stream is `overflow-x-hidden`; card wrappers, the article,
  translation and segment text use `min-w-0` / `break-words`.
- **Click a card** to select it and scroll it to the top, pushing the rest up; the handler ignores
  clicks that land on buttons/inputs/selects.
- **Scrolling never selects an attempt.** It only moves the conveyor. The feedback panel changes
  through an explicit card click or a newly-created attempt. The previous/next chevrons and count
  overlay were removed; they cluttered the stream and duplicated scrolling plus card clicks.

### Translation semantics are shared, versioned, and progressively disclosed
`adapters/llm/translationPrompt.ts` is the single source of truth for both the initial evaluation
and focused regeneration prompts. It defines idiomatic as native phrasing, literal as grammatical
English that preserves French lexical/structural choices, and word-for-word as exact token or
morpheme order even when the result is broken English. A contrastive `je m'appelle` example
requires `my name is` / `I call myself` / `I me call`, preventing providers from collapsing the
last two variants into the same polished sentence.

`TranslationSet.version = 2` marks output produced with these rules. Old/versionless sets are
regenerated when a translation view is chosen, even if their three legacy strings are non-empty;
incomplete initial-evaluation output remains versionless so a copied idiomatic fallback cannot be
mistaken for a valid literal or word-for-word result. The JSON DB column absorbs the extra fields,
so no SQL migration is needed. V2 also stores up to two meaningfully different idiomatic variants
and an ordered word/morpheme breakdown. The attempt card hides both by default and exposes them
with small disclosure controls; explicit regeneration stays inside the Translate menu.

### UI capture sandbox: clone-and-clean, preserve real interactivity
`docs/prompts/ui-capture.md` asked for a standalone capture of the chat-history UI for an external
AI. Two wrong turns were rejected and reverted:
1. Adding `expanded` / override props to `AttemptStream` and `AttemptCard` — instruments
   production code.
2. Stripping every `{#if}` and freezing the UI into a static "peak clutter" collage — destroys the
   interaction the reviewer needs to judge.
The standing rule is **clone and clean, keep it live**: copies live under
`src/routes/ui-sandbox/components/` as `Mock*` components that share nothing with production
(no stores, no adapters, no DB/LLM/TTS calls) but **keep** their Svelte state, `{#if}` blocks,
click handlers, hover tooltips and tab/toggle behavior. External calls are replaced with local
component state (simulated playback, simulated generation/spinners). `bun run bundle:ui` packs
only `src/routes/ui-sandbox/**/*.svelte`, so the bundle can never leak product code or become a
refactor target for files the product depends on. The sandbox is self-contained and can stay in
the repo indefinitely.

### External UI critique applied to the real components (2026-09-14)
The `ui-sandbox/` mock is only a repomix bundle for external UX review; the fixes were applied to
the live components, not the mock.
- **Active card state**: `AttemptCard` gets `border-[var(--brand)] ring-2 ring-[var(--brand-soft)]`
  when active; inactive gets a hover border.
- **Severity vs category colour**: `Transcript` colours marks by `severity`
  (error/warning/suggestion), not category; the feedback panel shows category as a neutral badge
  and severity as a coloured dot.
- **Offset-based corrections**: `Correction` gained `start`/`end` (migration **v5**), computed in
  `buildCorrections` when claiming distinct occurrences (no double-marking, no overlap); the
  transcript tags tokens by offset and falls back to claiming occurrences for legacy rows.
- **Real audio player**: new `stores/audio.ts` + `components/AudioBar.svelte` (play/pause, seek,
  speed 0.75/1/1.25×, loop, active segment). All practice playback routes through it; the old
  fire-and-forget `new Audio()` calls are gone. Segment rows show a pause icon while playing.
- **Responsive split**: page grid is `grid-cols-1 lg:grid-cols-[minmax(0,1fr)_clamp(320px,30vw,420px)]`;
  the feedback panel is below on small screens with a max-height.
- **Feedback panel**: severity summary, category/severity filters, an accordion per correction
  (explanation, `formalAlternatives` chips, exam badge, Hear it), sorted by `sortOrder`. The
  duplicate "Session stats" heading is gone; a single compact one-line summary remains.
- **Card header**: only Play + Translate stay visible; replay recording, sentence mode and voice
  moved into an overflow `…` menu. Nested rounded panels replaced with `border-t` separators.
- **#11 motion**: the conveyor was kept per the user's explicit request but softened
  (`rotateX 34deg`, opacity 0.2) and disabled under `prefers-reduced-motion`.
- **A11y**: card slots are focusable (`role=button`, Enter/Space), transcript corrections are real
  buttons (only those are tab stops), icon buttons have `aria-label`s, translation/audio async
  states are `aria-live`, menus close on Escape.

Still open from the critique: design-token sweep (#6), replacing the JS spacer/ResizeObserver
with CSS (#12), arrow-key menu navigation + 44px touch targets + contrast pass (#13), removing
the redundant `attempt.translation` field (#21), list virtualization (#23), container queries
(#25), and automated a11y/visual tests (#26).

### Apple-inspired interaction and responsiveness pass (2026-09-15)
- Added shadcn-svelte Tabs, Dropdown Menu, Collapsible, Progress, Separator, Tooltip, Select and
  Alert Dialog primitives. Production Practice/Attempt/Feedback interactions and all seven
  Settings choices use these instead of custom menus, native selects, prompt/confirm dialogs, and
  ad-hoc disclosure controls.
- The visual language is restrained glass, layered neutral surfaces and a teal→violet gradient;
  phase changes, disclosures, filtering, translation detail, theme changes and route changes now
  animate. `prefers-reduced-motion` remains authoritative.
- Feedback summary is severity-only and count-over-label; category is secondary and lives in the
  hamburger. Empty replacements are semantic deletions and render as strike-through + Remove.
- The conveyor remains compositor-driven but now exits decisively at 58deg/0.06 opacity. A
  requestAnimationFrame fallback is used only where view timelines are unsupported.
- Mobile navigation moves from the side rail to a 60px bottom bar at <=640px. This prevents the
  requested feedback labels from truncating at a 390px viewport.

### Local-model resource policy (2026-09-15)
- Piper moved completely into a lazy module worker; French G2P and ONNX inference no longer block
  the main thread. Requests serialize, PCM is transferred, only one voice remains loaded, and all
  voice sessions release after 90 seconds idle.
- Whisper remains worker-hosted but now caps ORT WASM at two threads only on >=6-core, >=6GB,
  cross-origin-isolated devices; all other devices use one. Its pipeline also releases after 90
  seconds idle.
- Piper downloads use `ReadableStream.tee()`: Cache Storage consumes one branch while inference
  consumes one growable `Uint8Array`. This removes the former multi-copy 64–77MB memory spike.
- Audio time updates no longer invalidate every AttemptCard; the cards subscribe to a separate
  low-frequency playback-identity store. Replaced blob URLs are revoked, pronunciation URLs are
  bounded to 48, the mic meter is capped at 25Hz, and the visible timer at 4Hz.
- `openSession()` loads correction lists in parallel; offscreen cards use `content-visibility`,
  and the stream observes only its viewport plus newest card. Font imports are Latin-only.
- Browser evidence on a cold fresh origin: Piper Tom downloaded 64MB and generated 2.94 seconds
  of speech in 44.9 seconds while requestAnimationFrame continued at ~60fps (2,688 frames), with
  an 87ms maximum sampled timer gap. No page or console errors.

### Coach notes responsive disclosure (2026-09-15)
- Coach notes is one shadcn Collapsible, not a second custom toggle system. The state is owned by
  Practice and bound into FeedbackPanel so the parent grid and panel content animate together.
- Desktop defaults open and collapses the feedback column from up to 440px to a 64px icon/count
  rail. Below 1024px it defaults closed as a 58px horizontal bar and opens to 42% of app height.
- Selecting a marked transcript word always reopens Coach notes so linked feedback is never hidden.
  Motion follows `prefers-reduced-motion` and the 390px view has no horizontal overflow.

### Language registry is the single source of truth (2026-09-15)
- `src/lib/languages/index.ts` holds every `LanguageDefinition` (STT, voices, prompts, approval).
  Adding a language is one entry after a human quality pass; nothing else in the app names a
  language directly. `docs/architecture/languages.md` is the human-facing tracker.
- A language is offered only when it and each of its STT/voice entries are `approved`; the
  approval record names the test, the date and the evidence file. This preserves the lab rule
  that no download is exposed before a human has judged its output.
- Downloads are manual, per language, and cancellable — never automatic on selection. The
  product requirement is that a mis-click costs nothing, so the user can switch languages and
  download later. The gate tells the user to open Settings → Language data rather than downloading
  silently from the Practice screen.
- The combined progress bar is global (layout-level) so navigation does not hide or cancel it.
- Cancel terminates the model workers; the next use lazily recreates them, so a partial cache
  never blocks a retry.

### TTS correction profiles are declarative and per voice (2026-09-15)
- `LanguageVoice.processing` carries the listening-test correction (high-shelf EQ, compressor /
  limiter, makeup gain, peak normalization target); `utils/audioEffects.ts` renders it in an
  `OfflineAudioContext`. No voice-specific branches live in the DSP code.
- STT input conditioning is deliberately untouched: the approved WER was measured on raw decoded
  PCM, so any filtering would require a fresh measurement before it can be approved.

### Tabs selected state: `data-state`, not `data-active` (2026-09-15)
- bits-ui's Tabs trigger exposes `data-state="active"`; the shadcn base classes that use
  `data-active:` therefore never apply. Custom selected styling must target
  `[data-state=active]` (or `data-[state=active]:`). This was the real reason the feedback
  severity tabs looked identical selected and unselected.

### AlertDialog.Action does not close the dialog (2026-09-24, bits-ui 2.19)
- Unlike Radix, bits-ui's `AlertDialog.Action` is only "the button responsible for taking an
  action" and **does not close** the dialog out of the box (documented behaviour; `Action` uses
  `DialogActionState`, which has no click handler, while `Cancel` uses one that closes). Every
  Action handler must close its bound `open` state itself. This bit Restore database (dialog
  trapped the learner with no result when the import failed) and the Voice preview regenerate
  dialog; the Practice delete dialog already closed explicitly in `deleteCurrent()`.

### Long cards are flat; the conveyor is for short cards only (2026-09-15; superseded 2026-10-31: tall cards scroll inside the stack)
- onspot takes run 60s–5min, so an attempt card can be several viewport-heights once translations
  and a word breakdown are open. The scroll-driven exit animation is meaningless for those cards
  and actively hostile to reading, so cards over `max(480px, 75% viewport)` get a JS `tall` class
  that disables the animation. Short cards keep the conveyor.
- The detection is per-card via `ResizeObserver` (only the resized card is re-measured), so
  expanding/collapsing anything fixes the card's own behaviour immediately.
- Compare-all translations stack vertically at full card width. Vertical space is the axis the
  product has; the old three-column layout squeezed 5-minute content into narrow columns.

### Advanced voice tuning: layered per voice, part of the cache key (2026-09-15)
- The approved `LanguageVoice.processing` profile stays the baseline. Learner adjustments live in
  `settings.voiceTunings[voiceId]` as ±12 dB offsets (`VoiceTuning`) and are merged by
  `resolveProfile`; Reset deletes the entry, restoring the approved sound exactly.
- `processPcm` runs a fixed chain: 3-band EQ → approved compressor (if any) → makeup →
  input-peak normalization → learner volume → final limiter. The limiter is what makes a positive
  volume/EQ boost safe; normalization is computed from the input peak because the final gain
  cannot be known before rendering.
- The cache key includes `tuningSignature`, so each tuning is its own cached WAV and a slider
  change can never replay stale audio. The preview store's selection key includes the same
  signature (caught by the browser test: without it, the in-memory preview replayed stale audio).
- Advanced is the same Settings page, not a second tab: General/Advanced is a segmented toggle
  and the advanced section is a `Collapsible` in the normal flow. Hiding it changes nothing about
  what is applied; values stay in the store.
- Advanced is the default selection on load (user request, 2026-09-18). It is page-local state,
  not a persisted setting.

### Voice preview: reuse the synthesis cache, guard regeneration (2026-09-15)
- Settings previews the selected local/cloud voice with `LanguageDefinition.preview` through the
  same `synthesizeSpeech` path as practice, so the WAV lands in the normal DB audio cache and the
  voice processing profile is heard. No separate cache format or model call path.
- Play never regenerates: it reuses the in-memory blob URL while that URL is the active track,
  otherwise it re-reads the cached WAV. Only the confirm dialog calls `force: true`, because a
  regeneration costs model time (and a cloud request) for no benefit unless the cached audio is
  actually wrong.
- Generation is deduplicated per `mode:language:voice`; if the selection changes mid-generation
  the result is discarded rather than played.

### Card depth beats flat minimalism (2026-09-15)
- Page background and card surfaces are deliberately separated (`#f1efe9` vs white in light,
  `#0b0b0d` vs `#19191d` in dark) with explicit card borders and stronger shadows. Attempt cards
  and feedback correction cards both carry this, because a 5-minute card needs a clear boundary
  while scrolling.

### Settings preview applies processing live (2026-09-18)
The preview is synthesized once raw and played through `createProcessingChain` — the same Web
Audio graph `processPcm` renders offline — so tuning is audible instantly and matches read-backs.
Re-rendering the whole chain (not EQ-after-compressor) matters: Tom's compressor (ratio 8) would
otherwise make the live sound differ from the rendered one.

### Export is the SQLite database itself (2026-09-18)
User request: one `.sqlite` with everything, including cached audio. Web uses sqlite-wasm's
serializer; desktop uses `VACUUM INTO` + Tauri dialog/fs plugins. Keys and models stay out.

### SQLite import replaces the database file (2026-09-24, revised same day)
The `.sqlite` export is a whole-database image, so its restore is a whole-database replace, not a
merge. **Web:** the worker calls `sqlite3_deserialize()` on the open connection (main becomes the
backup in wasm memory), `pool.unlink('/onspot.db')`, writes the backup back with
`VACUUM INTO '/onspot.db'` through the normal VFS write path, and reopens. The first version used
`SAH.pool.importDb('/onspot.db', bytes)`, which writes the raw image with one large
`FileSystemSyncAccessHandle.write()` and never truncates; a Zen/Firefox user hit
`Unknown write() failure.` from that path (sqlite-wasm's SAH xWrite short-write guard), so it was
removed. `VACUUM INTO` also preserves `schema_migrations`, so `init()` still migrates older
backups (verified v5 → v6 backfill). **Desktop:** closes the sqlx pool, overwrites the plugin's
`onspot.db` (app config dir) and removes stale `-journal`/`-wal`/`-shm` sidecars. A table-by-table
copy was rejected: it would leave main's schema current and skip migration backfills, and on
desktop a connection-scoped `ATTACH` can silently run on another pooled connection.
`importSqliteBackup()` reloads settings and Practice after the replace. Because the import is
destructive, it sits behind a shadcn AlertDialog that names the chosen file; the legacy JSON
restore remains the non-destructive merge path. Web browser-verified (Chromium 19/19 + 8/8,
Firefox 7/7 + 7/7 parity); Tauri awaits runtime verification.

### Paper texture is rendered once and cached as an image (2026-09-18)
A live full-screen WebGL canvas slowed first content 2–4× under software GL (History: 0.9–2.4s →
4–6.5s). Snapshotting to WebP (Cache API) makes later loads faster than before (≈0.4–1s) with no
live GL context; the first render is deferred and done at the screen's real pixel ratio.

### UI library: @dvcol/neo-svelte replaces shadcn-svelte (2026-09-24)
User direction: remove shadcn-svelte and use neo-svelte's components throughout. Pinned to the
npm release 1.2.0 (master 2.0 is unreleased). Constraints learnt while migrating:
- `NeoThemeProvider` is mandatory and renders children only after its stylesheet loads; it needs
  `sass-embedded` in devDeps. We pass `reset={false}` (Tailwind preflight) and `remember={false}`
  (the app owns `onspot.theme`).
- 1.2.0 has **no cascade layers**: neo's scoped CSS usually beats a plain `:global(.cls)`.
  Override with `.scope :global(.neo-button.cls)` (or a prop). neo's theme sheet is unlayered, so
  it beats every Tailwind utility — hence the `revert-layer` heading fix in `app.css`.
- Neo buttons wrap children in `.neo-content`; NeoCard without header/footer renders children
  directly (`contentProps` inert).
- `NeoDialogConfirm`/`NeoConfirm` are not exported in 1.2.0 and deep imports are blocked: confirm
  dialogs are `NeoDialog` + two NeoButtons, with `portal` (a glass/backdrop-filter ancestor
  otherwise traps the fixed dialog). Handlers still close the bound `open` explicitly.
- `NeoRange` has no vertical orientation → EQ faders are horizontal.
- `NeoDivider`'s `margin` prop is folded into its height `calc()`; multi-value margins make the
  height invalid (a 21px grey bar). Use `style="margin: …"`.
- NeoTabs can report `undefined` through `onchange` when `active` is cleared; handlers ignore it.
  Neo's deferred empty transition can crash Svelte if a block is removed and restored within a
  microtask.
- NeoPill's type only allows a `div` tag; clickable chips are small NeoButtons.
- Never pass reactive props to NeoThemeProvider: a prop change destroys and remounts the whole
  app (1.2.0). Theme switches go through `NeoThemeSync` → `context.update({ theme })`.
- NeoTooltip 1.2.0 ignores the "click" open reason, so NeoMenu only opens by hover (500ms). Always
  use `$lib/components/PopMenu.svelte`, never NeoMenu directly. Tooltips/collapses take the
  `$lib/neo` timing presets.
- Relief and surfaces are app-owned: `src/neo-depth.css` (generated, × `--neo-depth`) and the
  key/well/sheet rules in `app.css`. Keys lighter card stock + `--paper-key`, wells darker and
  recessed, active tab = raised key in an inset track (2026-09-24, user asked for stronger
  concave/convex and distinct component paper).

### Prefer libraries and existing components (2026-09-18; component library now neo-svelte)
User direction: use web APIs, existing deps and shadcn-svelte components rather than hand-rolled
equivalents (e.g. Web Audio `getFrequencyResponse` instead of hand-written biquad maths).

### `.sqlite` restore never destroys the current database (2026-09-25)
The worker exports the current DB to memory before replacing it and writes it back if the backup
write fails (Firefox quota). `navigator.storage.persist()` is requested from the restore click —
Firefox ignores it without user activation — and never awaited unless room is short (it resolves
only when the user answers the prompt).

- **2026-10-31: no platform text selection on touch screens.** The learner long-presses words to
  translate them; Android's selection handles and Cut/Copy menu got in the way. Transcripts select
  whole words with their own long-press-and-drag (`TouchWordSelection`), kept as app state so the
  platform never sees a selection. Trade-off: text cannot be copied on phones (text fields excepted).

- **2026-10-31: Opus for all stored and uploaded speech.** Smallest codec the platform records and
  plays; Whisper hears 16 kHz, which 24 kbps Opus keeps. Read-back at 32 kbps (listened to closely).
- **2026-10-31: translations are not part of the evaluation unless shown after every take.** With the
  default (off) they were 4–5 renderings per take nobody read; fetched on demand instead.
- **2026-10-31: evaluation prompt order = fixed rules first, take details last**, for provider
  prefix caching.

- **2026-10-31: stream read-back through MSE, not WebCodecs/Web Audio.** Keeps the one `<audio>`
  player (speed, loop, seek, pause) and needs no decoder; Ogg is repackaged to WebM because MSE has
  no Ogg. A stopped stream is still downloaded and stored (cancelling refunds nothing).
- **2026-10-31: hover meanings per text, after a 300 ms rest.** Both texts at once nearly doubled the
  output; an accidental mouse pass used to trigger the paid request.

- **2026-11-01: on-device explanations use two voices.** The English with an English Piper voice the
  learner picks by listening (four candidates, hosted samples), the target-language spans and the
  follow-up question with their selected target voice. Supersedes "explanation audio is
  cloud-only" (2026-10-30).
- **2026-11-01: on-device clips are made ahead of time.** No credits to save, so every clip of a take
  is prepared in priority order (explanation, follow-up, correct version, what was said,
  corrections), one at a time; cloud clips are never prepared.

- **2026-11-01: the language of instruction is the learner's setting, not the target language's.**
  Default English; any of `INSTRUCTION_LANGUAGES` except the studied language. On-device explanation
  voices exist per instruction language (English only so far; others use cloud speech until the user
  picks voices by listening).
- **2026-11-01: nothing hidden is built with a page, and nothing big animates layout.** Closed menus,
  closed Settings rows and stack cards out of reach are built when needed (or when idle), and the
  Feedback panel slides by transform with its column changing in one step, instead of animating the
  column width (which re-laid out every word of every card each frame). Prefer transforms/opacity for
  motion; never read layout while a page is mounting.


## P2 typed settings (2026-11-12)

`AppSettings` defaults/merge and normalisation stay in
`src/lib/stores/settings.ts` until P7, because they depend on the language,
provider and voice catalogs that move then. P2 owns the persisted rows and the
`settings.*` commands. This reconciles the phase prompt with the earlier
deferral; see `docs/architecture/adr/008-p2-typed-settings-deferred.md`.


## P7 closeout: core owns the settings document and provider catalog (2026-11-14)

`AppSettings` defaults/merge/normalisation and the provider/model catalog moved to the core during
the P7 closeout, closing both P8 cutover blockers. The TypeScript registries stay the human-edited
source for catalogs: `scripts/export-provider-catalog.mjs` writes `assets/providers.json`, and
`bun run providers:check` (with `catalog:check`) fails CI when they drift. Settings writes use a
JSON-field patch: `settings.patch` applies changes to the normalised document, writes only rows that
differ, returns the normalised document, and the driver adopts that document as its `written` map
so defaults and stale values are never written back. The Svelte store remains the optimistic view;
it no longer owns the rules.


## P8: archive legacy TypeScript, never delete it (2026-11-14)

When the cutover removes a legacy module, move it with `git mv` to the mirrored path under
top-level `deprecated/` and keep its SPDX header. Live code must not import `deprecated/`; the
boundary check enforces that. This preserves the reference implementation the Rust ports were
verified against instead of losing it in the cutover.

## P8 follow-up: endpoint resolution has two drivers, one rule (2026-11-15)

- **Rust owns the rule.** `providers::resolve_endpoint` / `models_for` / `is_configured` /
  `provider_id_for` compute base URL, catalog provider id, Automatic-model choice, fallback models
  and the cloud-key gate. `drivers/cli/tests/cross_driver_endpoint.rs` feeds the GUI and CLI paths
  the same settings and fails if the endpoints differ.
- **The TypeScript copy stays only because of `SecretStore`.** `stores/llm.ts` must read the
  BYOK key synchronously from browser storage (a permanent host adapter, §6 of the master
  prompt) before a request can be built. Converting it to an async core command would ripple
  through derived stores and the layout, which I9 forbids for no behavioural gain. Its model
  policy still calls the same generated provider catalog, and the cross-driver test pins the
  two against drift.
