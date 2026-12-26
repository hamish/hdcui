//! Browser startup (wasm32-unknown-unknown, single-threaded, stable Rust).

use wasm_bindgen::prelude::*;

#[wasm_bindgen(start)]
pub fn start() {
    gpui_platform::web_init();
    gpui_platform::single_threaded_web().run(|cx| {
        crate::app::launch(cx);
        // Remove the "Starting..." placeholder from index.html once GPUI is up.
        if let Some(status) = web_sys::window()
            .and_then(|w| w.document())
            .and_then(|d| d.get_element_by_id("status"))
        {
            status.remove();
        }
    });
}
