//! What surrounds every page: the title bar, and messages.

use super::Shell;
use crate::{
    controls::{announcement, logo, search_field},
    theme::{Layout, Palette, logo_colours},
    window::{BAR_HEIGHT, CaptionButtons, Tab, tab},
};
use gpui_kit::{
    AnyElement, App, Context, IntoElement, Role, Window, WindowControlArea, div, prelude::*, px,
};
use lms_library::{SearchText, Shelf};

const LOGO_HEIGHT: f32 = 20.0;
/// Between the logo and the first tab, which has a space of its own around its name.
const LOGO_GAP: f32 = 8.0;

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
        let tabs = is_signed_in.then(|| {
            div()
                .id("library-tabs")
                .role(Role::TabList)
                .aria_label("Library")
                .h_full()
                .flex()
                .children(self.tabs(layout, palette, cx))
        });
        let search = is_signed_in.then(|| {
            let fills_width = layout.is_narrow;
            search_field(&self.search, fills_width, palette, window, cx).into_any_element()
        });
        let person = name.map(|name| {
            let open = cx.listener(|this, _, window, cx| this.open_place(window, cx));
            tab(name, self.place.is_some(), layout, palette, open)
        });
        let drag = |area: gpui_kit::Div| area.h_full().window_control_area(WindowControlArea::Drag);
        // The pages before the library show it on their sleeve.
        let mark = is_signed_in.then(|| logo(LOGO_HEIGHT, logo_colours()));

        div()
            .h(px(BAR_HEIGHT))
            .w_full()
            .flex_none()
            .flex()
            .items_center()
            // The logo starts where the page below does.
            .child(
                drag(div().flex().items_center().flex_none())
                    .pl(px(layout.side))
                    .pr(px(LOGO_GAP))
                    .children(mark),
            )
            .children(tabs)
            .child(drag(div().min_w(px(16.)).flex_1()))
            .children(search)
            .child(
                div()
                    .id("own-tab")
                    .role(Role::TabList)
                    .aria_label("Server and account")
                    .h_full()
                    .px(px(8.))
                    .children(person),
            )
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

    pub(super) fn content(&self, cx: &App) -> AnyElement {
        if !self.is_signed_in(cx) {
            return self.sign_in.clone().into_any_element();
        }
        let view = match (self.pages.last(), &self.place) {
            (Some(page), _) => page.view(),
            (None, Some(place)) => place.view(),
            (None, None) => return self.browse().clone().into_any_element(),
        };
        div()
            .id("page")
            .role(Role::Main)
            .aria_label(self.current_name(cx))
            .track_focus(&self.page_focus)
            .size_full()
            .child(view)
            .into_any_element()
    }

    pub(super) fn message_box(&self, palette: Palette) -> Option<impl IntoElement + use<>> {
        let (message, _) = self.message.as_ref()?;
        let text = announcement(message.clone())
            .px(px(16.))
            .py(px(10.))
            .rounded(px(8.))
            .bg(palette.solid)
            .border_1()
            .border_color(palette.line)
            .shadow_lg();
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
