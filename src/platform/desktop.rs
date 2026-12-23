//! Desktop startup (Windows, macOS, Linux).

pub fn run() {
    // Log warnings and errors by default; set RUST_LOG=info (or debug) for more detail.
    env_logger::Builder::from_env(env_logger::Env::default().default_filter_or("warn")).init();
    log::info!("starting {}", crate::APP_TITLE);
    gpui_platform::application().run(crate::app::launch);
}
