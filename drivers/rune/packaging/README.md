# Rune desktop installers

Packaging for the Rune driver (`drivers/rune/driver`). The toolchain is the OS's
own, chosen in R2 so the release needs no extra packaging service:

| OS | Artifact | Tools |
|---|---|---|
| Linux | `onspot-rune_<version>_<arch>.deb`, `onspot-rune_<version>_<arch>.AppImage` | `dpkg-deb`; `appimagetool` (optional) |
| macOS | `onspot-rune_<version>_<arch>.dmg` | `hdiutil`, `codesign` (ad-hoc) |
| Windows | `onspot-rune_<version>_x86_64.zip`, and `...-setup.exe` when NSIS is present | PowerShell `Compress-Archive`; `makensis` (optional) |

The name carries `onspot-rune` so a preview build and the current Svelte
installers can sit on one release without overwriting each other. The app id
and config folder remain `app.onspot.desktop`, so both drivers read the same
`onspot.db`.

## What is staged

Both desktop entries are native binaries, so the installers carry the binary
plus sherpa-onnx's shared libraries, which `build.rs` places beside it in
`target/<profile>/` for the loader's `$ORIGIN` rpath:

- Linux: `onspot-rune`, `libsherpa-onnx-c-*.so`, `libonnxruntime.so`
- macOS: `onspot-rune`, `libsherpa-onnx-c-*.dylib`, `libonnxruntime.dylib`
- Windows: `onspot-rune.exe` and the DLLs beside it

The model files are not bundled; the app downloads them to its data folder as
the Svelte driver does.

## Running

From this directory, after the release build (each script runs it if missing):

```bash
bash linux/package.sh          # writes dist/linux/*
bash macos/package.sh          # writes dist/macos/*; macOS only
powershell windows/package.ps1 # writes dist/windows/*; Windows only
```

`linux/package.sh` builds the `.deb` wherever `dpkg-deb` exists and the
AppImage only when `appimagetool` is on `PATH` (or `APPIMAGETOOL` names it), so
a Linux host without the AppImage tooling still produces one installer.
The workflow downloads `appimagetool` into the runner's cache.

## Checking

`packaging/smoke-test.sh` at the repository root starts an unpacked app with
throwaway XDG folders and waits for `<config>/app.onspot.desktop/onspot.db`,
which the app only creates after its first frame. Run it on the unpacked
`.deb` before uploading:

```bash
dpkg-deb -x dist/linux/onspot-rune_*.deb /tmp/onspot-rune-deb
packaging/smoke-test.sh /tmp/onspot-rune-deb/usr/bin/onspot-rune
```

The macOS zip/dmg and Windows zip are checked for the binary and its libraries
by the packaging scripts; a real window check needs those OSes (D2).
