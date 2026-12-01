// SPDX-License-Identifier: AGPL-3.0-or-later

//! onspot's desktop + web driver on Rune (github.com/anomalyco/rune).
//!
//! The core runs in-process ([`core_host`]); the screens ([`views`]) are plain
//! Rust over Rune and rune-kit, themed with onspot's study-desk tokens
//! ([`theme`]). Every screen has a headless snapshot under `snapshots/` (I6).

#![forbid(unsafe_code)]

pub mod app;
pub mod copy;
pub mod core_host;
pub mod host;
pub mod languages;
pub mod scenes;
pub mod speech;
pub mod theme;
pub mod views;
