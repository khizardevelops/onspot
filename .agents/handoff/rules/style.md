# Style

Document coding, naming, file organization, tooling, and communication preferences.

## Code Style

### Semantic, robust, easy on the eyes (user, 2026-10-07)
The user cares about three things together: **architecture**, **robustness**, and **code a human
reads without effort**. Readable never means "the shortest thing that happens to work", and it
never excuses fragile or gimmicky code. More lines are fine; dense lines are not.

- **Names say what things are.** `activeUsers`, `basePrice`, `finalPricePerUser`; never `t`,
  `u`, `x`, `s`, `isP`. Booleans read as questions (`isActive`, `hasModel`). Functions are verbs
  that say the outcome (`calculateActiveTotal`, `downloadModel`).
- **No magic values.** Numbers and strings with meaning become named constants next to the code
  that uses them, with a comment when the value came from a measurement or a spec
  (`PREMIUM_DISCOUNT_RATE = 0.8`, `IDLE_RELEASE_MS = 90_000`).
- **One step per line, and name the steps.** Split chains and nested ternaries into named
  intermediate variables (`const activeUsers = users.filter(...)`) so each line does one thing.
- **Whitespace shows structure.** A blank line between the logical steps of a function (gather,
  decide, act, return); a blank line around multi-line blocks. Align object literals in data
  tables when it helps scanning. Never cram several statements or conditions onto one line.
- **Every exported function has a doc comment** saying what it does, its inputs and its result
  (`/** ... @param ... @returns ... */` in TS, `///` in Rust). Internal helpers get one when the
  name is not enough.
- **Robust by default.** Validate input at boundaries (IPC, network, files, LLM output); handle
  each failure explicitly with an error message a learner can act on; no silent `catch {}`; no
  "works on my machine" shortcuts. Prefer a well-tested library over clever code.
- **Architecture first.** Code lives in the capability folder it belongs to, behind the
  interface that capability exposes (see File Organization); a function that reaches across
  layers is a design problem, not a formatting one.

Reference: not `function t(u, p) { return u.filter(x => x.a === true).reduce((s, x) => s + (x.isP
? p * 0.8 : p), 0); }` but a named constant, a doc comment, a named `activeUsers` step, a named
`finalPricePerUser`, and blank lines between the steps.

### General
- **The repo must read as if a careful human wrote it.** The user rejects "AI spaghetti":
  no speculative abstractions, no layers without a second caller, no duplicated helpers, no
  dead code left behind. Prefer the obvious, boring implementation.
- **Use established, popular packages instead of hand-writing what they already do.** Writing
  everything from first principles is itself a source of spaghetti. Check for a well-maintained
  library (and the platform's own APIs) before writing parsing, networking, audio, validation,
  date/format or UI-widget code; hand-write only the glue between them. "Readable" is about
  code structure, not about avoiding dependencies. Rejecting a library is fine when it would
  reshape the whole codebase's style (e.g. Effect, decided 2026-10-07) or pins conflicting
  runtimes; say why when you do.
- One responsibility per file; small, named functions; types next to the code that owns them.
- Comments explain *why* (constraints, measured evidence, traps), never restate the code.
- When replacing something, delete the old path in the same change. Grep for importers first.

## File Organization
- Organise by feature/capability, not by kind of file. A capability folder (e.g. `src/lib/speech/`)
  holds its interface, registry and one sub-folder per implementation.
- Each folder that is a module boundary gets a short `README.md` only if its purpose is not
  obvious from names (what it is, how to add one more, what not to do).
- Dev-only tooling stays out of product folders (`src/routes/model-lab/`, `tools/`).

## Naming

## Preferred Tools

## Preferred Patterns

### Product UI
- Keep the default surface minimal and use as little screen space as the task permits.
- Use progressive disclosure for secondary detail and infrequent actions. Show the primary result
  first; reveal alternatives, breakdowns, regeneration, and other detail only when requested.
- Avoid duplicate navigation, labels above self-explanatory content, floating counters, and
  controls that compete with the learner's transcript or feedback.
- Keep compact text labels where an icon alone would make an action unclear.

### Components
- Every interactive part is built on Ark UI (`@ark-ui/svelte`; neo-svelte was removed on
  2026-11-23). Reusable parts are in `src/lib/components/ui/`: Button, ToggleButton, TextField,
  Switch, RadioGroup, Checkbox, Slider, FileButton, Select, Menu, Tooltip, Dialog, Tabs,
  SegmentedControl, Collapsible, Progress, plus `positioning.ts`. Ark has no button or card:
  `ui/Button` is plain HTML that works as an Ark `asChild` target (it spreads every attribute,
  handler and attachment). Don't hand-roll a part Ark has; don't bring back shadcn, bits-ui or neo.
- Floating parts position through `ui/positioning.ts`: the interface scale is CSS `zoom` on
  `<html>`, which Zag's floating-ui does not account for.
- Style a part in its own `ui/` component, on Ark's `[data-scope][data-part][data-state]`, from
  the tokens. Portalled parts (menus, lists, tooltips, dialogs, toasts) need `:global` rules
  scoped by their own class. **Their current look is a placeholder**: the controls are being
  redrawn as hardware (see "The look" below).
- Text contrast ≥ 3:1 in both themes (body text ≥ 4.5:1); interactive ink gets stronger on hover,
  never paler. Verify with the contrast scan, not by eye.
- Interactive feedback ≤ ~100ms, no hover/transition delays. Animate opacity/transform only
  (a theme switch must restyle without transitions); Ark parts animate with keyframes on
  `data-state` using the `--motion-*` tokens, which are 0ms under reduced motion. No looping
  decoration.
- Menus: `ui/Menu` (click only, unmounted when closed, order never reversed, closes on page
  scroll). Tooltips: `ui/Tooltip` (250ms rest, at once along a row, never on focus or touch);
  every `title` shows as one through `TitleTooltips`. Dialogs: `ui/Dialog`; confirms and renames
  `ConfirmDialog`. Selects: `ui/Select` (`SettingSelect` in Settings). Presses show at once on
  touch (`gestures/pressFeedback.ts`, carried by `ui/Button`).
- The logo: `AppLogo.svelte`. On/off: `ui/Switch`. Counts with nouns: `countLabel`
  (`utils/plural.ts`).
- Selected buttons/toggles/tabs: accent (`--primary`) border via real state — `aria-pressed`,
  `aria-checked`, `aria-current="page"`, or `.is-selected`; controls with their own selection
  colours add `.custom-selection`. The one action a screen or dialog is for: `<Button
  variant="primary">` (`variant="destructive"` for delete/replace).

### The look: a study desk (unslop pass, 2026-11-22; controls under redesign 2026-11-23)
- **Controls are being redrawn as hardware on paper**: the maintainer wants "neumorphic components
  like on guitar amps, a mix of neumorphism and skeuomorphism" with real material texture, and
  hated the flat kit look ("generic shapes, too many boxes … bare bones html and css"). Candidate
  designs are side by side at `/dev/hardware/` (dev builds); nothing goes app-wide before they pick
  one. Material textures: `--tex-grain`, `--tex-mottle`, `--tex-brushed`, `--tex-spun`
  (`scripts/textures.sh`). The bullets below describe the shipped look until then.
- **Never rebuild the maintainer's handcrafted work**: the attempt cards (and their scroll
  animation) and the About page. Fix only the bug they name.
- **One bright element per screen**: the attempt card on Practice; elsewhere the page's one moment
  (History's exercise-book index, Insights' teacher's notes, About's collage). Chrome stays quiet.
- **Signature: masking tape** (`.masking-tape`), once per page on its one primary sheet. Never on
  every card, never tinted with the accent.
- **Relief is card stock** (`src/relief.css`, `--relief-*`): crisp lip and short shadow raised, shallow inset
  wells. No soft pillows, no frosted glass, no glows, no hue gradients (paper, ruling, tape and
  highlighter material gradients are fine).
- **Corners by size**: `--radius-tag` 4, `--radius-control` 6, `--radius` 8, `--radius-dialog` 12.
- **Type**: Inter for UI; Source Serif 4 for reading text (prompts, transcripts, prose); JetBrains
  Mono (`.meta`) for figures and meta. Caveat/Courier Prime only inside the attempt card and its
  timeline. Weights 400/500/600. Sizes 12/13/14/15/16/20/24/32. Sentence case everywhere
  (`.section-label`); `.eyebrow` is the attempt card's own printed label only.
- **Copy**: no trailing period on one-line labels, captions, buttons, toasts; no `…` in
  placeholders; no exclamation marks; claims must match the code.
- **Accent budget**: current nav key, selected segment/toggle, the primary Button, record button.
  Links outside the attempt card are ink with a muted underline.

### Colour hierarchy (tokens in `src/app.css`; one meaning per colour)
- **Paper** `--background`: the crumpled-paper page (Paper Shaders texture), quietest layer.
- **Sheet** `--card`: content cards (`.sheet`): opaque card stock, `--sheet-line`
  hairline, `--shadow-sheet`. Never frosted, never a flat `bg-card` box without the hairline.
- **Inset** `--surface-2`: panels inside sheets. Never interactive.
- **Control** `--key` (raised) / `--well` (recessed) / `--control`: paper tones, ink text. Never
  tinted with the accent.
- **Selected / primary** `--primary`: see the accent budget. Exam turns it red (`data-mode`).
- **Semantic** `--error`/`--warn`/`--good` (brick, ochre, moss): status only, never decoration. In
  Exam the error red steps darker so it never equals the accent.
- **Ink** `--foreground` > `--muted-foreground` > `--faint`. Focus ring (`--ring`) is ink.
- Paper grain on a coloured surface: `.paper-grain`; a surface cut from the page itself:
  `.paper-surface`. The texture is soft crumple/wrinkle facets — no heavy grain or dithering.

## Communication
