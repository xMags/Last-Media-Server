use super::spoken::said;
use crate::{
    icons::Icon,
    theme::{Palette, TypeScale},
};
use gpui_kit::{Div, IntoElement, SharedString, Stateful, Svg, div, prelude::*, px, svg};

/// Fields, menus and choice bars at the right of a row are all this wide.
pub const CONTROL_WIDTH: f32 = 280.0;
const NAME_WIDTH: f32 = 220.0;
const ICON_SIZE: f32 = 18.0;
const FACT_NAME_WIDTH: f32 = 160.0;

/// A row of settings: an icon, what it is and a hint at the left, its control at the right. In a
/// narrow window the control moves below.
///
/// It has an id, or a screen reader would miss a value that another row shows too.
pub fn setting(
    icon: Icon,
    name: impl Into<SharedString>,
    hint: impl Into<SharedString>,
    palette: Palette,
    control: impl IntoElement,
) -> Stateful<Div> {
    let hint = hint.into();
    let hint = (!hint.is_empty()).then(|| said(hint));
    setting_with_notes(icon, name, hint, palette, control)
}

/// A row of settings with more than words below its name, such as a link.
pub fn setting_with_notes(
    icon: Icon,
    name: impl Into<SharedString>,
    notes: impl IntoIterator<Item = impl IntoElement>,
    palette: Palette,
    control: impl IntoElement,
) -> Stateful<Div> {
    let name = name.into();
    let notes = div().text_small().text_color(palette.ink3).children(notes);
    let words = div()
        .flex_1()
        .min_w_0()
        .child(said(name.clone()))
        .child(notes);
    div()
        .id(name)
        .min_h(px(56.))
        .px(px(16.))
        .py(px(10.))
        .flex()
        .flex_wrap()
        .items_center()
        .gap_x(px(24.))
        .gap_y(px(10.))
        .child(
            div()
                .flex_1()
                .min_w(px(NAME_WIDTH))
                .flex()
                .items_center()
                .gap(px(14.))
                .child(setting_icon(icon, palette))
                .child(words),
        )
        .child(div().max_w_full().flex_none().child(control))
}

/// The name beside it says what it means, so nothing of it is read aloud.
fn setting_icon(icon: Icon, palette: Palette) -> Svg {
    svg()
        .path(icon.path())
        .size(px(ICON_SIZE))
        .flex_none()
        .text_color(palette.ink3)
}

/// A box around rows, with a line between them.
pub fn setting_box(
    rows: impl IntoIterator<Item = impl Styled + IntoElement>,
    palette: Palette,
) -> Div {
    let rows = rows
        .into_iter()
        .enumerate()
        .map(|(index, row)| match index {
            0 => row.into_any_element(),
            _ => row
                .border_t_1()
                .border_color(palette.line)
                .into_any_element(),
        });
    div()
        .border_1()
        .border_color(palette.line)
        .rounded(px(8.))
        .bg(palette.card)
        .children(rows)
}

/// A row that only tells something: its name in a column of its own, and the text beside it.
pub fn fact(name: &'static str, text: impl Into<SharedString>, palette: Palette) -> Stateful<Div> {
    div()
        .id(name)
        .px(px(16.))
        .py(px(12.))
        .flex()
        .gap(px(24.))
        .child(
            div()
                .w(px(FACT_NAME_WIDTH))
                .flex_none()
                .text_color(palette.ink2)
                .child(said(name)),
        )
        .child(div().flex_1().min_w_0().child(said(text)))
}

/// Text at the right of a row that can't be changed.
pub fn setting_value(text: impl Into<SharedString>, palette: Palette) -> Div {
    div().text_color(palette.ink).child(said(text))
}
