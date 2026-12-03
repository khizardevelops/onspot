# Bugs

Active defects that can be fixed within the current foundational technology.

## Active

### `/rune/` in Zen: "Unknown failure" with the Svelte tab open (2026-12-03)
- **Seen**: "The Rune shell could not start … Unknown failure" in Zen 1.25b every time, while plain
  Firefox worked. Zen's session had `localhost:5173/rune/` and the Svelte app `localhost:5173/`
  open in the same workspace. Gecko rejects an OPFS request it has no named error for with
  `UnknownError: Unknown failure`; headless Zen always named the clash
  (`NoModificationAllowedError`), so the live browser could not be reproduced exactly.
- **Ruled out** (headless Zen over WebDriver BiDi, copies of the real profile minus personal
  data, with and without its extensions): the data, prefs, permissions, extensions, quota (the
  localhost allowance is 10 GiB; about 1.45 GB is used), races and fast reloads.
- **Fixed**: a page takes the Web Lock `onspot-database` before opening the database and keeps it
  until it unloads (`browserDatabase.ts`), so a second tab says "already open in another tab"
  without touching OPFS, whatever the browser's wording. The worker keeps error names,
  `UnknownError` is retried, and `/rune/` names the failing step.
- **Open**: confirm in the maintainer's Zen with the Svelte tab closed. If `/rune/` still fails
  alone, the page's step and error name say where to look next.

### Rune driver (R3): follow-ups (2026-12-01)
- **Support-group logic lives in two drivers**: `drivers/rune/driver/src/languages.rs` mirrors the
  Svelte `languageSupportTier`. Move it into `onspot-language` and have both drivers read it.
- **Snapshots are not checked in CI** (SPIKE D4): `bash drivers/rune/snapshots.sh --check` runs
  only locally; the nested toolchain (1.99.1) needs its own CI job.
- **Pixels depend on the host's fonts**: committed PNGs use system fallbacks for Arabic, Bengali
  and CJK labels in the open language picker; trees are the stable artifact.

### Unslop pass: core follow-ups (2026-11-22)
- **Meters are looked up by label** (`find_meter(meters, "Tokens today")`, `usage_monitor.rs`):
  give each a stable id, then relabel to match the window ("Tokens · last 24 hours").
- **Sync errors end in ".."**: `sync-webdav/src/lib.rs:349`, `sync-drive/src/lib.rs:286` add a period
  after a server message that has one.
- **`sync.unauthorized` is lost on the web build**: `core-client/transport.ts` keeps only
  `error.message`, so `needsReconnect` is never true there.
- **Counts typed `bigint` arrive as numbers** (`Pattern.count`, Insights totals in `types.gen.ts`):
  mark them `#[ts(type = "number")]`.
- **A failed key test shows "evaluation.test_connection failed: …"** in Welcome: needs a sentence a
  learner can act on.
- **Provider copy lives in `providers.ts` + `providers.json`**: "8x rate limit (70k TPM)" → "Higher
  rate limit"; the Groq model note → "Missing a model? Enable it under Model Permissions in the Groq
  Console, then refresh" (both files, then `providers:check`).
- **"ResizeObserver loop completed with undelivered notifications"** appeared in the dev log a few
  times after `/settings/text-size/` loaded during the pass; not reproduced on load, clicks, size
  steps or a window resize. Benign in browsers; watch for it.

### Android: what the 2026-11-22 fixes still need
- **Re-check on the phone**: the fixes were checked in an emulated phone (Chrome, 390x844 touch,
  4x CPU) and a production build; the debug APK with them still has to run on the Galaxy (system
  bars, rotation, memory, Back, discard, landscape sidebar). Fixed list: Fixed → Android audit.
- **Kept**: the Regex search option and "Open UI sandbox" (your own features); levels stay A2–C1
  until the prompt-sharing Worker accepts others (needs a redeploy).

### Linux desktop: what the 2026-11-21 fixes leave open
- **Power-saver halves WebKitGTK to 30 fps** (OS profile, no engine opt-out). Honoured by design
  (decisions.md); the maintainer's laptop was on power-saver while charging.
- **Out-of-memory crashes of the web process** under memory pressure (JavaScriptCore
  `pas_panic_on_out_of_memory_error`), seen three times, each while the on-device voice worker
  compiled and ran its WebAssembly (the machine had ~130 MB free, 20 GB swap used). The page now
  reloads itself (`page_recovery.rs`); the ~0.6–1 GB web process is not yet slimmer.
- **Voice clips for very long takes never finish.** Clips are stored only when a whole clip is
  made; a 5-minute take's read-back takes minutes of single-threaded WebAssembly (`tauri://` is
  not cross-origin isolated), so an app closed earlier starts over next launch. Real takes are
  capped at 60 s and do finish; only the simulated long takes (a dev tool) do not, so this is
  left as is (2026-11-22).
- **Helped on Linux too by the 2026-11-22 phone fixes, not re-measured in WebKitGTK yet**: one
  restyle per theme switch instead of three, unchanged takes keep their view object (no card
  re-render per core snapshot), Settings builds 729 elements instead of 1,791, Feedback filters
  swap the list in one fade, `slowDrift` no longer forces a restyle twice a second.
- **The stack still stalls briefly where it settles on another take** in WebKitGTK 2.50 (the
  Feedback list now swaps in one fade; re-measure on a machine that is not swapping).
- **Kept by design:** modal dialogs leave the window bar inert (`showModal()`); toasts float over
  content for a few seconds; `derived_inert` comes from neo-svelte 1.2.0's notification exit.

## Fixed

### BUG-003: approved voices were labelled "Listening-tested" (found 2026-12-01, fixed 2026-12-01)
- **Symptom**: the Settings voice library called every voice with `approval.status === 'approved'`
  "Listening-tested", even when the language's approval prose says its voices were not reviewed.
- **Cause**: `VoiceLibraryPanel.svelte` equated the approval status with a listening test. The
  status says whether the decision is final; it does not name the evidence that decided it.
- **Fix**: the row now says "Approved" for an approved decision and "Not reviewed yet" for a
  candidate. No approval status, voice, language or offering data changed (the L1 no-demotion
  decision), and `catalog:verify` now gates the catalog's evidence instead.

### Word indices for unspaced scripts did not match the transcript UI (found 2026-11-20, fixed 2026-11-22)
- **Symptom**: in Japanese/Chinese a word gloss could attach to the wrong token, and a hovered
  index could fall outside the core's word list (whole-text fallback).
- **Cause**: the page cuts these scripts with `Intl.Segmenter` (`utils/words.ts`, plus its
  inflection joining), the core's `word_spans` keeps a whole run as one word.
- **Fix**: for text `isJapaneseText` matches, `ensureWordGlosses` sends the page's word spans
  (`wordSpans`, UTF-16 offsets); `EnrichTake::glosses` converts them (`spans_from_utf16`, refused
  when they do not fit the text) and cuts sections (`sections_of`/`section_at_of`) and numbers the
  model's words (`LlmProvider::gloss` now takes a `GlossSection { text, words }`) from them. Spaced scripts
  send nothing and keep the core's breaks, so their prompts are unchanged (goldens pass).
  ICU4X segmentation was the alternative; its CJ dictionary would add megabytes to the wasm core.

### Android phone audit (found 2026-11-21/22, fixed 2026-11-22)
Found on a Galaxy S24 FE (Android 17, WebView 158); fixed and checked in a phone-sized, touch,
4x-throttled Chrome against the dev server and a production build (`sc/` scenarios in the session
scratchpad). Not yet re-checked on the phone itself (it was disconnected): see Active.
- **Model text.** U+2011/U+2010 hyphens ("Qu'est_ce") folded to `-` at the reply boundary
  (`llm-openai/src/typography.rs`, both return paths of `chat_completion`); migration 13 folds
  saved replies (lengths kept, so correction indices stay valid; test in `repo-sql/tests`).
- **Deleted session stayed on Practice.** `history.delete`/`history.rename` go through the
  practice controller when one is installed (`bridge/storage.rs`), which closes or renames the
  open session; `abandon_take` only asks the driver to release the mic when a take holds it (it
  awaited a host round trip for nothing, and hung the new bridge tests).
- **Feedback titles** ("before the first point") are core work now: `CorrectionView { title }`
  (`practice/correction_title.rs`) strips a category word only as a tag (`Grammar: …`); the TS
  `correctionTitle` is gone.
- **Back with a dropdown open** closes it (`SettingSelect` registers `closeOnBack`).
- **Dropdowns wider than the screen**: `nearTrigger` caps width with floating-ui `size()` (on the
  floating element and its first child, since neo rewrites the style attribute); lists exist only
  while open (`unmountOnClose`), which took Settings from 1,791 to 729 elements and its open from
  4.9 s to 1.5 s (dev, 4x).
- **RTL explanations**: a highlight whose direction differs from its paragraph is `inline-block`,
  so a French phrase moves to the next line whole.
- **Theme switch**: no view transition on touch screens; the transition-suspending class is gone
  (a bare switch starts 0 transitions now; the class cost a second full restyle); the menu's
  switch waits one frame so its closing fade does not force the restyle; `slowDrift` asks for its
  animations once (it forced a restyle twice a second). Style work per switch 2,750 → 863 ms
  (dev, 4x, long takes).
- **Smoothness**: Feedback swaps a filtered list with one fade (no per-card fly/flip), and only
  the desktop sidebar watches its width; unchanged takes keep their view object across snapshots
  (recording re-rendered every card 4x a second); idle stack shadows hold no layer, the closed
  sheet is hidden (59 → 42 drawing layers, 7.1 → 4.1 MP); the paper texture covers both
  orientations on touch screens (rotation rendered a new one); "Hear it" clips are prepared before
  word clips.
- **Android shell**: `MainActivity` paints the WebView in paper colour from the first frame and
  exposes `onspotSystemBars.follow(dark, paper)`; `platform/systemBars.ts` calls it on every theme
  change, so the bars follow the app's theme instead of Android's night mode.
- **Layout**: Feedback is a sidebar on a phone on its side (`practice/layout.ts`, mirrored in
  the media queries marked `SIDEBAR_LAYOUT`); History cards keep Play and put Export/Rename/
  Delete in a More menu below 520 px; track headings stay on one line; the text-size toolbar no
  longer covers the card header and its ring is drawn inside the part; the first take drops in.
- **Controls**: one `SettingToggle` for every on/off row; slider handles and a field's clear
  button get a 36 px touch ring; Google Drive is disabled in the phone app; "How often" is
  disabled while reminders are off; language lists can be filtered; the scale slider applies on
  release (and `aria-valuenow` updates); menu choices carry `menuitemradio`/`aria-checked`
  (`checkedMenuRow` in `neo.ts`); History's sort menu uses the check mark.
- **Behaviour**: Discard asks first after 3 s (and closes if the take hits its limit); History's
  replay shows Stop and stops when the page goes; a tapped word keeps its meaning until the next
  tap (was 2.5 s); a translation chosen from the menu scrolls into view; a take answering an
  earlier prompt says which; "Replay your recording" only with a recording; durations share one
  formatter (`utils/clock.ts`); the explanation-voice install is named and marked optional.
- **Copy and look**: Settings intro moved into Processing, "hover"/"browser" copy fixed, mode
  descriptions, LLM model note, readable names for unknown models and no guard/safety models in
  Usage (one `is_chat_model`), model list cached 10 min, info panels on `--surface-2`, dark-tape
  colour, follow-up translation smaller, equalizer marks on the curve, no "Download the app" inside
  the app, the SQLite line is text.
- **Not bugs after all** (audit corrections): restoring a session's languages is the 2026-11-08
  decision; translations are of the corrected text by design; Usage's refill time is live and
  "In use" marks Automatic's rotation; voice Sample/Try already show Speaking…/Stop (my probe
  missed Web Audio); the 0:29/0:24 gap was the test's fake microphone; the 31 px bar keys are the
  36 px floor at 90 % scale (decision); levels A2–C1 match the prompt Worker.

### Linux desktop: stutters, freezes and visual glitches (audit 2026-11-21, fixed the same day)
Downloaded AppImage (bundles Ubuntu 22.04's WebKitGTK **2.50.4**, forced onto X11) and the
installed Flatpak (same `fb86339` build, GNOME 51 runtime, native Wayland), driven with real
input on a headless GPU compositor (Intel Iris Xe, 60 Hz), throwaway profile seeded with the two
`longTakes.json` takes. Recipe: `references/commands.md` → "Testing the built apps". Times are
the longest frame (main-thread stall) unless stated. Ordered by how much they hurt smoothness.

**Smoothness (root causes)**
1. **30 fps cap under power-saver** (not app code). WebKitGTK reads the OS power profile through
   GLib (`GPowerProfileMonitor`, the portal inside Flatpak) and halves its frame rate. The
   maintainer's laptop is on `power-saver` (charging, 98%): AppImage, Flatpak and the system's
   own WebKitGTK 2.54 MiniBrowser all measured 30–31 fps, and 60–62 fps with the profile hidden.
   WebKitGTK has no opt-out (only debug variables such as `WEBKIT_SHOW_FPS`). Open decision.
2. **Theme switch freezes 3.6–4 s (AppImage), ~0.5 s (Flatpak)**; the menu stays open, frozen,
   and the view transition never shows. One `data-theme` flip starts **7,316 CSS transitions**:
   1,653 elements transition colours, mostly Tailwind `transition-colors` on the ~1,450
   transcript word buttons. With `transition: none` the same flip paints in 0.3–0.7 s. Suspend
   transitions for the switch frame (`src/lib/stores/theme.svelte.ts`).
3. **Scrolling the take stack janks** (AppImage: 9 frames over 100 ms in 6 s, worst 266 ms;
   Flatpak p95 66 ms). `cardStack.ts` sets each card's `blur()` radius, `brightness()` and
   `box-shadow` every frame: the shadow repaints the whole card and the blur re-filters a page of
   text. Animate only `transform`/`opacity` (fixed pre-blurred layer, opacity crossfade).
4. **Every Practice click stalls 100–530 ms**, about 80–120 ms of it script (Svelte updates)
   before the render: filter pill ≈150 ms, close panel ≈200 ms, open panel 250–530 ms (Flatpak
   ≈370 ms), expand a feedback card ≈130 ms. Visible as: the errors filter blanks the **whole
   feedback panel, header included, for a frame**, then shows holes before the flip closes them;
   closing the panel has no slide (it vanishes, the card widens, the header switches layout
   ~150 ms later, the transcript reflows again); expanding a card snaps open in one frame.
   `text-wrap: pretty` (inherited by 3,201 elements) triples relayout (29 vs 10 ms) but is not
   the main cost.
5. **Page changes stall**: Practice→Settings 0.6–1.07 s, Settings→Practice 0.77–1.76 s, About
   474 ms, Insights 220 ms, History 121 ms.
6. **Paper textures are re-rendered on every launch and window size** in the desktop apps:
   `PaperTexture.svelte` caches through the Cache API, which rejects `tauri://` ("Request url is
   not HTTP/HTTPS"); `void cache?.put(...)` (line 199) is an unhandled rejection per render. Each
   render is a WebGL pass plus a WebP encode at window size, and logs "Uniform location for
   u_worldWidth/u_worldHeight not found". Maximise 947 ms / restore 543 ms (AppImage); Flatpak
   maximise ≈2 s of choppy frames (8 frames, worst 637 ms), restore 298 ms.
7. **Recording janks in the AppImage** (p95 104–181 ms, web process 231% CPU): WebKitGTK 2.50's
   MediaRecorder supports no Opus type, so `recorder.ts` falls back to WebCodecs fed by a
   main-thread `ScriptProcessorNode`, while the meter restyles 36 bars every frame, each with a
   75 ms transition (39 running animations). The Flatpak's WebKit records webm/ogg Opus.
8. **Ambient glare drift costs ~38% CPU at idle** (web 21.5% + UI 16.2%, vs ~9% paused) and
   runs all the time on Practice (the code comment already measured 23 ms frames).

**Stability**
9. **Web process crashed** once: JavaScriptCore `pas_panic_on_out_of_memory_error` (SIGILL, core
   dump) after ~15 min including a recording and repeated theme switches; the window stays blank
   with no reload. Practice with two long takes holds ~1 GB resident in the web process (steady:
   no growth across scrolling, theme flips or a recording). The machine had 2 GB free and 14 GB
   swap in use, so a 1 GB baseline is risky on 11 GB laptops.

**Visual glitches**
10. Voice download progress runs **backwards**: 2% during "Fetching voice config…", then 0% at
    "Downloading 0 / 64 MB" (regression of the 2026-10 fix, or a second code path).
11. Elements with a `title` (66 in components) get an **unthemed native GTK tooltip** (black box,
    e.g. "New prompt", "Rename"); others get none; elsewhere the app draws neo tooltips.
12. History **Rename/Delete use `window.prompt`/`window.confirm`** (`history/+page.svelte:338,352`):
    unstyled native WebKitGTK dialogs (under automation they hang the page).
13. Transcript words are buttons with `px-0.5`, so punctuation floats: "Bon , euh ,", "tard .".
14. Error banner shows raw provider JSON ("Groq speech-to-text failed (HTTP 401):
    {"error":…}"), pushes the take card down ~45 px when it appears, and the progress read
    "Groq ready · 100%" just before the failure.
15. After analysing, the mode switch pops back in pieces ("Exam" alone for a frame).
16. Microphone pre-prompt: the blurred scrim appears ~130 ms before the dialog, and covers the
    custom window bar (minimise/maximise/close unusable while it is open).
17. Recording timer spacing "0:04/ 1:00"; History search placeholder truncated ("Search title
    or transcri…"); the scrollbar thumb's 3 px `--background` border paints a flat strip over the
    textured page; About runs "Source on GitHub" and "Report an issue" together and its GitHub
    card overflows the bottom of its tilted frame; the install toast covers "Ready to practise".
18. Svelte `derived_inert` warnings when leaving History and Settings (a derived read after its
    effect was destroyed).

**Copy (not visual)**: the Voice step promises Piper ~64 MB while the default local voice may be
Supertonic; the Ready step asks to install language data even with cloud speech-to-text; "Skip
the check" still requires a key.

**Not covered**: a real microphone, successful transcription and LLM feedback (no keys used), the
real KDE session (headless GNOME compositor stood in), mouse-drag window resizing, `.deb`/`.rpm`,
HiDPI scaling.
- **Fix** (decisions.md, "Linux smoothness fixes"): transitions off for a theme switch and no keyed
  icon fade; card shadows as fixed layers; no transitions on transcript words and no padding gap;
  mic level in its own store and a one-transform waveform; the glare stepped twice a second;
  Feedback slide and column change sequenced; the Feedback list swapped per take in one fade;
  paper textures in IndexedDB at screen size, world uniforms only when set; voice-download progress
  monotonic; cloud speech errors worded by the core (`providers.failure_message`) and the fake
  "Groq ready 100%" gone; the stack glides when notices come and go; the mode switch stays
  mounted; `title` hints as app tooltips; History dialogs instead of `prompt`/`confirm`; timer and
  scrollbar fixes; About's links, tag nesting and card frame; welcome names the real voice; the
  Linux shell reloads a crashed page.
- **Proof** (release build, same profile, WebKitGTK 2.50 from the AppImage, A/B in one sitting on
  a machine that was swapping): theme switch 2.6–2.8 s → 0.4–0.8 s (1.6 s the first time);
  Settings 1,343 → 574 ms; maximise 1,024 → 425 ms with no shader warnings or rejected `put`s;
  idle CPU 34% → 22%; filters 171–279 → 104–217 ms; panel close 335 → 261 ms, open 268 → 208 ms;
  stack scroll p95 44 → 18–20 ms. In the debug build on WebKitGTK 2.54: stack scroll steady 60 fps
  (worst frame 18 ms while moving), drift 55% → 14% CPU at 4 steps/s (now 2). Crash recovery seen
  three times. `svelte-check` 0 errors 0 warnings; Rust tests for app, bridge, llm-openai green.

### `native-stt` adapter was unused (closed 2026-11-16, ADR-013)
- The crate and the desktop `plugin:speech` path were removed rather than ported, so there is
  nothing left to wire. This was the migration review's only open Active entry.

### Word glosses ignored the hovered word and never fetched POS labels (2026-11-20)
- **Symptom**: hovering a word in a long take sent the whole transcript, and a take that already
  had saved meanings never got part-of-speech labels even with "show word POS" on.
- **Cause**: two bridge-port leftovers. `GlossesRequest` had no `word_index`, so serde silently
  dropped the UI's `wordIndex` and every request glossed the whole text. `EnrichTake::glosses`
  also returned saved meanings before checking `with_pos`, so POS was never requested for a text
  that already had glosses.
- **Fix**: `onspot-dsp::gloss` ports the ~90-word sentence packing (a sentence over 180 words is
  cut into windows, whole sentences otherwise share a section), the bridge carries `wordIndex`,
  and `onspot-app` fetches and merges only the hovered section, treating missing POS as
  not-ready. Legacy whole-text sets still cover every word and upgrade in place.
- **Proof**: `onspot-dsp` section tests; `onspot-app` enrichment tests (section merge, legacy
  preservation, POS fetch, readiness); `test:practice` now glosses two 50-word sections and
  asserts two LLM requests, one merged `sections` list of 100 words, and duplicate-request
  coalescing.

### Desktop/Android crashed on a fresh install: "unable to open database file" (2026-11-16)
- **Cause**: removing `tauri-plugin-sql` (ADR-012) also removed the code that created the app
  config folder; the core's rusqlite `open` creates the file but not its folder. Machines that had
  run 0.2.4 already had the folder, so local runs, the phone and the desktop checks all passed.
- **Fix**: `src-tauri/src/lib.rs` creates `app_config_dir` before opening `onspot.db`.
- **Proof**: the release's AppImage smoke test (fresh XDG profile) failed on `v0.2.4-rust.2` and
  passes from `fb86339`; locally `packaging/smoke-test.sh target/release/onspot` loads the UI.
  `v0.2.4-rust.1`/`.2` pre-releases predate the fix.

### First CI runs of the migration (2026-11-16)
- The release workflow looked for bundles in `src-tauri/target/`; since P0 the root workspace
  builds into `target/`. Fixed in `release.yml`.
- The architecture workflow had never run (main/PR only): the coupling audit walked git-ignored
  files (now `git ls-files`), the bridge job did not build the wasm package or the v0.2.4 fixture
  before `test:storage` (now `bridge:wasm` + `scripts/make-fixture.sh`).
- GitHub Pages (`BASE_PATH=/onspot`) failed prerendering `/about/` against the app shell's
  `<base href>`; the About page no longer prerenders (SPA rule in `+layout.ts`).

### The learner's dev server reloaded mid-clip: "speech failed … error loading dynamically imported module" (2026-11-16)
- **Cause**: the browser checks' own dev servers (other ports) shared `node_modules/.vite`, so
  the learner's `bun run dev` rebuilt its cache on restart ("vite config has changed"); the speech
  worker's deps, which the start-up scan cannot see, were then bundled on first use and Vite
  force-reloaded the page while the clip loaded. Builds also reloaded the open page by writing HTML
  into watched folders (build/, target/, src-tauri/gen).
- **Fix**: `ONSPOT_VITE_CACHE_DIR` for the checks (`node_modules/.vite-checks`);
  `optimizeDeps.include` for onnxruntime-web, @diffusionstudio/piper-wasm, piper-plus;
  `server.watch.ignored` for build/, target/, src-tauri/, deprecated/.
- **Proof**: `test:practice` passes while the learner's cache metadata stays byte-identical; the
  restarted server lists the three worker deps as pre-bundled.

### Sync could download over new takes; desktop opened the database twice (2026-11-16)
- **Symptom**: sync's "has this device changed?" counter (`revision.ts`) was bumped only by the
  TypeScript adapter, but takes, renames and deletions were written by the Rust repositories, so
  sync could treat a device with new takes as unchanged and, with a changed remote, replace them.
  The desktop also opened `onspot.db` through sqlx (plugin-sql) and rusqlite at once.
- **Fix**: ADR-012. The core owns the revision (`onspot-app::content_revision`, repositories
  wrapped) and every query; plugin-sql and the TS adapters/migrations are gone; the web keeps only
  the sqlite-wasm worker, and the core migrates after a host import.
- **Proof**: content-revision unit tests; `test:sync` writes a session through the core and gets
  `needs-choice` before the download; `test:portability` export → wipe → restore.

### The core's LLM requests were unpaced, uncounted and sent with the wrong options (2026-11-16)
- **Symptom**: the usage monitor missed every evaluation/translation/gloss/prompt-topic call;
  rate-limit pacing never engaged (a fresh evaluator per request) and assumed 8,000 TPM for every
  provider; translations went out without JSON mode, at 0.2 instead of 0.1, with a fixed 3,072-token
  budget; prompt topics at 0.2 instead of 0.9; the connection test used different prompt text; long
  takes and texts were never split; the "per-minute limit: continuing in N s…" notice was gone; a
  local LLM server was sent the custom provider's key (key slot guessed from the URL host).
- **Fix**: ADR-011. `onspot-app::{usage_ledger::UsageLedger, usage_pacing::RequestPacer}` (port of
  `ledger.ts`/`pacing.ts`), one per `Core`; `DeviceStore` port (`device.read`/`device.write`, same
  `onspot.usage.v1` record); client rewritten with per-caller `CompletionOptions`; evaluation (260
  words) and translation (60 words) parts over `onspot-dsp::segments::sentence_chunks` (golden
  pinned); `LlmEndpoint.keyId` + key slot rule `llmKeySlotFor`/`resolve_endpoint`; transient
  `candidate` slot for the setup guide's unsaved key; `pacing_wait_changed` event.
- **Proof**: 301 workspace tests (new: pacer, ledger, evaluator retries/options/parts, chunk golden);
  `test:practice` now asserts every LLM and STT call is in the ledger (6/6, 1/1).

### `bun run golden:capture` was broken (2026-11-16)
- **Cause**: `languages/textLanguage.ts` was archived after the capture script was last run; the
  archived evaluator still imported it through `#lib`. Fixed by pointing archived modules at their
  archived siblings. Recapture changes only the `source` metadata.

### Test browsers were not muted (2026-11-16)
- The practice/storage/sync/portability checks launched Chrome without `--mute-audio` (practice
  also allows autoplay). All five launches now pass it.

### Dark mode read as one fogged surface with no depth (2026-11-06)
- **Symptom**: light mode had clear cards, controls and panels; dark mode made every component look
  like the same dark material with a global filter over it, hard to separate from the page.
- **Cause**: the dark paper texture's shadow colour `#3d3830` lifted the rendered page to about
  `#2c2823` (not the `#151412` token), while the attempt card was `#24211c` and sheets `#1e1c19`.
  Black layered shadows are invisible on dark, the 72%-opaque frosted sheet let the blurred page
  flatten it, and the Feedback notebook used the raw page colour, reading as a hole.
- **Fix**: a real surface ladder (page `#12110f`, card `#24211d`, inset `#1a1815`, key `#332e27`,
  well `#0d0c0b`), darker paper params, 90% sheet frost, brighter text/borders, and subtle white
  catchlights (`--shade-light` 0.20, lit card/panel top edges, header seams). Files: `app.css`,
  `routes/+layout.svelte`, `AttemptCard.svelte`, `FeedbackPanel.svelte`, `AppHeader.svelte`.
- **Proof**: seeded light/dark screenshots of Practice, History, Insights, Settings; key dark
  contrast pairs 13.6:1 / 7.2:1 / 5.8:1 (foreground / muted / faint on card). `bun run check` 0/0,
  build and SPDX pass; Playwright feature 18/18 plus the phone layout checks.




### A selection showed an expression's terse gloss (2026-11-01, user report)
- **Symptom**: selecting "j'ai préféré" showed "preferred", not "I preferred".
- **Cause**: the word-meaning request had marked the compound tense as an expression glossed
  "preferred", and a selection matching an expression's range reused that gloss.
- **Fix**: selections only reuse saved selections (`origin === 'selection'`) and are otherwise
  translated as selected; the gloss prompt says compound tenses are not expressions and an
  expression's meaning includes its subject.

### Whitespace between Svelte tags inside `.transcript-text` renders (2026-11-01)
- `Transcript.svelte` renders with `white-space: pre-wrap`, so a line break between sibling tags in
  the token loop becomes a visible space before every word. Keep the loop's tags joined.

### Saved translations regenerated after every restart (2026-11-01, user report)
- **Symptom**: reopening an old session and choosing a translation "buffered": the app asked the LLM
  again for translations it had already generated (and paid for).
- **Cause**: `mapAttempt` (`SqlDatabaseAdapter.ts`) kept the set's `version` only when it was the
  literal `2`; `TRANSLATION_SET_VERSION` is 3, so every set loaded versionless and
  `translationsCurrent` called it outdated. It also dropped `instructionLanguage`. The backup
  import (`utils/export.ts`) had the same hard-coded `2`. Saving was always fine.
- **Fix**: both readers keep any positive integer version and the instruction language as stored.
  Verified: generate, reload, reopen the session → shown from storage, no new request.

### Groq rejected an almost-valid JSON reply (HTTP 400 json_validate_failed)
- **Symptom**: "openai/gpt-oss-120b request failed (HTTP 400): … json_validate_failed …" when
  generating translations; the reply in `failed_generation` was complete except for a stray `"`
  between `]` and `}}`.
- **Cause**: Groq validates JSON-mode output and rejects the whole reply over one character; the
  client surfaced the raw error.
- **Fix**: `chatCompletion` repairs `failed_generation` (`jsonRepair.ts`) and returns it, otherwise
  retries once, otherwise shows a readable error. Verified by intercepting the request in the
  browser: repaired (1 request), retried (2 requests), gave up (2 requests, readable error).
- **Files**: `src/lib/adapters/llm/client.ts`, `src/lib/adapters/llm/jsonRepair.ts`, `evaluate.ts`

### Expanded Processing Rows Clipped Their Controls On The Right (2026-10-30)
- **Symptom:** opening Speech-to-text / LLM / Text-to-speech in Settings cut off the raised neo
  controls' shadows and the inset panel's right corners at the card's content edge.
- **Cause:** the 0fr/1fr disclosure in `CapabilityRow.svelte` needs `overflow: hidden` on
  `.capability-detail-inner`, whose box ended exactly at the content edge, where the controls end.
- **Fix:** the clip box reaches out 1.125rem on both sides (`margin-inline` negative, `padding-inline`
  back), so content stays aligned with the row header and shadows have room; the card's 20–28px side
  padding holds it. Measured at 1920 and 390px: 18px of room, content edges unchanged, no overflow.
- **Trap:** neo's `--neo-shadow-margin-lg` reads as `0` inside the settings card, so a
  `var(--neo-shadow-margin-lg)` bleed silently did nothing; the value is a fixed constant.

### Restoring A Non-onspot `.sqlite` File Wiped The Database (2026-10-03)
- **Cause**: the worker imported any SQLite image, then migrations produced an empty schema.
- **Fix**: `sqlite.worker.ts` `checkBackup` requires the onspot tables + `integrity_check` before
  replacing anything; the user gets "not an onspot backup, nothing was changed".
- **Proof**: Chromium: foreign file rejected with 6 sessions intact; export→import round trip kept all.

### Web SQLite Restore Failed With `Unknown write() failure.`
- **Symptom** (Zen/Firefox report): after choosing a `.sqlite` backup and confirming, the restore
  toast showed `Unknown write() failure.` and the data was not replaced.
- **Cause**: the web worker imported the backup with `SAH.pool.importDb('/onspot.db', bytes)`.
  That path writes the whole image with one large
  `FileSystemSyncAccessHandle.write()` (and never truncates); sqlite-wasm's SAH `xWrite` guard
  throws `Unknown write() failure.` when that write comes back short. Some Firefox-family builds
  short-write the large buffer even though ordinary page-sized SQLite writes succeed all day.
- **Fix**: write the backup through SQLite itself. The worker deserializes the image into the
  connection's in-memory main database (`sqlite3_deserialize`), `pool.unlink('/onspot.db')`,
  rewrites the file with `VACUUM INTO` (normal VFS write path), and reopens it. No large raw
  OPFS write remains; `init()` still migrates older backups because `VACUUM INTO` preserves
  `schema_migrations`.
- **Proof**: Playwright Firefox against the user's real backup — table-for-table parity
  (`5|11|14|14|16|14`), `pragma integrity_check` ok, no orphaned attempts, and a hand-built v5
  database imports then backfills `prompts.language='fr'` via migration v6.
- **Files**: `sqlite.worker.ts`

### The SQLite Restore Confirmation Trapped The User
- **Symptom** (Firefox report): picking a `.sqlite` file showed “Replace this device’s
  database?”, and the message would not go away — even after clicking **Replace database** — so
  the app had to be reloaded. After reloading, the backup had not been imported.
- **Cause**: bits-ui 2.19’s `AlertDialog.Action` deliberately does not close the dialog (only
  `Cancel` does). On the success path Settings navigated to History and hid the modal, but an
  error path (or the History empty-state flow) left it open forever. The user’s import had failed
  and the error toast was hidden behind the modal they could no longer dismiss.
- **Fix**: `RestoreDatabaseButton.restore()` closes its bound `confirmOpen` before running, and
  VoicePreview’s regenerate dialog closes `regenerateOpen` the same way. The dialog now always
  dismisses and the toast (success or failure) is visible.
- **Proof**: Playwright Firefox 155 with the user’s real backup — dialog closes on success and on
  a rejected file, 5 sessions restore, a failed import leaves the data intact (7/7); Chromium
  suites 19/19 and 8/8.
- **Files**: `RestoreDatabaseButton.svelte`, `VoicePreview.svelte`

### Refresh Showed An Empty Practice Screen Despite Persisted Sessions
- **Symptom**: sessions existed in SQLite and appeared in History, but reloading/restarting the
  app returned Practice to a blank draft; a silently incremented Vite port could also expose a
  genuinely fresh OPFS database with the same empty appearance.
- **Cause**: `initPractice()` only opened SQLite and seeded prompts. Its in-memory store was never
  rehydrated from `listSessions()`/`openSession()` on a new JavaScript context. Vite was not using
  `strictPort`, and History did not catch DB startup errors, so three different states looked empty.
- **Fix**: boot restores the newest saved session, Vite is pinned to strict ports, and History now
  separates Loading / load failure with Retry / truly empty storage with direct backup restore.
  Both restore surfaces hydrate Practice immediately. Removed eager `pagehide`
  worker termination, which could kill writes or leave a bfcache-restored singleton with a dead
  worker.
- **Proof**: a persisted 5-session/11-attempt profile restored the latest two-take session after
  reload and a full Chromium restart; History still listed all five sessions with no page errors.
- **Files**: `stores/practice.ts`, `adapters/db/index.ts`, `routes/history/+page.svelte`,
  `vite.config.ts`

### Writing In `docs/` Reloaded The Dev App
- **Symptom**: typing in `docs/*.md` triggered a full page reload of the running dev app, losing
  in-page state, even though `docs/` is never imported by app code.
- **Cause**: Tailwind v4's Vite plugin scans the whole project root for class candidates
  (including Markdown) and registers every scanned file as a build dependency of `app.css`.
  Vite then maps a change in that file to the CSS module, finds no HMR boundary, and sends a full
  reload (logged as `page reload docs/...`).
- **Fix**: exclude non-app content from Tailwind's scan in `src/app.css` with
  `@source not '../docs'` plus `.agents`, `eval` and `repomix`. App code (`src/`) is still
  scanned, so utility classes keep working. A dev server started before the fix keeps the stale
  watcher registrations and must be restarted once.
- **Files**: `src/app.css`

### Long Cards Flipped Away While Being Read (conveyor removed 2026-10-31; tall cards now scroll inside the stack)
- **Symptom**: expanding the word breakdown on a long take and scrolling down through it made the
  card rotate/curve off-screen. The card expanded visually but the conveyor kept treating the
  card's exit progress as if it were short.
- **Cause**: the exit view timeline (`animation-range: exit 0% exit 100%`) is anchored to the
  card's box. For a card taller than the viewport, the exit range is already part-way through as
  soon as it is on screen, so ordinary scrolling inside it maps to heavy `rotateX`/fade.
- **Fix**: cards taller than `max(480px, 75% viewport)` get a JS-applied `tall` class that
  disables the conveyor animation (`.attempt-slot:global(.tall)`), so they scroll flat. Every
  slot is `ResizeObserver`-watched; the callback only re-evaluates the card whose size changed.
  The rAF fallback skips tall slots too.
- **Svelte trap**: a plain `.attempt-slot.tall` selector is pruned because the class is added at
  runtime; the selector must be `:global(.tall)` on the scoped parent.
- **Files**: `AttemptStream.svelte`

### Feedback Tabs And Mode Switch Looked Unselected
- **Symptom**: "all/errors/warnings/suggestions — all has the same colour when selected and
  unselected"; the Exam/Casual switch was equally bland.
- **Cause**: bits-ui's Tabs trigger exposes its state as `data-state="active|inactive"`, but the
  shadcn base classes and our custom classes targeted `data-active:`. That variant never matched,
  so the selected pill had a transparent background exactly like the unselected ones.
- **Fix**: selected styling now targets `[data-state=active]` (`data-[state=active]:` in markup).
  Each severity gets its own tint; `All` is a high-contrast neutral pill. Equal four-column grid
  with important utilities also fixed the `All` column being wider than the rest.
- **Files**: `FeedbackPanel.svelte`, `routes/+page.svelte`

### Piper Multi-Speaker Voices Failed With "input 'sid' is missing in 'feeds'"
- **Symptom**: `Piper UPMC (F, medium)` synthesized nothing: `[Failed: input 'sid' is missing in 'feeds'.]`
- **Cause**: French Piper voices are not structurally interchangeable. `siwis` and `tom` are single-speaker, but `upmc` has **2** speakers (jessica, pierre) and `mls` has **125** — those graphs declare an extra `sid` (speaker id) input. The adapter only ever fed `input`, `input_lengths` and `scales`.
- **Fix**: feed `sid` when `session.inputNames` contains it, taking the id from the card's speaker selector. Single-speaker graphs reject the extra feed, so it is conditional, not unconditional.
- **Files**: `PiperAdapter.ts`

### One Card Per Variant Instead Of Per Model
- **Symptom**: eight TTS cards, five of which were the same model at different voices, two the same model at different precision.
- **Fix**: one card per model; voice, speaker and quantization are a config section on the card. Changing any of them swaps weights, so the adapter disposes its session and returns to `Unloaded`. Sample rates also vary per voice (16/22/44 kHz), so `config.sampleRate` is refreshed on load rather than hardcoded.
- **Files**: `PiperAdapter.ts`, `MmsTtsAdapter.ts`, `WebSpeechTtsAdapter.ts`, `tts/registry.ts`, `TtsLab.svelte`, `types.ts`

### Every Model Froze At 95% While Preloading
- **Symptom**: "i try preloading all the models, each one gets stuck at 95%." Reproduced in headful Chrome: all three ONNX cards sat at `⏳ Loading... 95%` with the bar at 95% while the browser cache held only 107MB — whisper-base alone is 291MB, so nothing was close to finished.
- **Cause**: self-inflicted, in the first version of `createDownloadProgress`. Two mistakes compounding:
  1. The percentage counted **every** file. `config.json`, `tokenizer.json` and friends are a few KB and complete almost instantly, so `loaded / total` hit 1.0 before a single byte of the 209MB decoder had arrived.
  2. The ratio was then clamped monotonic to stop it running backwards. When the real weights started and the denominator grew, the clamp refused to let the figure fall — so it locked at the 95% cap and never moved again for the entire download.
- **Fix**: compute the percentage over weight files only (>= 1MB), and drop the monotonic clamp. Also suppress reporting entirely while any initiated file has neither a known size nor a completion — otherwise a cached encoder finishing before the decoder announced itself briefly showed `99% - Preparing inference session...`.
- **Second half of the symptom**: the card markup rendered only `{model.progress?.progress}%` and never `model.progress.status`, so every message the tracker produced was invisible. The card now shows `47% - Downloading 138 / 293 MB`, and the bar runs a compositor-driven shimmer past 95% so session creation does not look like a hang.
- **Files**: `engine.ts`, `ModelSelector.svelte`

### Progress Bar Ran Backwards During Model Download
- **Symptom**: "whisper base never preloads, the progress bar increases and decreases." The bar filled to 100%, snapped back to 0, filled again, then jumped backwards on each file completion.
- **Cause**: Every adapter forwarded `info.progress` straight to the UI. Transformers.js reports progress **per file**, and a Whisper repo is several files (encoder, merged decoder, tokenizer, config), so each one ran its own 0-100. The `status === 'done'` branch made it worse by hardcoding 80, and `status === 'download'` by hardcoding 25 -- both could drop the bar from a higher value.
- **Fix**: `createDownloadProgress()` in `engine.ts` accumulates bytes across all files and reports one figure, clamped monotonic (the denominator still grows when a new file announces its size). Shows `Downloading 124 / 291 MB`, then `Preparing inference session...` once bytes land, since session creation is not instant at this size.
- **Files**: `engine.ts`, all three ONNX adapters

### The UI Advertised 77MB While Downloading 291MB
- **Symptom**: whisper-base appeared to never finish loading.
- **Cause**: `quantizedSize` in the registry advertised "~77 MB" for whisper-base and "~41 MB" for whisper-tiny. Those are the **q8** sizes, but the adapters download **fp32** — encoder 82.5MB + merged decoder 208.5MB = **291MB**. The card had been describing a precision the code never fetched, so the load looked stuck when it was merely 3.8x bigger than promised.
- **Fix**: labels now state the real fp32 download (`~291 MB (fp32)`), and the progress bar reports actual MB.
- **Attempted and reverted**: defaulting to q8 to make the download match the old label. q8 loads in `onnxruntime-node` with an identical 7.2% WER, but ONNX Runtime **Web** rejects it with the same `TransposeDQWeightsForMatMulNBits` error as q4/bnb4 — see known-issues.md. The 291MB download stands until ORT-Web can load quantized weights.
- **Files**: `engine.ts`, `registry.ts`, `MoonshineTinyFrAdapter.ts`

### Model Cards Showed "Unloaded" After A Successful Benchmark
- **Symptom**: run a benchmark, get results, but every model card still reads `Unloaded` with a `Pre-load` button — even though the models are loaded and sitting in memory.
- **Cause**: `BenchmarkRunner` loads models through `sttRegistry.runTranscription()`, while `ModelSelector` only calls `refreshModels()` from its own handlers (mount, pre-load click, custom-model add/remove). Nothing told it the registry had changed.
- **Fix**: `ModelSelector` exports `refresh()`; `App.svelte` binds the component and calls it from `handleResultsReady`.
- **Why it mattered more after the q4 work**: the ready badge now carries the resolved backend and precision (`✓ Ready · wasm / q4`), which is how you tell whether an RTF number is comparable. Stale cards meant that badge never appeared in the normal flow.
- **Files**: `ModelSelector.svelte`, `App.svelte`

### Header Badges Were Biased And Factually Wrong
- **Symptom**: caught in a screenshot of the running app, not in code review.
- **Cause**: the header carried a hardcoded `Moonshine ONNX` badge (the same favouritism as the model cards, missed on the first pass), and a second badge reading `⚡ WebGPU Ready` whenever `'gpu' in navigator` — browser *capability*, not what runs. It claimed WebGPU while every model was executing on WASM.
- **Fix**: Moonshine badge removed; the backend badge now calls `detectDevice()` and shows the resolved device with the dtype, e.g. `⚙️ WebAssembly · fp32`. This matters beyond cosmetics — RTF is not comparable across backends, so the page has to say which one produced the numbers.
- **Files**: `Header.svelte`

### Moonshine Was Pre-Selected And Visually Favoured
- **Symptom**: "the moonshine tiny is preselected by default. do not select or bias any choice by default."
- **Cause**: `selectedModelIds` / `selectedIds` were seeded with `['moonshine-tiny-fr']`; `ModelSelector` gave that card a `featured` border and a "⭐ User Goal Model" ribbon; `ResultsDisplay` gave its result card a `highlighted` border and a "Moonshine Model" badge; `registry.ts` called it "Primary Model requested by user". `removeCustomModel` also force-selected `models[0]` whenever the selection emptied.
- **Why it matters**: this is a comparison tool. A default pick and a gold star put a thumb on the scale before the user chooses -- and it favoured the *worst* of the three models (64.8% WER vs whisper-base's 7.2%).
- **Fix**: selection starts empty, all per-model styling removed, registry comments neutralised, and an empty selection is now allowed to stay empty. The run button reads "Select a model to benchmark" at zero.
- **Files**: `App.svelte`, `ModelSelector.svelte`, `ResultsDisplay.svelte`, `BenchmarkRunner.svelte`, `registry.ts`

### Adding An Eval Set Required Editing Source
- **Symptom**: `eval/` is manually curated test data, but adding `eval/set2` meant copying a file into `public/samples/`, pasting its transcript into `audio.ts` as a string constant, and adding an array entry.
- **Cause**: Vite only serves `public/`, so the previous session copied the clip and inlined the transcript -- which also duplicated the transcript in two places that could drift.
- **Fix**: `import.meta.glob` with root-relative patterns discovers `/eval/*/*.{mp3,wav,...}` and `/eval/*/*.txt` at build time. Drop in a folder and it appears, scored. `public/samples/` deleted; `eval/set1/transcript.txt` is now the single source.
- **Files**: `audio.ts`

### Long Audio Lost Its First 25 Seconds
- **Symptom**: Transcripts of clips longer than 30s were missing large spans of speech. On `eval/set1` whisper-base scored 32.8% WER with the opening quarter of the conversation simply absent.
- **Cause**: `chunk_length_s: 30` + `stride_length_s: 5` without `return_timestamps`. Transformers.js then merges adjacent chunks by searching for the longest common token sequence in the overlap; on real speech it picks a wrong alignment and drops a whole chunk. Adding timestamps helped (21.6%) but duplicated the overlap, and the score swung between 8.0% and 63.2% across a two-second change in stride. `stride_length_s >= chunk_length_s / 2` gives a step size of 0 and loops forever.
- **Fix**: Replaced pipeline chunking with sequential long-form decoding (`whisperTranscribe` in `engine.ts`): decode a 30s window, seek to the end of the last segment Whisper emitted a timestamp for, decode again from there. No overlap, no stride to tune. 7.2% WER and roughly 2x faster.
- **Files**: `engine.ts`, `WhisperAdapter.ts`, `CustomHFAdapter.ts`

### Hardcoded WebGPU Device Crashed Non-WebGPU Browsers
- **Symptom**: `Error: Unsupported device: "webgpu". Should be one of: wasm.` before any model loaded.
- **Cause**: Every adapter passed `device: 'webgpu'` unconditionally. Transformers.js only registers the webgpu backend when `navigator.gpu` exists, and throws otherwise.
- **Fix**: `detectDevice()` probes for an actual GPU adapter and `createASRPipeline()` retries on WASM if the GPU backend fails to initialise. WASM is now the default because ORT-Web's WebGPU numerics vary by driver, which an evaluation tool should not trust silently; opt in with `VITE_STT_DEVICE=webgpu`.
- **Files**: `engine.ts`, all adapters

### Preset "French Samples" Were Sine Tones With Invented Transcripts
- **Symptom**: Benchmarks run straight after page load reported meaningless error rates.
- **Cause**: `generateSyntheticTestAudio` emits 220/440/880Hz harmonics, but each preset carried a French reference transcript. The app auto-selected one of these on mount.
- **Fix**: Presets are now the real `eval/set1` recording with its human transcript, plus an explicitly unscored tone entry for checking the pipeline end to end.
- **Files**: `audio.ts`, `AudioInputSection.svelte`

### Reference Text Followed The Wrong Audio
- **Symptom**: WER/CER and the word diff scored uploads and recordings against a previous clip's transcript.
- **Cause**: `processFile`/`stopRecording` re-dispatched the stale preset `referenceText`. Separately `referenceText` was passed to `BenchmarkRunner` unbound, so what the user typed never reached `ResultsDisplay`.
- **Fix**: Clear reference text when the audio source changes; `bind:referenceText` in `App.svelte`.
- **Files**: `AudioInputSection.svelte`, `App.svelte`

### WER Inflated By Typographic Apostrophes
- **Symptom**: Every French contraction counted as an error even when transcribed correctly.
- **Cause**: `normalizeFrenchText` kept `'` (U+0027) but replaced U+2019 with a space, so the reference "c’est" normalized to "c est" while the hypothesis "c'est" stayed one token.
- **Fix**: Fold U+2019/U+02BC/U+00B4/backtick to U+0027 before normalizing.
- **Files**: `metrics.ts`

### Resampling Had No Anti-Alias Filter
- **Symptom**: None measurable on `eval/set1` -- flagged as a correctness issue, not a cause of the bad transcripts.
- **Cause**: Audio was decoded at the hardware rate then replayed through an `AudioBufferSourceNode` into a 16kHz `OfflineAudioContext`. That node resamples by linear interpolation, folding everything above 8kHz back into the speech band.
- **Fix**: Decode directly into a 16kHz `OfflineAudioContext` so the browser's own resampler does the conversion; explicit channel downmix; windowed-sinc fallback for the `AudioBuffer` input path.
- **Files**: `audio.ts`

### Moonshine Ignored chunk_length_s
- **Symptom**: Moonshine returned a jumble of phrases for a 63s clip -- 91.2% WER.
- **Cause**: The pipeline's chunking applies to Whisper-family models. Passing `chunk_length_s` to Moonshine produces byte-identical output, so the whole 63s clip went in at once against a model trained on <= 30s.
- **Fix**: `windowedTranscribe` splits into fixed 30s windows in the adapter; token budget is now sized per window at Moonshine's documented 6.5 tokens/s. 91.2% -> 64.8% WER. Still a weak baseline.
- **Files**: `engine.ts`, `MoonshineTinyFrAdapter.ts`

### ONNX Quantization Incompatibility (TransposeDQWeightsForMatMulNBits)
- **Symptom**: `Can't create a session. ERROR_CODE: 1, ERROR_MESSAGE: qdq_actions.cc:137 TransposeDQWeightsForMatMulNBits Missing required scale`
- **Cause**: Transformers.js v3 auto-selected `q4`/`bnb4` quantized ONNX weights that ONNX Runtime Web doesn't support in browser.
- **Fix**: Explicitly set `dtype: 'fp32'` in the pipeline configuration for all adapters.
- **Files**: `MoonshineTinyFrAdapter.ts`, `WhisperAdapter.ts`

### Browser Freezing During Inference
- **Symptom**: UI completely locks up when running transcription, especially on Whisper Base (74M params).
- **Cause**: ONNX Runtime running on CPU (WASM) in the main thread.
- **Fix**: Set `device: 'webgpu'` to offload inference to GPU.
- **Files**: `MoonshineTinyFrAdapter.ts`, `WhisperAdapter.ts`
- **Superseded**: hardcoding webgpu broke every browser without it. WASM is the default again, now with `numThreads` set when the page is cross-origin isolated. The product fix is complete: local STT loading and inference run in `src/lib/speech/stt/transformers/stt.worker.ts`.

### Long Audio Tokenization Crash
- **Symptom**: `Error: token_ids must be a non-empty array of integers.`
- **Cause**: Audio files longer than 30 seconds exceed Whisper's context window, producing empty/invalid token arrays.
- **Fix**: Added `chunk_length_s: 30` and `stride_length_s: 5` to Whisper transcription options for automatic chunked ASR.
- **Files**: `WhisperAdapter.ts`, `CustomHFAdapter.ts`
- **Superseded**: this fix stopped the crash but silently dropped audio. See "Long Audio Lost Its First 25 Seconds" above.

### ModelSelector Prevents Deselection
- **Symptom**: Cannot uncheck the last selected model; clicking it does nothing.
- **Cause**: Guard `if (selectedIds.length > 1)` prevented deselection when only one model was selected.
- **Fix**: Removed the guard to allow empty selections.
- **Files**: `ModelSelector.svelte`

### Inference And Model Loading Ran On The Main Thread
- **Symptom**: the tab is unresponsive while a model loads or a transcription runs. Severe enough that in a Playwright run against the real UI, the driver could not click the second "Pre-load" button — its actionability checks time out because the page never yields. Preloading several models makes it much worse.
- **Cause**: `createASRPipeline` ran in the page context. ORT-Web uses worker threads for compute kernels when cross-origin isolated, but the pipeline's own JS — feature extraction, the decode loop, and ONNX session construction — stayed on the main thread.
- **Fix (product)**: `src/lib/speech/stt/transformers/stt.worker.ts` owns the pipeline, download progress and the decode loop; `src/lib/speech/stt/transformers/WorkerWhisperAdapter.ts` is the main-thread proxy and moves PCM in by transfer. Browser-verified that the worker imports Transformers.js and relays real download progress (`31 / 302 MB`) with no console errors. See `state.md` and `tasks.md`.
- **Files**: `src/lib/speech/stt/transformers/stt.worker.ts`, `src/lib/speech/stt/transformers/WorkerWhisperAdapter.ts`, `src/lib/speech/stt/service.ts`

## Fixed 2026-09-25: Firefox `.sqlite` restore "Unknown write() failure" + data loss on failure
- **Symptom**: restore works in Chrome, fails in Firefox/Zen with `Unknown write() failure.`.
- **Cause**: Firefox per-site (eTLD+1: all localhost ports) best-effort quota, sized from free disk;
  at the limit OPFS `write()` returns short. Worse, the old DB was unlinked before the write, so a
  failed restore emptied the database.
- **Fix**: in-memory rollback + rescue download in the worker; persist() requested from the confirm
  click; quota pre-check with an actionable `StorageFullError`. See last-session 2026-09-25.
