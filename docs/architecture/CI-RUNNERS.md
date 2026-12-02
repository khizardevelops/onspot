# CI runners: the hybrid setup

The workflows default to **GitHub-hosted runners**. Read-only Linux CI can move to
[Blacksmith](https://www.blacksmith.sh) by setting one repository variable; nothing else changes.
The macOS, release, signing and deploy jobs stay on GitHub-hosted runners.

## What moves, and why

| Workflow | Runner | Why |
|---|---|---|
| `architecture.yml` (all three jobs) | `CI_LINUX_RUNNER` | read-only Rust/TypeScript gates; the main per-PR cost |
| `language-links.yml` | `CI_LINUX_RUNNER` | read-only link check |
| `language-report.yml` | GitHub | it commits a regenerated dashboard with the token |
| `pages.yml`, `cloudflare.yml` | GitHub | deployment credentials |
| `android.yml` | GitHub | Android signing secrets |
| `release.yml` | GitHub | release token and signing; Linux needs the 22.04 glibc floor |
| `rune-desktop.yml` | GitHub | macOS/Windows have no free Blacksmith path; Linux runs where the 22.04 image is trusted |

`rune-desktop.yml` can be moved later through its matrix variables (see below) once the Linux and
Windows Blacksmith images have passed a release-shaped run.

## Enable Blacksmith (no card)

1. Install the Blacksmith GitHub App on the `khizardevelops/onspot` repository and wait for a
   runner to appear under **Settings → Actions → Runners**.
2. Set the variable:

   ```sh
   bun run ci:runners enable
   ```

   Or set it by hand with `gh variable set CI_LINUX_RUNNER --body blacksmith-4vcpu-ubuntu-2404`.
   `bun run ci:runners status` lists the variables and any runners GitHub reports;
   `bun run ci:runners disable` returns everything to GitHub-hosted.

3. Re-run **Architecture**. To go back, delete the variable:

   ```sh
   gh variable delete CI_LINUX_RUNNER
   ```

The free tier is **3,000 x64 2-vCPU minutes a month**. An 8-vCPU job consumes four times as many
minutes as the same job on 2 vCPU; the 4-vCPU image above is the compromise for a Rust build.
Blacksmith says no card is needed to start. The allowance is monthly, not unlimited: when it is
gone, expect jobs to wait until it resets unless a payment method is added.

Do not move `release.yml` or `android.yml`: they hold the release token, the Android keystore
password and the signing key. Keep those on GitHub-hosted runners unless you have reviewed giving
that access to a third-party runner.

## Optional: Rune preview on Blacksmith

`rune-desktop.yml` reads its runner labels from variables, so the package matrix can be moved
without a code change:

| Variable | Default | Blacksmith value |
|---|---|---|
| `CI_LINUX_PACKAGE_RUNNER` | `ubuntu-22.04` | `blacksmith-4vcpu-ubuntu-2204` (deprecated image) |
| `CI_LINUX_ARM_PACKAGE_RUNNER` | `ubuntu-22.04-arm` | `blacksmith-4vcpu-ubuntu-2204-arm` |
| `CI_WINDOWS_RUNNER` | `windows-latest` | `blacksmith-4vcpu-windows-2025` (public beta) |
| `CI_MACOS_RUNNER` | `macos-latest` | keep GitHub (free minutes drain 20x on macOS) |
| `CI_MACOS_INTEL_RUNNER` | `macos-15-intel` | keep GitHub (Blacksmith has no Intel macOS) |

Set only the ones you are testing. A job whose variable is empty keeps its GitHub default.
