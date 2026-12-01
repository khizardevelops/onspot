# R2 SPIKE VERDICT — onspot Rune driver (2026-12-01)

Spike task: prove a desktop window, web render, and packaging on one screen
before committing to the R3+ port (`desktop+web-rune-ui/onspot-rune-ui-master-plan.md` §6 R2).

## What was proven

1. **Rune builds and renders headlessly.** The hello screen in
   `driver/src/main.rs` compiles the pre-release framework (pinned rev
   `71add23e500d76f4fc62802b5b8203ed111c6c03`), runs its `Runtime` unit test, and
   renders a 640×400 PNG headlessly:
   `cargo run -p onspot-rune-driver -- --snap driver/snapshots/hello.png --scene on`.
   The snapshot is committed under `driver/snapshots/` (I6).
2. **The downstream pin recipe works.** Rune does not inherit `[patch.crates-io]`
   from a dependency, so this workspace replicates Rune's list at the same rev
   (9 entries, including `accesskit_unix`). `check_rune_pins.py` (copied in)
   passes: "Rune pins agree".
3. **It builds as an isolated workspace.** See the decision note in `Cargo.toml`.

## Gaps and decision points (for the maintainer)

| # | Finding | Decision needed |
|---|---|---|
| D1 | Rune requires the **2024 edition** and a toolchain well past onspot's MSRV (1.77.2). It is isolated in `drivers/rune/` (own Cargo.lock, own `rust-toolchain.toml`) so the shared workspace and the core keep MSRV 1.77.2 and stay green (I1/I2). | Keep it isolated (recommended). |
| D2 | This environment is **Linux-only**. The macOS + Windows window/installer proof, and the wasm32/WebGPU browser proof, are not run here. | A maintainer or CI runner on macOS/Windows/WebGPU must verify those before R3. |
| D3 | Packaging (installer per OS) is unproven here (Linux AppImage/deb could be adapted; macOS DMG / Windows NSIS need those hosts). | Pick the packaging toolchain per the plan (R2 task 3) and prove it on each OS. |
| D4 | The snapshot CI diff needs a runner that can re-render the driver. This is a nested workspace with a newer toolchain than the shared CI. | Decide whether CI gets a dedicated Rune job or snapshots are maintainer-checked locally for now. |
| D5 | Element-tree (`--tree`) capture is available but the tree dump wasn't committed in the spike; PNG is the primary I6 artifact. | **Done in R3:** `snapshots.sh` writes a PNG and a tree per scene; `--check` compares the trees. |

## Go / no-go

The framework is **viable** (proven: builds, renders headlessly, pin recipe works,
isolated workspace keeps the core untouched). This is a **provisional go for R3** on
desktop work, **pending** the D2/D3 packaging + web proof before desktop releases
switch over. No core crate changed and no shared CI workflow changed in this spike.

## Core purity

Nothing under `crates/` was touched. The Rune driver will depend only on
`onspot-bridge` + the `onspot-ports` traits it implements (I2), reached by path
dependency from this isolated workspace.