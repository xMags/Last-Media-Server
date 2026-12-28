use crate::{icons::Icon, theme::Palette};
use gpui_kit::{
    Anchor, Bounds, Context, EventEmitter, FocusHandle, IntoElement, KeyDownEvent, Pixels, Render,
    Role, SharedString, Window, anchored, canvas, deferred, div, point, prelude::*, px, svg,
};
use std::{cell::Cell, rc::Rc};

/// A button that opens a short list of choices, of which one is taken.
pub struct Menu {
    label: &'static str,
    choices: Vec<SharedString>,
    chosen: usize,
    /// The choice the keyboard is on, while the list is open.
    open_at: Option<usize>,
    palette: Palette,
    focus: FocusHandle,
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
            choices: choices.into_iter().map(Into::into).collect(),
            chosen,
            open_at: None,
            palette: Palette::dark(),
            focus: cx.focus_handle().tab_stop(true),
            bounds: Rc::default(),
        }
    }

    /// What the page it is on shows. Called while that page is drawn.
    pub fn show(&mut self, chosen: usize, palette: Palette) {
        self.chosen = chosen;
        self.palette = palette;
    }

    fn set_open(&mut self, is_open: bool, cx: &mut Context<Self>) {
        self.open_at = is_open.then_some(self.chosen);
        cx.notify();
    }

    fn choose(&mut self, index: usize, cx: &mut Context<Self>) {
        self.set_open(false, cx);
        cx.emit(Chosen(index));
    }

    fn key_down(&mut self, event: &KeyDownEvent, _: &mut Window, cx: &mut Context<Self>) {
        let last = self.choices.len() - 1;
        match (event.keystroke.key.as_str(), self.open_at) {
            ("enter" | "space", Some(index)) => self.choose(index, cx),
            ("enter" | "space" | "down" | "up", None) => self.set_open(true, cx),
            ("down", Some(index)) => self.open_at = Some((index + 1).min(last)),
            ("up", Some(index)) => self.open_at = Some(index.saturating_sub(1)),
            ("home", Some(_)) => self.open_at = Some(0),
            ("end", Some(_)) => self.open_at = Some(last),
            ("escape" | "tab", Some(_)) => self.set_open(false, cx),
            (_, Some(_)) => {}
            _ => return,
        }
        cx.stop_propagation();
        cx.notify();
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
                .role(Role::MenuItem)
                .aria_label(name.clone())
                .h(px(32.))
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
                .on_click(cx.listener(move |this, _, _, cx| this.choose(index, cx)))
                .child(
                    div()
                        .size(px(14.))
                        .when(index == self.chosen, |place| place.child(tick)),
                )
                .child(name.clone())
        });

        div()
            .id("choices")
            .occlude()
            .min_w(self.bounds.get().size.width)
            .p(px(4.))
            .rounded(px(8.))
            .bg(palette.solid)
            .border_1()
            .border_color(palette.line)
            .shadow_lg()
            .text_color(palette.ink)
            .on_mouse_down_out(cx.listener(|this, _, _, cx| this.set_open(false, cx)))
            .children(rows)
    }
}

impl Render for Menu {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let palette = self.palette;
        let measured = self.bounds.clone();
        let list = self.open_at.map(|open_at| {
            let place = anchored()
                .attach(self.bounds.get(), Anchor::BottomRight)
                .anchor(Anchor::TopRight)
                .offset(point(px(0.), px(4.)))
                .snap_to_window_with_margin(px(8.));
            deferred(place.child(self.list(open_at, cx))).with_priority(1)
        });

        div()
            .id(self.label)
            .role(Role::Button)
            .aria_label(format!("{}: {}", self.label, self.choices[self.chosen]))
            .track_focus(&self.focus)
            .on_key_down(cx.listener(Self::key_down))
            .relative()
            .h(px(32.))
            .px(px(8.))
            .flex()
            .flex_none()
            .items_center()
            .gap(px(8.))
            .rounded(px(6.))
            .border_2()
            .border_color(gpui_kit::transparent_black())
            .cursor_pointer()
            .text_color(palette.ink2)
            .when(self.open_at.is_some(), |menu| menu.bg(palette.up2))
            .hover(|menu| menu.bg(palette.up2))
            .focus_visible(|menu| menu.border_color(palette.ink))
            .on_click(cx.listener(|this, _, _, cx| {
                let is_open = this.open_at.is_some();
                this.set_open(!is_open, cx);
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
            .children(list)
    }
}
