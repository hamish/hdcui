// On the web the entry point is the `#[wasm_bindgen(start)]` function in `platform::web`.
#![cfg_attr(target_family = "wasm", no_main)]

#[cfg(not(target_family = "wasm"))]
fn main() {
    gpui_cross_platform::platform::desktop::run();
}
