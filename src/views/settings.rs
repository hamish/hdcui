//! Settings view: theme toggle and build information.

use gpui::{Context, IntoElement, div, prelude::*, px, rgb};

use crate::app::AppView;

pub fn render(app: &AppView, cx: &mut Context<AppView>) -> impl IntoElement {
    let p = app.palette();
    let theme_label = if app.model.dark_mode {
        "Theme: dark (click for light)"
    } else {
        "Theme: light (click for dark)"
    };

    let rows = app.build.rows().into_iter().map(|(label, value)| {
        div()
            .flex()
            .flex_row()
            .gap_3()
            .child(div().w(px(80.)).text_color(rgb(p.muted)).child(label))
            .child(value)
    });

    div()
        .flex()
        .flex_col()
        .gap_4()
        .child(
            div()
                .id("toggle-theme")
                .w(px(260.))
                .px_4()
                .py_2()
                .rounded(px(6.))
                .cursor_pointer()
                .bg(rgb(p.panel))
                .hover(|d| d.opacity(0.85))
                .child(theme_label)
                .on_click(cx.listener(|this, _, _, cx| {
                    this.model.toggle_dark_mode();
                    cx.notify();
                })),
        )
        .child(div().text_xl().child("Build information"))
        .child(div().flex().flex_col().gap_1().children(rows))
}
