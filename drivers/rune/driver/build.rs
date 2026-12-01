// SPDX-License-Identifier: AGPL-3.0-or-later

//! Lets every binary of this crate find sherpa-onnx's shared libraries.
//!
//! sherpa-onnx-sys copies `libsherpa-onnx-c-api` and `libonnxruntime` beside
//! the binaries (`target/<profile>/` and its `examples/`), but its own rpath
//! flag does not reach a dependent crate's link. The app, its examples and
//! its tests (one folder down, in `deps/`) look beside themselves and one
//! folder up. Windows finds DLLs beside the `.exe` without help.

fn main() {
    let target_os = std::env::var("CARGO_CFG_TARGET_OS").unwrap_or_default();
    let origin = match target_os.as_str() {
        "linux" | "android" => "$ORIGIN",
        "macos" | "ios" => "@loader_path",
        _ => return,
    };
    println!("cargo:rustc-link-arg=-Wl,-rpath,{origin}");
    println!("cargo:rustc-link-arg=-Wl,-rpath,{origin}/..");
}
