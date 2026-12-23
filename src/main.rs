// Release builds on Windows use the GUI subsystem so no console window opens behind the app.
#![cfg_attr(
    all(not(debug_assertions), target_os = "windows"),
    windows_subsystem = "windows"
)]
// On the web the entry point is the `#[wasm_bindgen(start)]` function in `platform::web`.
#![cfg_attr(target_family = "wasm", no_main)]

#[cfg(not(target_family = "wasm"))]
fn main() {
    gpui_cross_platform::platform::desktop::run();
}

// Referencing the library's `#[wasm_bindgen(start)]` function keeps it linked into the
// browser binary; otherwise the linker drops it and the .wasm is empty.
#[cfg(target_family = "wasm")]
pub use gpui_cross_platform::platform::web::start;
