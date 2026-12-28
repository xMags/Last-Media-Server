use super::{button::button, field::field_label, spoken::said};
use crate::theme::Palette;
use gpui_kit::{
    App, ClipboardItem, Context, Div, ElementId, IntoElement, RenderOnce, Role, SharedString, Task,
    Window, div, prelude::*, px,
};
use std::time::Duration;

const CODE_FONT: &str = "Cascadia Mono";
const COPIED_TIME: Duration = Duration::from_secs(2);

/// Text to take along, with a button that copies it.
#[derive(IntoElement)]
pub struct CopyField {
    /// What the text is, for screen readers.
    label: &'static str,
    text: SharedString,
    palette: Palette,
}

pub fn copy_field(
    label: &'static str,
    text: impl Into<SharedString>,
    palette: Palette,
) -> CopyField {
    CopyField {
        label,
        text: text.into(),
        palette,
    }
}

/// The same with what it is above it.
pub fn labelled_copy(label: &'static str, text: String, palette: Palette) -> Div {
    div()
        .flex()
        .flex_col()
        .gap(px(6.))
        .child(field_label(said(label), palette))
        .child(copy_field(label, text, palette))
}

impl RenderOnce for CopyField {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            label,
            text,
            palette,
        } = self;
        let lines = text.split('\n').map(|line| {
            // An empty line keeps its height.
            let line = if line.is_empty() { " " } else { line };
            div().child(line.to_owned())
        });
        div()
            .w_full()
            .p(px(8.))
            .pl(px(10.))
            .flex()
            .items_start()
            .gap(px(8.))
            .rounded(px(6.))
            .border_1()
            .border_color(palette.line)
            .bg(palette.up)
            .child(
                div()
                    .id("text")
                    .role(Role::Label)
                    .aria_value(text.clone())
                    .flex_1()
                    .min_w_0()
                    .py(px(4.))
                    .font_family(CODE_FONT)
                    .text_size(px(12.))
                    .children(lines),
            )
            .child(copy_button(label, text, palette))
    }
}

/// Copies `text` and says so for a moment.
fn copy_button(label: &'static str, text: impl Into<SharedString>, palette: Palette) -> CopyButton {
    CopyButton {
        label,
        text: text.into(),
        palette,
    }
}

#[derive(IntoElement)]
struct CopyButton {
    label: &'static str,
    text: SharedString,
    palette: Palette,
}

/// Present while the button says that it copied.
#[derive(Default)]
struct Copied(Option<Task<()>>);

impl Copied {
    fn say(&mut self, cx: &mut Context<Self>) {
        self.0 = Some(cx.spawn(async move |this, cx| {
            cx.background_executor().timer(COPIED_TIME).await;
            this.update(cx, |this, cx| {
                this.0 = None;
                cx.notify();
            })
            .ok();
        }));
        cx.notify();
    }
}

impl RenderOnce for CopyButton {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            label,
            text,
            palette,
        } = self;
        let key = ElementId::Name(text.clone());
        let copied = window.use_keyed_state(key.clone(), cx, |_, _| Copied::default());
        let does = if copied.read(cx).0.is_some() {
            "Copied"
        } else {
            "Copy"
        };
        let copy = move |_: &_, _: &mut Window, cx: &mut App| {
            cx.write_to_clipboard(ClipboardItem::new_string(text.to_string()));
            copied.update(cx, |copied, cx| copied.say(cx));
        };
        // Named after its text, so that saying "Copied" doesn't make it another button.
        button(does, palette, copy)
            .id(key)
            .spoken(format!("{does}: {label}"))
    }
}
