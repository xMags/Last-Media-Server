//! What surrounds every page: the title bar, and messages.

use super::Shell;
use crate::{
    controls::{link, search_field},
    theme::{Layout, Palette},
    window::{BAR_HEIGHT, CaptionButtons, Tab, tab},
};
use gpui_kit::{
    AnyElement, App, ClickEvent, Context, IntoElement, Window, WindowControlArea, div, prelude::*,
    px,
};
use lms_library::{SearchText, Shelf};

impl Shell {
    pub(super) fn title_bar(
        &self,
        palette: Palette,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement + use<> {
        let layout = Layout::new(window.viewport_size().width);
        let account = self.sources.session.read(cx).account();
        let is_signed_in = account.is_some();
        // The owner's own settings are among those of the server.
        let name = account.map(|account| match account.me.is_owner() {
            true => "Server".to_owned(),
            false => account.me.name.clone(),
        });
        let tabs = is_signed_in.then(|| self.tabs(layout, palette, cx));
        let search = is_signed_in.then(|| {
            let fills_width = layout.is_narrow;
            search_field(&self.search, fills_width, palette, window, cx).into_any_element()
        });
        let person = name.map(|name| {
            let open = cx.listener(|this, _, window, cx| this.open_place(window, cx));
            tab(name, self.place.is_some(), layout, palette, open)
        });
        let drag = |area: gpui_kit::Div| area.h_full().window_control_area(WindowControlArea::Drag);
        // The first name starts where the page below does.
        let start = layout.side - if layout.is_narrow { 9.0 } else { 12.0 };

        div()
            .h(px(BAR_HEIGHT))
            .w_full()
            .flex_none()
            .flex()
            .items_center()
            .child(drag(div().w(px(start)).flex_none()))
            .children(tabs.into_iter().flatten())
            .child(drag(div().min_w(px(16.)).flex_1()))
            .children(search)
            .child(div().h_full().px(px(8.)).children(person))
            .child(CaptionButtons { palette })
    }

    fn tabs(&self, layout: Layout, palette: Palette, cx: &mut Context<Self>) -> Vec<Tab> {
        let query = SearchText::new(&self.search.read(cx).value());
        let counts = Shelf::ALL.map(|shelf| {
            let shelves = self.sources.catalogue.read(cx).shelves();
            (!query.is_blank()).then(|| shelves.count_matches(shelf, &query).to_string())
        });
        let tabs = Shelf::ALL.into_iter().zip(counts).map(|(shelf, count)| {
            let is_chosen = shelf == self.shelf && self.place.is_none();
            let open = cx.listener(move |this, _, window, cx| this.go_to(shelf, window, cx));
            tab(shelf.name(), is_chosen, layout, palette, open).count(count)
        });
        tabs.collect()
    }

    pub(super) fn away_notice(
        &self,
        palette: Palette,
        cx: &mut Context<Self>,
    ) -> Option<impl IntoElement + use<>> {
        let session = self.sources.session.read(cx);
        if !session.is_away() {
            return None;
        }
        let is_stopped = session.is_server_here() && !session.local_server().is_running();
        let server = match self.sources.catalogue.read(cx).server_name() {
            "" => "the server",
            name => name,
        };
        let text = if is_stopped {
            "The server on this PC is stopped.".to_owned()
        } else {
            format!("Can't reach {server}. Trying again.")
        };
        let start = is_stopped.then(|| {
            let start = cx.listener(|this, _: &ClickEvent, _, cx| {
                let session = this.sources.session.clone();
                session.update(cx, |session, cx| session.run_here(cx));
            });
            link("start-server", "Start it", palette, start)
        });
        Some(
            div()
                .flex_none()
                .h(px(32.))
                .gap(px(8.))
                .flex()
                .items_center()
                .justify_center()
                .bg(palette.up)
                .text_color(palette.warn)
                .child(text)
                .children(start),
        )
    }

    pub(super) fn content(&self, cx: &App) -> AnyElement {
        if !self.is_signed_in(cx) {
            return self.sign_in.clone().into_any_element();
        }
        match (self.pages.last(), &self.place) {
            (Some(page), _) => page.view(),
            (None, Some(place)) => place.view(),
            (None, None) => self.browse().clone().into_any_element(),
        }
    }

    pub(super) fn message_box(&self, palette: Palette) -> Option<impl IntoElement + use<>> {
        let (message, _) = self.message.as_ref()?;
        let text = div()
            .px(px(16.))
            .py(px(10.))
            .rounded(px(8.))
            .bg(palette.solid)
            .border_1()
            .border_color(palette.line)
            .shadow_lg()
            .child(message.clone());
        let place = div()
            .absolute()
            .left_0()
            .right_0()
            .bottom(px(24.))
            .flex()
            .justify_center();
        Some(place.child(text))
    }
}
