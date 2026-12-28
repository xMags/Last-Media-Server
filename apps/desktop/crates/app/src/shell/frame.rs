//! What surrounds every page: the title bar, and messages.

use super::Shell;
use crate::{
    controls::search_field,
    theme::{Layout, Palette},
    window::{BAR_HEIGHT, CaptionButtons, Tab, tab},
};
use gpui_kit::{
    AnyElement, App, Context, IntoElement, Window, WindowControlArea, div, prelude::*, px,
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
        let name = account.map(|account| account.me.name.clone());
        let is_signed_in = name.is_some();
        let tabs = is_signed_in.then(|| self.tabs(layout, palette, cx));
        let search = is_signed_in.then(|| {
            let fills_width = layout.is_narrow;
            search_field(&self.search, fills_width, palette, window, cx).into_any_element()
        });
        let person = name.map(|name| {
            let open = cx.listener(|this, _, _, cx| {
                this.close_pages(cx);
                this.is_on_account = true;
            });
            tab(name, self.is_on_account, layout, palette, open)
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
            let is_chosen = shelf == self.shelf && !self.is_on_account;
            let open = cx.listener(move |this, _, window, cx| this.go_to(shelf, window, cx));
            tab(shelf.name(), is_chosen, layout, palette, open).count(count)
        });
        tabs.collect()
    }

    pub(super) fn away_notice(
        &self,
        palette: Palette,
        cx: &App,
    ) -> Option<impl IntoElement + use<>> {
        if !self.sources.session.read(cx).is_away() {
            return None;
        }
        let server = match self.sources.catalogue.read(cx).server_name() {
            "" => "the server",
            name => name,
        };
        Some(
            div()
                .flex_none()
                .h(px(32.))
                .flex()
                .items_center()
                .justify_center()
                .bg(palette.up)
                .text_color(palette.warn)
                .child(format!("Can't reach {server}. Trying again.")),
        )
    }

    pub(super) fn content(&self, cx: &App) -> AnyElement {
        if !self.is_signed_in(cx) {
            return self.sign_in.clone().into_any_element();
        }
        if self.is_on_account {
            return self.account.clone().into_any_element();
        }
        match self.pages.last() {
            Some(page) => page.view(),
            None => self.browse().clone().into_any_element(),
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
