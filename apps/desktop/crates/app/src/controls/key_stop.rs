use crate::theme::Palette;
use gpui_kit::{
    App, Div, Element, ElementId, IntoElement, RenderOnce, SharedString, Stateful, StyleRefinement,
    Styled, Window, div, prelude::*, px,
};

const RING_WIDTH: f32 = 2.0;
/// Between a control and the line around it.
const RING_SPACE: f32 = 2.0;

/// Something the Tab key stops at, with a line around it while the keyboard is on it.
#[derive(IntoElement)]
pub struct KeyStop {
    control: Stateful<Div>,
    radius: f32,
    is_ring_inside: bool,
    palette: Palette,
}

/// `radius` is that of the control's own corners.
pub fn key_stop(control: Stateful<Div>, radius: f32, palette: Palette) -> KeyStop {
    KeyStop {
        control,
        radius,
        is_ring_inside: false,
        palette,
    }
}

impl KeyStop {
    /// For something that reaches to the edge of an area which would cut the line off.
    pub fn ring_inside(mut self) -> Self {
        self.is_ring_inside = true;
        self
    }

    /// What a screen reader calls it, where its own words don't say enough.
    pub fn spoken(mut self, name: impl Into<SharedString>) -> Self {
        self.control = self.control.aria_label(name);
        self
    }
}

impl Styled for KeyStop {
    fn style(&mut self) -> &mut StyleRefinement {
        self.control.style()
    }
}

impl RenderOnce for KeyStop {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let id = Element::id(&self.control).unwrap_or(ElementId::Name("key-stop".into()));
        let focus = window.use_keyed_state(id, cx, |_, cx| cx.focus_handle().tab_stop(true));
        let focus = focus.read(cx).clone();
        let has_keyboard = focus.is_focused(window) && window.last_input_was_keyboard();
        let ring = if self.is_ring_inside {
            ring_inside(self.radius, self.palette)
        } else {
            focus_ring(self.radius, self.palette)
        };

        self.control
            .relative()
            .track_focus(&focus)
            .when(has_keyboard, |control| control.child(ring))
    }
}

/// The line around something with this corner radius, for what keeps its own focus.
pub fn focus_ring(radius: f32, palette: Palette) -> Div {
    let distance = RING_SPACE + RING_WIDTH;
    ring_inside(radius + distance, palette).inset(px(-distance))
}

fn ring_inside(radius: f32, palette: Palette) -> Div {
    div()
        .absolute()
        .inset_0()
        .rounded(px(radius))
        .border(px(RING_WIDTH))
        .border_color(palette.ink)
}
