use super::{key_stop::focus_ring, setting::CONTROL_WIDTH};
use crate::{icons::Icon, theme::Palette};
use gpui_kit::{
    Anchor, Bounds, Context, EventEmitter, FocusHandle, IntoElement, KeyDownEvent, Pixels, Render,
    Role, ScrollHandle, SharedString, Window, anchored, canvas, deferred, div, point, prelude::*,
    px, svg,
};
use std::{cell::Cell, rc::Rc};

/// Where the keys go while a list is open.
pub const MENU_KEYS: &str = "MenuList";

const RADIUS: f32 = 6.0;
const ROW_HEIGHT: f32 = 32.0;
/// A longer list is scrolled.
const MOST_ROWS_SHOWN: usize = 10;
/// Above dialogs, which a menu can be part of.
const LAYER: usize = 1_000_000;

/// A button that opens a short list of choices, of which one is taken.
pub struct Menu {
    label: &'static str,
    /// Looks like a field, as in forms.
    is_field: bool,
    choices: Vec<SharedString>,
    chosen: usize,
    /// The choice the keyboard is on, while the list is open.
    open_at: Option<usize>,
    palette: Palette,
    focus: FocusHandle,
    /// Has the keyboard while the list is open. The list is drawn apart from the button, and a
    /// screen reader only follows the arrow keys inside what has the keyboard.
    list_focus: FocusHandle,
    rows: ScrollHandle,
    bounds: Rc<Cell<Bounds<Pixels>>>,
}

/// The position of the choice that was taken.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Chosen(pub usize);

impl EventEmitter<Chosen> for Menu {}

impl Menu {
    pub fn new(
        label: &'static str,
        choices: impl IntoIterator<Item = impl Into<SharedString>>,
        chosen: usize,
        cx: &mut Context<Self>,
    ) -> Self {
        Self {
            label,
            is_field: false,
            choices: choices.into_iter().map(Into::into).collect(),
            chosen,
            open_at: None,
            palette: Palette::dark(),
            focus: cx.focus_handle().tab_stop(true),
            list_focus: cx.focus_handle(),
            rows: ScrollHandle::new(),
            bounds: Rc::default(),
        }
    }

    /// Gives it a border and the width of the other controls in forms.
    pub fn in_form(mut self) -> Self {
        self.is_field = true;
        self
    }

    /// What the page it is on shows. Called while that page is drawn.
    pub fn show(&mut self, chosen: usize, palette: Palette) {
        self.chosen = chosen;
        self.palette = palette;
    }

    fn open(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.open_at = Some(self.chosen);
        self.list_focus.focus(window, cx);
        self.show_row();
        cx.notify();
    }

    fn close(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.open_at = None;
        if self.list_focus.is_focused(window) {
            self.focus.focus(window, cx);
        }
        cx.notify();
    }

    fn choose(&mut self, index: usize, window: &mut Window, cx: &mut Context<Self>) {
        self.close(window, cx);
        cx.emit(Chosen(index));
    }

    fn key_down(&mut self, event: &KeyDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        let last = self.choices.len() - 1;
        match (event.keystroke.key.as_str(), self.open_at) {
            ("enter" | "space", Some(index)) => self.choose(index, window, cx),
            ("enter" | "space" | "down" | "up", None) => self.open(window, cx),
            ("down", Some(index)) => self.open_at = Some((index + 1).min(last)),
            ("up", Some(index)) => self.open_at = Some(index.saturating_sub(1)),
            ("home", Some(_)) => self.open_at = Some(0),
            ("end", Some(_)) => self.open_at = Some(last),
            ("escape" | "tab", Some(_)) => self.close(window, cx),
            (letter, Some(index)) => self.go_to_letter(letter, index),
            _ => return,
        }
        self.show_row();
        cx.stop_propagation();
        cx.notify();
    }

    fn show_row(&self) {
        if let Some(index) = self.open_at {
            self.rows.scroll_to_item(index);
        }
    }

    /// Goes to the next choice that starts with what was typed.
    fn go_to_letter(&mut self, letter: &str, index: usize) {
        let count = self.choices.len();
        let mut later = (1..=count).map(|step| (index + step) % count);
        let found = later.find(|&at| self.choices[at].to_lowercase().starts_with(letter));
        self.open_at = found.or(self.open_at);
    }

    fn list(&self, open_at: usize, cx: &mut Context<Self>) -> impl IntoElement {
        let palette = self.palette;
        let rows = self.choices.iter().enumerate().map(|(index, name)| {
            let tick = svg()
                .path(Icon::Check.path())
                .size(px(14.))
                .text_color(palette.ink);
            div()
                .id(index)
                .role(Role::ListBoxOption)
                .aria_label(name.clone())
                .aria_selected(index == self.chosen)
                // The keyboard stays on the list while the arrow keys go through its rows.
                .when(index == open_at, |row| row.aria_active_descendant())
                .h(px(ROW_HEIGHT))
                .flex_none()
                .pl(px(10.))
                .pr(px(16.))
                .flex()
                .items_center()
                .gap(px(8.))
                .rounded(px(5.))
                .cursor_pointer()
                .whitespace_nowrap()
                .when(index == open_at, |row| row.bg(palette.up2))
                .hover(|row| row.bg(palette.up2))
                .on_click(cx.listener(move |this, _, window, cx| {
                    this.choose(index, window, cx);
                }))
                .child(
                    div()
                        .size(px(14.))
                        .when(index == self.chosen, |place| place.child(tick)),
                )
                .child(name.clone())
        });

        div()
            .id("choices")
            .role(Role::ListBox)
            .aria_label(self.label)
            .key_context(MENU_KEYS)
            .track_focus(&self.list_focus)
            .on_key_down(cx.listener(Self::key_down))
            .occlude()
            .min_w(self.bounds.get().size.width)
            .max_h(px(ROW_HEIGHT * MOST_ROWS_SHOWN as f32))
            .flex()
            .flex_col()
            .overflow_y_scroll()
            .track_scroll(&self.rows)
            .p(px(4.))
            .rounded(px(8.))
            .bg(palette.solid)
            .border_1()
            .border_color(palette.line)
            .shadow_lg()
            .text_color(palette.ink)
            .on_mouse_down_out(cx.listener(|this, _, window, cx| this.close(window, cx)))
            .children(rows)
    }
}

impl Render for Menu {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let palette = self.palette;
        let measured = self.bounds.clone();
        let is_focused = self.focus.is_focused(window) || self.list_focus.is_focused(window);
        let has_keyboard = is_focused && window.last_input_was_keyboard();
        let list = self.open_at.map(|open_at| {
            let place = anchored()
                .attach(self.bounds.get(), Anchor::BottomRight)
                .anchor(Anchor::TopRight)
                .offset(point(px(0.), px(4.)))
                .snap_to_window_with_margin(px(8.));
            deferred(place.child(self.list(open_at, cx))).with_priority(LAYER)
        });

        div()
            .id(self.label)
            .role(Role::Button)
            .aria_label(format!("{}: {}", self.label, self.choices[self.chosen]))
            .aria_expanded(self.open_at.is_some())
            .track_focus(&self.focus)
            .on_key_down(cx.listener(Self::key_down))
            .relative()
            .h(px(32.))
            .px(px(10.))
            .flex()
            .flex_none()
            .items_center()
            .gap(px(8.))
            .rounded(px(RADIUS))
            .cursor_pointer()
            .text_color(palette.ink2)
            .when(self.is_field, |menu| {
                menu.w(px(CONTROL_WIDTH))
                    .justify_between()
                    .border_1()
                    .border_color(palette.line)
                    .bg(palette.up)
                    .text_color(palette.ink)
            })
            .when(self.open_at.is_some(), |menu| menu.bg(palette.up2))
            .hover(|menu| menu.bg(palette.up2))
            .on_click(cx.listener(|this, _, window, cx| match this.open_at {
                Some(_) => this.close(window, cx),
                None => this.open(window, cx),
            }))
            .child(self.choices[self.chosen].clone())
            .child(
                svg()
                    .path(Icon::Down.path())
                    .size(px(10.))
                    .text_color(palette.ink3),
            )
            .child(
                canvas(move |bounds, _, _| measured.set(bounds), |_, _, _, _| {})
                    .absolute()
                    .inset_0(),
            )
            .when(has_keyboard, |menu| menu.child(focus_ring(RADIUS, palette)))
            .children(list)
    }
}
