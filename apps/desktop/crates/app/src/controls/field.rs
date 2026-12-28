use crate::{
    icons::Icon,
    theme::{Palette, TypeScale},
};
use gpui_kit::{
    App, Div, Entity, Focusable, Hsla, IntoElement, Role, SharedString, Window,
    base::input::{Input, InputAccessibility, InputEditorStyle, InputState},
    div,
    prelude::*,
    px, svg,
};

const SELECTION_OPACITY: f32 = 0.22;
const SEARCH_WIDTH: f32 = 240.0;

/// A text field with its name above it.
pub fn field(
    label: impl Into<SharedString>,
    input: &Entity<InputState>,
    palette: Palette,
    window: &Window,
    cx: &mut App,
) -> impl IntoElement {
    let label = label.into();
    let field = field_box(label.clone(), input, palette, window, cx).h(px(36.));
    div()
        .flex()
        .flex_col()
        .gap(px(6.))
        .child(field_label(label, palette))
        .child(field)
}

/// The name above a field, or above another control in a form.
pub fn field_label(text: impl IntoElement, palette: Palette) -> Div {
    div().text_small().text_color(palette.ink2).child(text)
}

/// A text field whose name is somewhere else. Screen readers are told it here.
/// The box of a field. In a row of settings or steps it is lower than in a dialog.
pub fn field_box(
    label: impl Into<SharedString>,
    input: &Entity<InputState>,
    palette: Palette,
    window: &Window,
    cx: &mut App,
) -> Div {
    prepare_input(input, label.into(), palette, palette.ink3.into(), cx);
    let is_focused = input.focus_handle(cx).is_focused(window);
    div()
        .h(px(32.))
        .px(px(if is_focused { 9. } else { 10. }))
        .flex()
        .items_center()
        .rounded(px(6.))
        .bg(palette.up)
        .map(|field| {
            if is_focused {
                field.border_2().border_color(palette.ink)
            } else {
                field.border_1().border_color(palette.line)
            }
        })
        .child(div().flex_1().min_w_0().child(Input::new(input)))
}

pub fn search_field(
    input: &Entity<InputState>,
    fills_width: bool,
    palette: Palette,
    window: &Window,
    cx: &mut App,
) -> impl IntoElement {
    let label = "Search the library".into();
    prepare_input(input, label, palette, palette.ink2.into(), cx);
    let is_focused = input.focus_handle(cx).is_focused(window);
    let ring = if is_focused {
        palette.ink.into()
    } else {
        gpui_kit::transparent_black()
    };
    div()
        .key_context("Search")
        .h(px(32.))
        .px(px(8.))
        .flex()
        .items_center()
        .gap(px(8.))
        .rounded(px(6.))
        .border_2()
        .border_color(ring)
        .bg(palette.up2)
        .map(|field| {
            if fills_width {
                field.flex_1().min_w_0()
            } else {
                field.w(px(SEARCH_WIDTH))
            }
        })
        .child(
            svg()
                .path(Icon::Search.path())
                .flex_none()
                .size(px(15.))
                .text_color(palette.ink2),
        )
        .child(div().flex_1().min_w_0().child(Input::new(input)))
}

/// The field draws and speaks for itself, so it is told the colours of the page it is on and its
/// name.
fn prepare_input(
    input: &Entity<InputState>,
    label: SharedString,
    palette: Palette,
    hint: Hsla,
    cx: &mut App,
) {
    let ink: Hsla = palette.ink.into();
    let style = InputEditorStyle {
        foreground: ink,
        muted_foreground: hint,
        caret: ink,
        selection: ink.opacity(SELECTION_OPACITY),
        ..Default::default()
    };
    input.update(cx, |input, _| {
        let role = if input.presentation().is_masked() {
            Role::PasswordInput
        } else {
            Role::TextInput
        };
        input.set_accessibility(InputAccessibility::new(Some(role)).with_label(Some(label)));
        input.set_editor_style(style);
    });
}
