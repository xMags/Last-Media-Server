//! Opening a page over the library, and going back.

use super::{LONGEST_WAIT, Shell, page::Page};
use crate::screens::{
    AlbumScreen, FilmScreen, NamingRequest, NamingScreen, ScreenEvent, ShowScreen,
};
use gpui_kit::{App, Context, Entity, EventEmitter, Render, SharedString, Window, prelude::*};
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
            Shelf::Films => {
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

    /// The name of what is shown now, for the way back to it.
    fn current_name(&self, cx: &App) -> SharedString {
        match self.pages.last() {
            Some(page) => page.name(cx),
            None => self.shelf.name().into(),
        }
    }

    fn follow<S: Render + EventEmitter<ScreenEvent>>(
        &mut self,
        screen: &Entity<S>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        cx.subscribe_in(screen, window, |this, _, event, window, cx| {
            this.on_screen_event(event, window, cx);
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
            _ => self.focus.focus(window, cx),
        }
        self.pages.push(page);
        cx.notify();
    }

    pub(super) fn go_back(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.opening = None;
        if self.is_on_account {
            self.is_on_account = false;
        } else {
            self.pages.pop();
        }
        if self.pages.is_empty() {
            self.browse()
                .update(cx, |browse, cx| browse.focus(window, cx));
        } else {
            self.focus.focus(window, cx);
        }
        cx.notify();
    }

    pub(super) fn close_pages(&mut self, cx: &mut Context<Self>) {
        self.pages.clear();
        self.opening = None;
        self.is_on_account = false;
        cx.notify();
    }
}
