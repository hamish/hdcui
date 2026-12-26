//! Home view: text input, a button, and the text that was entered.

use gpui::{Context, IntoElement, div, prelude::*, px, rgb};

use crate::app::AppView;

pub fn render(app: &AppView, cx: &mut Context<AppView>) -> impl IntoElement {
    let p = app.palette();
    let shown = match app.model.displayed_text.as_deref() {
        None => "Nothing submitted yet.".to_string(),
        Some("") => "(empty)".to_string(),
        Some(text) => format!("You entered: {text}"),
    };

    div()
        .flex()
        .flex_col()
        .gap_3()
        .child("Enter some text, then press the button.")
        .child(div().w(px(420.)).child(app.input.clone()))
        .child(
            div()
                .id("submit")
                .w(px(140.))
                .px_4()
                .py_2()
                .rounded(px(6.))
                .cursor_pointer()
                .bg(rgb(p.accent))
                .text_color(rgb(p.accent_text))
                .hover(|d| d.opacity(0.85))
                .child("Show text")
                .on_click(cx.listener(|this, _, _, cx| this.submit(cx))),
        )
        .child(div().text_xl().child(shown))
}
