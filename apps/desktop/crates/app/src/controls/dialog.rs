use crate::theme::{Palette, TypeScale};
use gpui_kit::{
    AnyElement, App, ClickEvent, FocusHandle, IntoElement, SharedString, Window, base::Dialog,
    black, div, prelude::*, px,
};
use std::rc::Rc;

const WIDTH: f32 = 440.0;
const WIDE: f32 = 560.0;
/// What is left free around a dialog in a small window.
const MARGIN: f32 = 24.0;
const BACKDROP_OPACITY: f32 = 0.55;
/// Between the parts of a dialog.
const DIALOG_GAP: f32 = 16.0;

type Act = Rc<dyn Fn(&ClickEvent, &mut Window, &mut App)>;

/// The frame of a dialog. It lies over the window until its owner stops drawing it.
pub struct DialogBox {
    title: SharedString,
    focus: FocusHandle,
    palette: Palette,
    width: f32,
    problem: Option<SharedString>,
    body: Vec<AnyElement>,
    buttons: Vec<AnyElement>,
    on_close: Act,
    on_submit: Act,
}

/// `on_close` is for Escape and a click beside the dialog, `on_submit` for Enter
/// while neither a button nor a field has the keyboard.
pub fn dialog(
    title: impl Into<SharedString>,
    focus: &FocusHandle,
    palette: Palette,
    on_close: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    on_submit: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> DialogBox {
    DialogBox {
        title: title.into(),
        focus: focus.clone(),
        palette,
        width: WIDTH,
        problem: None,
        body: Vec::new(),
        buttons: Vec::new(),
        on_close: Rc::new(on_close),
        on_submit: Rc::new(on_submit),
    }
}

impl DialogBox {
    pub fn wide(mut self) -> Self {
        self.width = WIDE;
        self
    }

    pub fn child(mut self, part: impl IntoElement) -> Self {
        self.body.push(part.into_any_element());
        self
    }

    pub fn children(mut self, parts: impl IntoIterator<Item = impl IntoElement>) -> Self {
        let parts = parts.into_iter().map(IntoElement::into_any_element);
        self.body.extend(parts);
        self
    }

    pub fn problem(mut self, problem: Option<SharedString>) -> Self {
        self.problem = problem;
        self
    }

    /// At the bottom right, from left to right.
    pub fn button(mut self, button: impl IntoElement) -> Self {
        self.buttons.push(button.into_any_element());
        self
    }

    pub fn finish(self, window: &Window, cx: &mut App) -> Dialog {
        let palette = self.palette;
        let view = window.viewport_size();
        let problem = self
            .problem
            .map(|problem| div().text_color(palette.red).child(problem));
        let body = div()
            .id("dialog-body")
            .flex_1()
            .min_h_0()
            .overflow_y_scroll()
            // Room for focus rings, which the scrolling area would cut off.
            .mx(px(-6.))
            .px(px(6.))
            .py(px(4.))
            .flex()
            .flex_col()
            .gap(px(DIALOG_GAP))
            .children(self.body)
            .children(problem);
        let buttons = div()
            .pt(px(20.))
            .flex()
            .flex_none()
            .justify_end()
            .gap(px(8.))
            .children(self.buttons);

        let popup = div()
            .key_context("DialogBox")
            .occlude()
            .w(px(self.width).min(view.width - px(2.0 * MARGIN)))
            .max_h(view.height - px(2.0 * MARGIN))
            .p(px(24.))
            .flex()
            .flex_col()
            .rounded(px(10.))
            .bg(palette.solid)
            .border_1()
            .border_color(palette.line)
            .shadow_lg()
            .text_body()
            .text_color(palette.ink)
            .child(
                div()
                    .pb(px(12.))
                    .flex_none()
                    .text_heading()
                    .child(self.title.clone()),
            )
            .child(body)
            .child(buttons);

        let (on_close, on_submit) = (self.on_close, self.on_submit);
        let focus = self.focus.clone();
        Dialog::new(cx)
            .focus_handle(self.focus)
            .accessibility_label(self.title)
            .backdrop(div().size_full().bg(black().opacity(BACKDROP_OPACITY)))
            .popup(popup)
            // The owner decides whether it closes, for example not while something is saved.
            .on_cancel(move |event, window, cx| {
                on_close(event, window, cx);
                false
            })
            .on_ok(move |event, window, cx| {
                // Also called when Enter presses a button or is typed in a field, which act on
                // it themselves.
                if focus.is_focused(window) {
                    on_submit(event, window, cx);
                }
                false
            })
    }
}
