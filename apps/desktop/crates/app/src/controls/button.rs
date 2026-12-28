use crate::{icons::Icon, theme::Palette};
use gpui_kit::{
    App, ClickEvent, Div, ElementId, FontWeight, IntoElement, RenderOnce, Rgba, Role, SharedString,
    Stateful, Window, div, prelude::*, px, svg,
};

type OnClick = Box<dyn Fn(&ClickEvent, &mut Window, &mut App)>;

#[derive(IntoElement)]
pub struct Button {
    id: ElementId,
    label: SharedString,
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

        div()
            .id(self.id)
            .role(Role::Button)
            .aria_label(self.label.clone())
            .h(px(height))
            .px(px(side))
            .flex()
            .flex_none()
            .items_center()
            .justify_center()
            .gap(px(8.))
            .rounded(px(6.))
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
            .focus_visible(|button| button.border_color(palette.ink))
            .when(self.is_disabled, |button| button.opacity(0.5))
            .when(!self.is_disabled, |button| {
                button
                    .tab_index(0)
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
            .child(self.label)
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
    plain_icon(label, icon, ink, palette, on_click)
        .when(is_pressed, |button| button.bg(palette.up2))
}

/// What can be done with one row of a table.
pub fn row_button(
    label: &'static str,
    icon: Icon,
    palette: Palette,
    on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> impl IntoElement {
    plain_icon(label, icon, palette.ink2, palette, on_click)
}

/// Takes the row it is in away.
pub fn remove_button(
    label: &'static str,
    palette: Palette,
    on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> impl IntoElement {
    plain_icon(label, Icon::Trash, palette.red, palette, on_click)
}

fn plain_icon(
    label: &'static str,
    icon: Icon,
    ink: Rgba,
    palette: Palette,
    on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> Stateful<Div> {
    div()
        .id(label)
        .role(Role::Button)
        .aria_label(label)
        .tab_index(0)
        .size(px(32.))
        .flex()
        .flex_none()
        .items_center()
        .justify_center()
        .rounded(px(6.))
        .border_2()
        .border_color(gpui_kit::transparent_black())
        .cursor_pointer()
        .hover(|button| button.bg(palette.up2))
        .focus_visible(|button| button.border_color(palette.ink))
        .on_click(on_click)
        .child(svg().path(icon.path()).size(px(16.)).text_color(ink))
}

/// Plain text that can be clicked.
pub fn link(
    id: impl Into<ElementId>,
    label: impl Into<SharedString>,
    palette: Palette,
    on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> impl IntoElement + Styled {
    div()
        .id(id)
        .role(Role::Link)
        .tab_index(0)
        .cursor_pointer()
        .rounded(px(3.))
        .hover(|link| link.underline())
        .focus_visible(|link| link.bg(palette.up2).underline())
        .on_click(on_click)
        .child(label.into())
}

/// The way back at the top of a page, named after where it goes.
pub fn back_link(
    name: impl Into<SharedString>,
    palette: Palette,
    on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> impl IntoElement {
    let name = name.into();
    div()
        .id("back")
        .role(Role::Button)
        .aria_label(format!("Back to {name}"))
        .tab_index(0)
        .h(px(32.))
        .flex()
        .flex_none()
        .items_center()
        .gap(px(6.))
        .rounded(px(6.))
        .cursor_pointer()
        .group("back")
        .text_color(palette.ink2)
        .hover(|link| link.text_color(palette.ink))
        .focus_visible(|link| link.bg(palette.up2))
        .on_click(on_click)
        .child(
            svg()
                .path(Icon::Back.path())
                .size(px(14.))
                .text_color(palette.ink2)
                .group_hover("back", |icon| icon.text_color(palette.ink)),
        )
        .child(name)
}
