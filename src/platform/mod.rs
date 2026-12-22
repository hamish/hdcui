//! Platform-specific startup. Everything else in the crate is shared.

#[cfg(not(target_family = "wasm"))]
pub mod desktop;
#[cfg(target_family = "wasm")]
pub mod web;
