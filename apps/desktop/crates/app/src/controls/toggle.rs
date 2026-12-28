use super::key_stop::key_stop;
use crate::{icons::Icon, theme::Palette};
use gpui_kit::{
    App, Div, ElementId, IntoElement, RenderOnce, Role, SharedString, Toggled, Window,
    base::A11yDisabledExt, div, prelude::*, px, svg,
};
use std::time::{Duration, Instant};

type OnToggle = Box<dyn Fn(bool, &mut Window, &mut App)>;

const SWITCH_WIDTH: f32 = 38.0;
const SWITCH_HEIGHT: f32 = 20.0;
const SWITCH_HANDLE: f32 = 12.0;
/// Between the handle and the end of its track, which includes the track's line.
const SWITCH_INSET: f32 = 4.0;
const SWITCH_TIME: Duration = Duration::from_millis(120);
const CHECKBOX_SIZE: f32 = 18.0;
const CHECKBOX_RADIUS: f32 = 4.0;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Look {
    Switch,
    Checkbox,
}

/// Something that is on or off.
#[derive(IntoElement)]
pub struct Toggle {
    id: ElementId,
    /// What it is for, for screen readers. A checkbox can show it beside itself.
    label: SharedString,
    is_label_shown: bool,
    look: Look,
    is_on: bool,
    is_disabled: bool,
    palette: Palette,
    on_toggle: OnToggle,
}

pub fn switch(
    label: impl Into<SharedString>,
    is_on: bool,
    palette: Palette,
    on_toggle: impl Fn(bool, &mut Window, &mut App) + 'static,
) -> Toggle {
    let label = label.into();
    Toggle {
        id: ElementId::Name(label.clone()),
        label,
        is_label_shown: false,
        look: Look::Switch,
        is_on,
        is_disabled: false,
        palette,
        on_toggle: Box::new(on_toggle),
    }
}

pub fn checkbox(
    label: impl Into<SharedString>,
    is_on: bool,
    palette: Palette,
    on_toggle: impl Fn(bool, &mut Window, &mut App) + 'static,
) -> Toggle {
    Toggle {
        look: Look::Checkbox,
        ..switch(label, is_on, palette, on_toggle)
    }
}

impl Toggle {
    pub fn disabled(mut self, is_disabled: bool) -> Self {
        self.is_disabled = is_disabled;
        self
    }

    pub fn with_label(mut self) -> Self {
        self.is_label_shown = true;
        self
    }

    fn mark(&self, window: &mut Window, cx: &mut App) -> Div {
        match self.look {
            Look::Switch => self.switch_mark(handle_place(&self.id, self.is_on, window, cx)),
            Look::Checkbox => self.checkbox_mark(),
        }
    }

    /// `place` is where the handle is, from 0 for off to 1 for on.
    fn switch_mark(&self, place: f32) -> Div {
        let palette = self.palette;
        let way = SWITCH_WIDTH - SWITCH_HANDLE - 2.0 * SWITCH_INSET;
        let (ground, handle) = if self.is_on {
            (palette.ink, palette.on_ink)
        } else {
            (gpui_kit::transparent_black().into(), palette.ink2)
        };
        div()
            .w(px(SWITCH_WIDTH))
            .h(px(SWITCH_HEIGHT))
            .relative()
            .flex_none()
            .rounded_full()
            .border_1()
            .border_color(if self.is_on {
                palette.ink
            } else {
                palette.ink3
            })
            .bg(ground)
            .child(
                div()
                    .absolute()
                    .top(px(SWITCH_INSET - 1.0))
                    .left(px(SWITCH_INSET - 1.0 + way * place))
                    .size(px(SWITCH_HANDLE))
                    .rounded_full()
                    .bg(handle),
            )
    }

    fn checkbox_mark(&self) -> Div {
        let palette = self.palette;
        let tick = svg()
            .path(Icon::Check.path())
            .size(px(12.))
            .text_color(palette.on_ink);
        div()
            .size(px(CHECKBOX_SIZE))
            .flex()
            .flex_none()
            .items_center()
            .justify_center()
            .rounded(px(CHECKBOX_RADIUS))
            .border_1()
            .map(|mark| {
                if self.is_on {
                    mark.bg(palette.ink).border_color(palette.ink).child(tick)
                } else {
                    mark.border_color(palette.ink3)
                }
            })
    }
}

impl RenderOnce for Toggle {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let mark = self.mark(window, cx);
        let Self {
            id,
            label,
            is_label_shown,
            look,
            is_on,
            is_disabled,
            palette,
            on_toggle,
        } = self;
        let (role, radius) = match look {
            Look::Switch => (Role::Switch, SWITCH_HEIGHT / 2.0),
            Look::Checkbox => (Role::CheckBox, CHECKBOX_RADIUS),
        };
        let toggled = if is_on { Toggled::True } else { Toggled::False };

        let toggle = div()
            .id(id)
            .role(role)
            .aria_label(label.clone())
            .aria_toggled(toggled)
            .flex()
            .flex_none()
            .items_center()
            .gap(px(8.))
            .child(mark)
            .when(is_label_shown, |toggle| toggle.child(label));
        if is_disabled {
            return toggle.opacity(0.5).a11y_disabled(true).into_any_element();
        }
        let toggle = toggle
            .cursor_pointer()
            .on_click(move |_, window, cx| on_toggle(!is_on, window, cx));
        key_stop(toggle, radius, palette).into_any_element()
    }
}

/// How a switch stands, and since when it goes there.
struct SwitchMotion {
    is_on: bool,
    began: Option<Instant>,
}

/// Where the handle of a switch is, from 0 to 1. It moves only after the switch was turned.
fn handle_place(id: &ElementId, is_on: bool, window: &mut Window, cx: &mut App) -> f32 {
    let motion = window.use_keyed_state(id.clone(), cx, |_, _| SwitchMotion { is_on, began: None });
    let began = motion.update(cx, |motion, _| {
        if motion.is_on != is_on {
            *motion = SwitchMotion {
                is_on,
                began: Some(Instant::now()),
            };
        }
        motion.began
    });
    let end = if is_on { 1.0 } else { 0.0 };
    let gone = began.map_or(1.0, |began| {
        began.elapsed().as_secs_f32() / SWITCH_TIME.as_secs_f32()
    });
    if gone >= 1.0 || cx.reduce_motion() {
        return end;
    }
    window.request_animation_frame();
    let start = 1.0 - end;
    start + (end - start) * gone
}
