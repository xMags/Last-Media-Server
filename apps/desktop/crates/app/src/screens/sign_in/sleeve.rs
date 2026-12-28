//! The sleeve the forms are printed on, and what lies on it. The same as in `sign-in.css` in
//! `apps/web/public/sign-in`.

use super::film_reel::{Pose, film_reel, shadow};
use crate::{
    controls::{KeyStop, alert, field_box, heading, key_stop, logo, said},
    fonts::{SLEEVE_DISPLAY, SLEEVE_LABEL},
    theme::Palette,
};
use gpui_kit::{
    AnyElement, App, ClickEvent, Div, Entity, FontWeight, IntoElement, Rgba, Role, SharedString,
    Stateful, Window, base::A11yDisabledExt, base::input::InputState, div, prelude::*, px,
    relative, rgb, white,
};
use lms_api::APP_VERSION;

const DECK_WIDTH: f32 = 800.0;
const DECK_PADDING: f32 = 20.0;
const STAGE_SIDE: f32 = 24.0;
const STAGE_PADDING: f32 = 24.0;
const SLEEVE_SIZE: f32 = 500.0;
const SLEEVE_PADDING: f32 = 36.0;
const LOGO_HEIGHT: f32 = 22.0;
const BUTTON_RADIUS: f32 = 6.0;
/// The faint light behind it all.
const GLOW: u32 = 0x2b2344;

/// What the small lines at the top and bottom of the sleeve say.
pub struct Lines {
    /// The server it is about, when one is known.
    pub place: Option<String>,
    pub status: &'static str,
    pub is_busy: bool,
}

/// The whole page: the sleeve in the middle of the window, and the film reel behind it.
pub fn stage(content: Div, lines: Lines, pose: Pose, palette: Palette, window: &Window) -> Div {
    let room = f32::from(window.viewport_size().width) - 2.0 * STAGE_SIDE;
    let deck = div()
        .relative()
        .flex_none()
        .w(px(DECK_WIDTH.min(room)))
        .py(px(DECK_PADDING))
        .child(film_reel(pose, window))
        .child(sleeve(content, lines, pose, palette));
    div()
        .relative()
        .min_h_full()
        .py(px(STAGE_PADDING))
        .flex()
        .items_center()
        .justify_center()
        .child(glow())
        .child(deck)
}

fn sleeve(content: Div, lines: Lines, pose: Pose, palette: Palette) -> Div {
    let upper_edge = div()
        .absolute()
        .top_0()
        .left_0()
        .right_0()
        .h(px(1.))
        .bg(palette.edge);
    div()
        .relative()
        .top(px(pose.sleeve_drop))
        .opacity(pose.sleeve_opacity)
        .w(px(SLEEVE_SIZE))
        .min_h(px(SLEEVE_SIZE))
        .p(px(SLEEVE_PADDING))
        .flex()
        .flex_col()
        .bg(palette.card)
        .shadow(vec![
            shadow(18., 36., 0., 0.35),
            shadow(50., 90., -20., 0.7),
        ])
        .text_size(px(15.))
        .line_height(px(21.))
        .child(upper_edge)
        .child(upper_line(lines.place.clone(), palette))
        .child(wordmark(palette))
        .child(content)
        .child(lower_line(&lines, palette))
}

fn upper_line(place: Option<String>, palette: Palette) -> Div {
    small_line(12., palette)
        .child(logo(LOGO_HEIGHT, [palette.ink; 3]))
        .children(place.map(|place| div().min_w_0().truncate().child(said(place.to_uppercase()))))
}

fn lower_line(lines: &Lines, palette: Palette) -> Div {
    let (status, dot) = if lines.is_busy {
        ("Spinning up", palette.warn)
    } else {
        (lines.status, palette.ink3)
    };
    let status = div()
        .flex()
        .items_center()
        .gap(px(8.))
        .child(div().size(px(7.)).rounded_full().bg(dot))
        .child(said(status.to_uppercase()));
    small_line(11., palette)
        .mt_auto()
        .pt(px(24.))
        .child(status)
        .child(said(format!("VERSION {APP_VERSION}")))
}

fn small_line(size: f32, palette: Palette) -> Div {
    div()
        .flex()
        .items_center()
        .justify_between()
        .gap(px(16.))
        .font_family(SLEEVE_LABEL)
        .text_size(px(size))
        .line_height(px(16.))
        .text_color(palette.ink3)
}

fn wordmark(palette: Palette) -> Div {
    div()
        .mt(px(32.))
        .flex()
        .gap(px(14.))
        .font_family(SLEEVE_DISPLAY)
        .text_size(px(52.))
        .line_height(px(52.))
        .whitespace_nowrap()
        .child("LAST")
        .child(div().text_color(palette.warn).child("MEDIA"))
}

/// A wide, soft patch of light, as round as the window is.
fn glow() -> Div {
    let mut light = shadow(0., 230., 0., 1.);
    light.color = rgb(GLOW).into();
    div().absolute().inset_0().overflow_hidden().child(
        div()
            .absolute()
            .left(relative(0.28))
            .top(relative(0.24))
            .w(relative(0.44))
            .h(relative(0.42))
            .rounded_full()
            .shadow(vec![light]),
    )
}

/// What is printed below the name of the app: what this is about, and what to do.
pub fn page(
    title: impl Into<SharedString>,
    text: impl Into<SharedString>,
    palette: Palette,
) -> Div {
    let title = heading(title, 1)
        .text_size(px(20.))
        .line_height(px(27.))
        .font_weight(FontWeight::SEMIBOLD);
    let titled = div()
        .mt(px(20.))
        .flex()
        .flex_col()
        .gap(px(4.))
        .child(title)
        .child(text_line(text, palette));
    content().child(titled)
}

/// As `page`, where the text says it all and only screen readers are told the title.
pub fn untitled_page(title: &'static str, text: impl Into<SharedString>, palette: Palette) -> Div {
    let title = div()
        .id(title)
        .role(Role::Heading)
        .aria_level(1)
        .aria_label(title)
        .absolute()
        .size(px(1.));
    content()
        .relative()
        .child(title)
        .child(text_line(text, palette).mt(px(14.)))
}

fn content() -> Div {
    div().flex().flex_col()
}

fn text_line(text: impl Into<SharedString>, palette: Palette) -> Div {
    div().text_color(palette.ink2).child(said(text))
}

/// Fields and buttons below the text.
pub fn form() -> Div {
    div().mt(px(26.)).flex().flex_col().gap(px(14.))
}

pub fn field(
    label: &'static str,
    input: &Entity<InputState>,
    palette: Palette,
    window: &Window,
    cx: &mut App,
) -> Div {
    let name = div()
        .text_size(px(13.))
        .line_height(px(17.))
        .text_color(palette.ink2)
        .child(label);
    div()
        .flex()
        .flex_col()
        .gap(px(7.))
        .child(name)
        .child(field_box(label, input, palette, window, cx).h(px(46.)))
}

pub fn problem(text: SharedString, palette: Palette) -> Stateful<Div> {
    alert(text, palette)
        .py(px(10.))
        .px(px(12.))
        .rounded(px(BUTTON_RADIUS))
        .bg(Rgba {
            a: 0.5,
            ..palette.ground
        })
        .text_size(px(13.5))
        .line_height(px(20.))
}

/// What the page is for, across the whole sleeve.
pub fn wide_button(
    label: &'static str,
    is_disabled: bool,
    palette: Palette,
    on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> AnyElement {
    let button = div()
        .id(label)
        .role(Role::Button)
        .aria_label(label)
        .mt(px(6.))
        .h(px(56.))
        .flex()
        .flex_none()
        .items_center()
        .justify_center()
        .rounded(px(BUTTON_RADIUS))
        .bg(palette.ink)
        .text_color(palette.on_ink)
        .text_size(px(16.))
        .font_weight(FontWeight::SEMIBOLD)
        .child(label);
    if is_disabled {
        return button.opacity(0.85).a11y_disabled(true).into_any_element();
    }
    let button = button
        .cursor_pointer()
        .hover(|button| button.bg(white()).shadow(vec![shadow(10., 24., 0., 0.28)]))
        .on_click(on_click);
    key_stop(button, BUTTON_RADIUS, palette).into_any_element()
}

/// Other ways to go on, side by side below the main one.
pub fn other_ways(ways: impl IntoIterator<Item = KeyStop>) -> Div {
    div().flex().justify_center().gap(px(8.)).children(ways)
}

pub fn quiet_button(
    label: &'static str,
    palette: Palette,
    on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> KeyStop {
    let button = div()
        .id(label)
        .role(Role::Button)
        .aria_label(label)
        .h(px(32.))
        .px(px(12.))
        .flex()
        .flex_none()
        .items_center()
        .rounded(px(BUTTON_RADIUS))
        .text_size(px(14.))
        .font_weight(FontWeight::SEMIBOLD)
        .text_color(palette.ink2)
        .cursor_pointer()
        .hover(|button| button.text_color(white()))
        .on_click(on_click)
        .child(label);
    key_stop(button, BUTTON_RADIUS, palette)
}
