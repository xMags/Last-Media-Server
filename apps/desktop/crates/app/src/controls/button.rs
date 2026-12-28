use super::key_stop::{KeyStop, key_stop};
use crate::{icons::Icon, theme::Palette};
use gpui_kit::{
    App, ClickEvent, Div, ElementId, FontWeight, IntoElement, RenderOnce, Rgba, Role, SharedString,
    Stateful, Toggled, Window, base::A11yDisabledExt, div, prelude::*, px, svg,
};

const RADIUS: f32 = 6.0;
const LINK_RADIUS: f32 = 3.0;

type OnClick = Box<dyn Fn(&ClickEvent, &mut Window, &mut App)>;

#[derive(IntoElement)]
pub struct Button {
    id: ElementId,
    label: SharedString,
    /// What screen readers say instead of the label.
    spoken: Option<SharedString>,
    icon: Option<Icon>,
    is_main: bool,
    is_large: bool,
    is_removing: bool,
    is_disabled: bool,
    palette: Palette,
    on_click: OnClick,
}

pub fn button(
    label: impl Into<SharedString>,
    palette: Palette,
    on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> Button {
    let label = label.into();
    Button {
        id: ElementId::Name(label.clone()),
        label,
        spoken: None,
        icon: None,
        is_main: false,
        is_large: false,
        is_removing: false,
        is_disabled: false,
        palette,
        on_click: Box::new(on_click),
    }
}

/// The one button of an area that does what the area is for.
pub fn main_button(
    label: impl Into<SharedString>,
    palette: Palette,
    on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> Button {
    Button {
        is_main: true,
        ..button(label, palette, on_click)
    }
}

impl Button {
    pub fn icon(mut self, icon: Icon) -> Self {
        self.icon = Some(icon);
        self
    }

    /// For a button whose label changes, or stands beside others with the same one.
    pub fn id(mut self, id: impl Into<ElementId>) -> Self {
        self.id = id.into();
        self
    }

    /// Says more than the label, for a button that stands in every row.
    pub fn spoken(mut self, name: impl Into<SharedString>) -> Self {
        self.spoken = Some(name.into());
        self
    }

    /// Red, for taking something away.
    pub fn removing(mut self) -> Self {
        self.is_removing = true;
        self
    }

    /// As on film, show and album pages.
    pub fn large(mut self) -> Self {
        self.is_large = true;
        self
    }

    pub fn disabled(mut self, is_disabled: bool) -> Self {
        self.is_disabled = is_disabled;
        self
    }
}

impl RenderOnce for Button {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let palette = self.palette;
        let (height, side) = if self.is_large {
            (40., 18.)
        } else {
            (34., 14.)
        };
        let ink = if self.is_main {
            palette.on_ink
        } else if self.is_removing {
            palette.red
        } else {
            palette.ink
        };

        let control = div()
            .id(self.id)
            .role(Role::Button)
            .aria_label(self.spoken.unwrap_or_else(|| self.label.clone()))
            .h(px(height))
            .px(px(side))
            .flex()
            .flex_none()
            .items_center()
            .justify_center()
            .gap(px(8.))
            .rounded(px(RADIUS))
            .border_1()
            .whitespace_nowrap()
            .text_color(ink)
            .map(|button| {
                if self.is_main {
                    button
                        .bg(palette.ink)
                        .border_color(palette.ink)
                        .font_weight(FontWeight::SEMIBOLD)
                } else {
                    let clear = gpui_kit::transparent_black();
                    button
                        .bg(palette.up2)
                        .border_color(clear)
                        .font_weight(FontWeight::MEDIUM)
                }
            })
            .when(self.is_disabled, |button| button.opacity(0.5))
            .when(!self.is_disabled, |button| {
                button
                    .cursor_pointer()
                    .on_click(self.on_click)
                    .hover(|button| {
                        if self.is_main {
                            button.opacity(0.9)
                        } else {
                            button.border_color(palette.line)
                        }
                    })
            })
            .children(self.icon.map(|icon| {
                svg()
                    .path(icon.path())
                    .flex_none()
                    .w(px(11.))
                    .h(px(12.))
                    .text_color(ink)
            }))
            .child(self.label);
        if self.is_disabled {
            return control.a11y_disabled(true).into_any_element();
        }
        key_stop(control, RADIUS, palette).into_any_element()
    }
}

/// An icon that stays pressed while it is chosen.
pub fn icon_button(
    label: &'static str,
    icon: Icon,
    is_pressed: bool,
    palette: Palette,
    on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> impl IntoElement {
    let ink = if is_pressed {
        palette.ink
    } else {
        palette.ink2
    };
    let button = plain_icon(label, label.into(), icon, ink, palette, on_click)
        .aria_toggled(if is_pressed {
            Toggled::True
        } else {
            Toggled::False
        })
        .when(is_pressed, |button| button.bg(palette.up2));
    key_stop(button, RADIUS, palette)
}

/// What can be done with one row of a table. The label says which row, for screen readers.
pub fn row_button(
    id: &'static str,
    label: impl Into<SharedString>,
    icon: Icon,
    palette: Palette,
    on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> impl IntoElement {
    let button = plain_icon(id, label.into(), icon, palette.ink2, palette, on_click);
    key_stop(button, RADIUS, palette)
}

/// Takes the row it is in away.
pub fn remove_button(
    label: impl Into<SharedString>,
    palette: Palette,
    on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> impl IntoElement {
    let button = plain_icon(
        "remove",
        label.into(),
        Icon::Trash,
        palette.red,
        palette,
        on_click,
    );
    key_stop(button, RADIUS, palette)
}

fn plain_icon(
    id: &'static str,
    label: SharedString,
    icon: Icon,
    ink: Rgba,
    palette: Palette,
    on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> Stateful<Div> {
    div()
        .id(id)
        .role(Role::Button)
        .aria_label(label)
        .size(px(32.))
        .flex()
        .flex_none()
        .items_center()
        .justify_center()
        .rounded(px(RADIUS))
        .cursor_pointer()
        .hover(|button| button.bg(palette.up2))
        .on_click(on_click)
        .child(svg().path(icon.path()).size(px(16.)).text_color(ink))
}

/// Plain text that can be clicked.
pub fn link(
    id: impl Into<ElementId>,
    label: impl Into<SharedString>,
    palette: Palette,
    on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> KeyStop {
    let label = label.into();
    let link = div()
        .id(id)
        .role(Role::Link)
        .aria_label(label.clone())
        .min_w_0()
        .cursor_pointer()
        .rounded(px(LINK_RADIUS))
        .hover(|link| link.underline())
        .on_click(on_click)
        .child(div().truncate().child(label));
    key_stop(link, LINK_RADIUS, palette)
}

/// The way back at the top of a page, named after where it goes.
pub fn back_link(
    name: impl Into<SharedString>,
    palette: Palette,
    on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> impl IntoElement {
    let name = name.into();
    let link = div()
        .id("back")
        .role(Role::Button)
        .aria_label(format!("Back to {name}"))
        .h(px(32.))
        .flex()
        .flex_none()
        .items_center()
        .gap(px(6.))
        .rounded(px(RADIUS))
        .cursor_pointer()
        .group("back")
        .text_color(palette.ink2)
        .hover(|link| link.text_color(palette.ink))
        .on_click(on_click)
        .child(
            svg()
                .path(Icon::Back.path())
                .size(px(14.))
                .text_color(palette.ink2)
                .group_hover("back", |icon| icon.text_color(palette.ink)),
        )
        .child(name);
    key_stop(link, RADIUS, palette)
}
