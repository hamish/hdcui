//! Desktop startup (Windows, macOS, Linux).

pub fn run() {
    gpui_platform::application().run(crate::app::launch);
}
