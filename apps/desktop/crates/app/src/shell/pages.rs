//! Opening a page over the library, and going back.

use super::{
    LONGEST_WAIT, Shell,
    page::{Page, Place},
};
use crate::screens::{
    AccountScreen, AlbumScreen, FilmScreen, NamingRequest, NamingScreen, ScreenEvent, ServerScreen,
    ShowScreen,
};
use gpui_kit::{
    App, Context, Entity, EntityId, EventEmitter, Render, SharedString, Window, prelude::*,
};
use lms_library::Shelf;

impl Shell {
    pub(super) fn open(
        &mut self,
        shelf: Shelf,
        id: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let catalogue = self.sources.catalogue.read(cx);
        let Some(title) = catalogue.shelves().find(shelf, id).cloned() else {
            return;
        };
        let (back_to, sources) = (self.current_name(cx), self.sources.clone());
        let page = match shelf {
            Shelf::Films | Shelf::Videos => {
                let screen = cx.new(|cx| FilmScreen::new(title, back_to, sources, cx));
                self.follow(&screen, window, cx);
                Page::Film(screen)
            }
            Shelf::Shows => {
                let screen = cx.new(|cx| ShowScreen::new(title, back_to, sources, cx));
                self.follow(&screen, window, cx);
                Page::Show(screen)
            }
            Shelf::Music => {
                let screen = cx.new(|cx| AlbumScreen::new(title, back_to, sources, cx));
                self.follow(&screen, window, cx);
                Page::Album(screen)
            }
        };
        self.show_when_ready(page, window, cx);
    }

    pub(super) fn open_naming(
        &mut self,
        request: NamingRequest,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let (back_to, sources) = (self.current_name(cx), self.sources.clone());
        let screen = cx.new(|cx| NamingScreen::new(request, back_to, sources, window, cx));
        self.follow(&screen, window, cx);
        self.show_when_ready(Page::Naming(screen), window, cx);
    }

    /// Opens the pages of the server for its owner, or the person's own page.
    pub(super) fn open_place(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let account = self.sources.session.read(cx).account();
        let Some(is_owner) = account.map(|account| account.me.is_owner()) else {
            return;
        };
        self.close_pages(cx);
        let sources = self.sources.clone();
        self.place = Some(if is_owner {
            let screen = cx.new(|cx| ServerScreen::new(sources, window, cx));
            self.follow(&screen, window, cx);
            Place::Server(screen)
        } else {
            let screen = cx.new(|cx| AccountScreen::new(sources, cx));
            self.follow(&screen, window, cx);
            Place::Account(screen)
        });
        self.page_focus.focus(window, cx);
    }

    pub(super) fn add_folder(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.open_place(window, cx);
        if let Some(Place::Server(server)) = &self.place {
            server.update(cx, |server, cx| server.add_folder(window, cx));
        }
    }

    /// The name of what is shown now, for the way back to it.
    pub(super) fn current_name(&self, cx: &App) -> SharedString {
        match (self.pages.last(), &self.place) {
            (Some(page), _) => page.name(cx),
            (None, Some(place)) => place.name().into(),
            (None, None) => self.shelf.name().into(),
        }
    }

    fn follow<S: Render + EventEmitter<ScreenEvent>>(
        &mut self,
        screen: &Entity<S>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        cx.subscribe_in(screen, window, |this, screen, event, window, cx| {
            this.on_screen_event(screen.entity_id(), event, window, cx);
        })
        .detach();
    }

    fn show_when_ready(&mut self, page: Page, window: &mut Window, cx: &mut Context<Self>) {
        let waiting = cx.spawn_in(window, async move |this, cx| {
            cx.background_executor().timer(LONGEST_WAIT).await;
            this.update_in(cx, Self::show_opened).ok();
        });
        self.opening = Some((page, waiting));
    }

    pub(super) fn show_opened(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some((page, _)) = self.opening.take() else {
            return;
        };
        match &page {
            Page::Naming(naming) => naming.update(cx, |naming, cx| naming.focus(window, cx)),
            _ => self.page_focus.focus(window, cx),
        }
        self.pages.push(page);
        cx.notify();
    }

    pub(super) fn go_back(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.opening = None;
        if self.pages.pop().is_none() {
            self.place = None;
        }
        if self.pages.is_empty() && self.place.is_none() {
            self.browse()
                .update(cx, |browse, cx| browse.focus(window, cx));
        } else {
            self.page_focus.focus(window, cx);
        }
        cx.notify();
    }

    /// Closes one page, wherever it is among the open ones.
    pub(super) fn close_page(
        &mut self,
        screen: EntityId,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.pages.last().is_some_and(|page| page.is(screen)) {
            return self.go_back(window, cx);
        }
        self.pages.retain(|page| !page.is(screen));
    }

    pub(super) fn close_pages(&mut self, cx: &mut Context<Self>) {
        self.pages.clear();
        self.opening = None;
        self.place = None;
        cx.notify();
    }
}
