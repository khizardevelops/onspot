// SPDX-License-Identifier: AGPL-3.0-or-later

//! onspot's desktop + web driver on Rune (github.com/anomalyco/rune).
//!
//! The core runs in-process ([`core_host`]); the screens ([`views`]) are plain
//! Rust over Rune and rune-kit, themed with onspot's study-desk tokens
//! ([`theme`]). Every screen has a headless snapshot under `snapshots/` (I6).

#![forbid(unsafe_code)]

pub mod app;
pub mod copy;
pub mod data;
pub mod desk;
pub mod device;
pub mod languages;
pub mod model;
pub mod practice_config;
#[cfg_attr(target_arch = "wasm32", allow(dead_code))]
pub mod reads;
pub mod scenes;
pub mod theme;
pub mod views;

#[cfg(not(target_arch = "wasm32"))]
pub mod core_host;
#[cfg(not(target_arch = "wasm32"))]
pub mod host;
#[cfg(not(target_arch = "wasm32"))]
pub mod speech;

#[cfg(target_arch = "wasm32")]
mod web;
