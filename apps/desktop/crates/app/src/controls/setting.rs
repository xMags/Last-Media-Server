use crate::theme::{Palette, TypeScale};
use gpui_kit::{Div, IntoElement, SharedString, div, prelude::*, px};

const NAME_WIDTH: f32 = 220.0;

/// A row of settings: what it is and a hint at the left, its control at the right. In a narrow
/// window the control moves below.
pub fn setting(
    name: impl Into<SharedString>,
    hint: impl Into<SharedString>,
    palette: Palette,
    control: impl IntoElement,
) -> Div {
    let hint = hint.into();
    div()
        .min_h(px(56.))
        .px(px(16.))
        .py(px(10.))
        .flex()
        .flex_wrap()
        .items_center()
        .gap_x(px(24.))
        .gap_y(px(10.))
        .border_color(palette.line)
        .child(
            div()
                .flex_1()
                .min_w(px(NAME_WIDTH))
                .child(name.into())
                .when(!hint.is_empty(), |text| {
                    text.child(div().text_small().text_color(palette.ink3).child(hint))
                }),
        )
        .child(div().max_w_full().flex_none().child(control))
}

/// A box around rows, with a line between them.
pub fn setting_box(rows: impl IntoIterator<Item = Div>, palette: Palette) -> Div {
    let rows = rows
        .into_iter()
        .enumerate()
        .map(|(index, row)| row.when(index > 0, |row| row.border_t_1()));
    div()
        .border_1()
        .border_color(palette.line)
        .rounded(px(8.))
        .bg(palette.card)
        .children(rows)
}

/// Text at the right of a row that can't be changed.
pub fn setting_value(text: impl Into<SharedString>, palette: Palette) -> Div {
    div().text_color(palette.ink2).child(text.into())
}
