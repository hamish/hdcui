//! Platform-independent application state. No GPUI types, so it is unit-testable.

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum View {
    #[default]
    Home,
    Settings,
}

#[derive(Debug, Default)]
pub struct AppModel {
    pub view: View,
    /// Text shown after the button was pressed; `None` until then.
    pub displayed_text: Option<String>,
    pub dark_mode: bool,
}

impl AppModel {
    pub fn show(&mut self, view: View) {
        self.view = view;
    }

    pub fn toggle_dark_mode(&mut self) {
        self.dark_mode = !self.dark_mode;
    }

    /// Records the entered text as the displayed text.
    pub fn submit(&mut self, entered: &str) {
        self.displayed_text = Some(entered.trim().to_string());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn starts_on_home_with_nothing_displayed() {
        let m = AppModel::default();
        assert_eq!(m.view, View::Home);
        assert_eq!(m.displayed_text, None);
    }

    #[test]
    fn switches_views() {
        let mut m = AppModel::default();
        m.show(View::Settings);
        assert_eq!(m.view, View::Settings);
        m.show(View::Home);
        assert_eq!(m.view, View::Home);
    }

    #[test]
    fn submit_trims_and_stores_text() {
        let mut m = AppModel::default();
        m.submit("  hello  ");
        assert_eq!(m.displayed_text.as_deref(), Some("hello"));
    }

    #[test]
    fn submit_keeps_empty_so_display_can_clear() {
        let mut m = AppModel::default();
        m.submit("x");
        m.submit("");
        assert_eq!(m.displayed_text.as_deref(), Some(""));
    }

    #[test]
    fn toggles_dark_mode() {
        let mut m = AppModel::default();
        m.toggle_dark_mode();
        assert!(m.dark_mode);
        m.toggle_dark_mode();
        assert!(!m.dark_mode);
    }
}
