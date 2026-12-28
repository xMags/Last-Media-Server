use crate::{icons::Icon, theme::Palette};
use gpui_kit::{
    App, Div, ElementId, IntoElement, RenderOnce, Role, SharedString, Stateful, Toggled, Window,
    div, prelude::*, px, svg,
};

type OnToggle = Box<dyn Fn(bool, &mut Window, &mut App)>;

const SWITCH_WIDTH: f32 = 38.0;
const SWITCH_HEIGHT: f32 = 20.0;
const SWITCH_HANDLE: f32 = 14.0;
const CHECKBOX_SIZE: f32 = 18.0;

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

    fn mark(&self) -> Div {
        match self.look {
            Look::Switch => self.switch_mark(),
            Look::Checkbox => self.checkbox_mark(),
        }
    }

    fn switch_mark(&self) -> Div {
        let palette = self.palette;
        let (ground, handle) = if self.is_on {
            (palette.ink, palette.on_ink)
        } else {
            (gpui_kit::transparent_black().into(), palette.ink2)
        };
        div()
            .w(px(SWITCH_WIDTH))
            .h(px(SWITCH_HEIGHT))
            .px(px(2.))
            .flex()
            .flex_none()
            .items_center()
            .rounded_full()
            .border_1()
            .border_color(if self.is_on {
                palette.ink
            } else {
                palette.ink3
            })
            .bg(ground)
            .when(self.is_on, |track| track.justify_end())
            .child(
                div()
                    .size(px(SWITCH_HANDLE))
                    .flex_none()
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
            .rounded(px(4.))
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
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let mark = self.mark();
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
        let role = match look {
            Look::Switch => Role::Switch,
            Look::Checkbox => Role::CheckBox,
        };
        let toggled = if is_on { Toggled::True } else { Toggled::False };

        // The ring is around the mark and its room, so it doesn't move anything when it shows.
        let toggle: Stateful<Div> = div()
            .id(id)
            .role(role)
            .aria_label(label.clone())
            .aria_toggled(toggled)
            .flex()
            .flex_none()
            .items_center()
            .gap(px(8.))
            .p(px(3.))
            .m(px(-5.))
            .rounded(px(7.))
            .border_2()
            .border_color(gpui_kit::transparent_black())
            .child(mark)
            .when(is_label_shown, |toggle| toggle.child(label));
        if is_disabled {
            return toggle.opacity(0.5);
        }
        toggle
            .tab_index(0)
            .cursor_pointer()
            .focus_visible(|toggle| toggle.border_color(palette.ink))
            .on_click(move |_, window, cx| on_toggle(!is_on, window, cx))
    }
}
