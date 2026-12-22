//! Root view: toolbar, the active view, and a build-info footer.

use std::borrow::Cow;

use gpui::{
    App, Bounds, Context, Entity, FocusHandle, Focusable, IntoElement, Render, TitlebarOptions,
    Window, WindowBounds, WindowOptions, div, prelude::*, px, rgb, size,
};

use crate::APP_TITLE;
use crate::build_info::BuildInfo;
use crate::model::{AppModel, View};
use crate::text_input::{self, TextInput};
use crate::views::{home, settings};

pub const FONT_FAMILY: &str = "IBM Plex Sans";

/// Colours for the light and dark themes.
#[derive(Clone, Copy)]
pub struct Palette {
    pub bg: u32,
    pub panel: u32,
    pub text: u32,
    pub muted: u32,
    pub accent: u32,
    pub accent_text: u32,
}

impl Palette {
    pub const LIGHT: Self = Self {
        bg: 0xf5f5f5,
        panel: 0xffffff,
        text: 0x171717,
        muted: 0x666666,
        accent: 0x2563eb,
        accent_text: 0xffffff,
    };
    pub const DARK: Self = Self {
        bg: 0x171717,
        panel: 0x262626,
        text: 0xf5f5f5,
        muted: 0xa3a3a3,
        accent: 0x60a5fa,
        accent_text: 0x0a0a0a,
    };
}

pub struct AppView {
    pub model: AppModel,
    pub input: Entity<TextInput>,
    pub build: BuildInfo,
    focus_handle: FocusHandle,
}

impl AppView {
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let input = cx.new(|cx| TextInput::new("Type something...", cx));
        window.focus(&input.focus_handle(cx), cx);
        Self {
            model: AppModel::default(),
            input,
            build: BuildInfo::current(),
            focus_handle: cx.focus_handle(),
        }
    }

    pub fn palette(&self) -> Palette {
        if self.model.dark_mode {
            Palette::DARK
        } else {
            Palette::LIGHT
        }
    }

    pub fn submit(&mut self, cx: &mut Context<Self>) {
        let text = self.input.read(cx).text().to_string();
        self.model.submit(&text);
        cx.notify();
    }

    fn tab(&self, label: &'static str, target: View, cx: &mut Context<Self>) -> impl IntoElement {
        let p = self.palette();
        let active = self.model.view == target;
        div()
            .id(label)
            .px_3()
            .py_1()
            .rounded(px(4.))
            .cursor_pointer()
            .when(active, |d| {
                d.bg(rgb(p.accent)).text_color(rgb(p.accent_text))
            })
            .when(!active, |d| d.hover(|d| d.bg(rgb(p.bg))))
            .child(label)
            .on_click(cx.listener(move |this, _, _, cx| {
                this.model.show(target);
                cx.notify();
            }))
    }
}

impl Focusable for AppView {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus_handle.clone()
    }
}

impl Render for AppView {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let p = self.palette();
        let toolbar = div()
            .flex()
            .flex_row()
            .items_center()
            .gap_2()
            .px_3()
            .py_2()
            .bg(rgb(p.panel))
            .child(
                div()
                    .font_weight(gpui::FontWeight::SEMIBOLD)
                    .mr_4()
                    .child(APP_TITLE),
            )
            .child(self.tab("Home", View::Home, cx))
            .child(self.tab("Settings", View::Settings, cx));

        let body = match self.model.view {
            View::Home => home::render(self, cx).into_any_element(),
            View::Settings => settings::render(self, cx).into_any_element(),
        };

        let footer = div()
            .px_3()
            .py_1()
            .text_sm()
            .text_color(rgb(p.muted))
            .child(format!(
                "v{} \u{b7} commit {}",
                self.build.version, self.build.git_sha
            ));

        div()
            .size_full()
            .flex()
            .flex_col()
            .font_family(FONT_FAMILY)
            .bg(rgb(p.bg))
            .text_color(rgb(p.text))
            .child(toolbar)
            .child(div().flex_1().p_4().child(body))
            .child(footer)
    }
}

/// Shared startup: loads fonts, binds keys, opens the main window.
/// Called from the desktop and web entry points.
pub fn launch(cx: &mut App) {
    // The browser canvas cannot use system fonts, so bundle one for every platform.
    if let Err(error) = cx.text_system().add_fonts(vec![Cow::Borrowed(
        include_bytes!("../assets/fonts/IBMPlexSans-Regular.ttf").as_slice(),
    )]) {
        log::error!("failed to load bundled font: {error:#}");
    }

    text_input::bind_keys(cx);

    let bounds = Bounds::centered(None, size(px(720.), px(480.)), cx);
    let opened = cx.open_window(
        WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(bounds)),
            titlebar: Some(TitlebarOptions {
                title: Some(APP_TITLE.into()),
                ..Default::default()
            }),
            ..Default::default()
        },
        |window, cx| cx.new(|cx| AppView::new(window, cx)),
    );
    opened.detach_and_log_err(cx);
    cx.activate(true);
}
