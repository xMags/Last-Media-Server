//! Text for the eye and for screen readers. What an element is given as a plain string is only
//! drawn: use it where a control says its own name.

use crate::theme::Palette;
use gpui_kit::{
    AnyElement, Div, ElementId, Empty, Role, SharedString, Stateful, Text, accesskit::Live, div,
    prelude::*,
};
use std::{panic::Location, sync::Arc};

/// Text that is also read aloud. An empty one leaves nothing for a screen reader to stop at.
#[track_caller]
pub fn said(text: impl Into<SharedString>) -> AnyElement {
    let text = text.into();
    if text.is_empty() {
        return Empty.into_any_element();
    }
    // Two texts of one place in the code are told apart by what they say.
    let place = ElementId::CodeLocation(*Location::caller());
    let id = ElementId::NamedChild(Arc::new(place), text.clone());
    Text::new(id, text).into_any_element()
}

/// The name of a page, with level 1, or of a part of it, with level 2.
pub fn heading(text: impl Into<SharedString>, level: usize) -> Stateful<Div> {
    let text = text.into();
    div()
        .id(ElementId::Name(format!("heading-{text}").into()))
        .role(Role::Heading)
        .aria_level(level)
        .aria_label(text.clone())
        .child(text)
}

/// What went wrong with what the person just did. It is read aloud as soon as it shows.
pub fn alert(text: impl Into<SharedString>, palette: Palette) -> Stateful<Div> {
    announced("alert", Role::Alert, text.into())
        .a11y_synthetic_children(|builder| builder.parent_node().set_live(Live::Assertive))
        .text_color(palette.red)
}

/// Something that happens by itself. It is read aloud once the reader is done with the rest.
pub fn announcement(text: impl Into<SharedString>) -> Stateful<Div> {
    announced("announcement", Role::Status, text.into())
        .a11y_synthetic_children(|builder| builder.parent_node().set_live(Live::Polite))
}

fn announced(id: &'static str, role: Role, text: SharedString) -> Stateful<Div> {
    div().id(id).role(role).aria_label(text.clone()).child(text)
}

/// What a whole row tells, for a row that is one control: the parts that are known.
pub fn spoken_line<'a>(parts: impl IntoIterator<Item = &'a str>) -> String {
    let known: Vec<_> = parts.into_iter().filter(|part| !part.is_empty()).collect();
    known.join(", ")
}
