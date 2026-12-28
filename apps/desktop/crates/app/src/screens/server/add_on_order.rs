//! The handle an add-on is moved with in the list. Add-ons are asked from top to bottom.

use crate::{
    icons::Icon,
    theme::{Palette, TypeScale},
};
use gpui_kit::{
    App, Context, IntoElement, KeyDownEvent, Render, Role, SharedString, Window, div, prelude::*,
    px, svg,
};
use lms_api::ServiceKind;

/// An add-on on its way to another place. It stays among those of its kind.
#[derive(Clone)]
pub struct DraggedAddOn {
    pub id: String,
    pub kind: ServiceKind,
    name: SharedString,
    palette: Palette,
}

impl DraggedAddOn {
    pub fn new(id: &str, kind: ServiceKind, name: &str, palette: Palette) -> Self {
        Self {
            id: id.to_owned(),
            kind,
            name: name.to_owned().into(),
            palette,
        }
    }
}

/// What is drawn at the pointer meanwhile.
impl Render for DraggedAddOn {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div()
            .px(px(12.))
            .py(px(8.))
            .rounded(px(6.))
            .bg(self.palette.solid)
            .border_1()
            .border_color(self.palette.line)
            .shadow_md()
            .text_body()
            .text_color(self.palette.ink)
            .child(self.name.clone())
    }
}

/// `on_step` is for the arrow keys: one place up with -1, one down with 1.
pub fn grip(
    add_on: DraggedAddOn,
    on_step: impl Fn(isize, &mut Window, &mut App) + 'static,
) -> impl IntoElement {
    let palette = add_on.palette;
    let label = format!("Move {} with the up and down arrow keys", add_on.name);
    let on_key = move |event: &KeyDownEvent, window: &mut Window, cx: &mut App| {
        let step = match event.keystroke.key.as_str() {
            "up" => -1,
            "down" => 1,
            _ => return,
        };
        cx.stop_propagation();
        on_step(step, window, cx);
    };
    div()
        .id("grip")
        .role(Role::Button)
        .aria_label(label)
        .tab_index(0)
        .size(px(28.))
        .flex()
        .flex_none()
        .items_center()
        .justify_center()
        .rounded(px(6.))
        .border_2()
        .border_color(gpui_kit::transparent_black())
        .cursor_grab()
        .hover(|grip| grip.bg(palette.up2))
        .focus_visible(|grip| grip.border_color(palette.ink))
        .on_key_down(on_key)
        .on_drag(add_on, |add_on, _, _, cx| cx.new(|_| add_on.clone()))
        .child(
            svg()
                .path(Icon::Grip.path())
                .size(px(16.))
                .text_color(palette.ink3),
        )
}

/// The ids of a list after one of them moved, or `None` when nothing changes.
pub fn moved_to(ids: &[String], id: &str, place: usize) -> Option<Vec<String>> {
    let from = ids.iter().position(|other| other == id)?;
    let to = place.min(ids.len() - 1);
    if from == to {
        return None;
    }
    let mut moved = ids.to_vec();
    let id = moved.remove(from);
    moved.insert(to, id);
    Some(moved)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn moves_one_among_the_others() {
        let ids = ["a", "b", "c"].map(String::from);
        let moved = |id, place| moved_to(&ids, id, place).map(|ids| ids.concat());

        assert_eq!(moved("a", 2).as_deref(), Some("bca"));
        assert_eq!(moved("c", 0).as_deref(), Some("cab"));
        assert_eq!(moved("a", 9).as_deref(), Some("bca"));
        assert_eq!(moved("b", 1), None);
        assert_eq!(moved("gone", 1), None);
    }
}
