mod frame;
mod page;

use crate::{
    players::PlayRequest,
    preferences::Preferences,
    screens::{
        AccountScreen, AlbumScreen, Browse, FilmScreen, ScreenEvent, ShowScreen, SignInScreen,
        Sources,
    },
    state::{Catalogue, Pictures, Session, SessionEvent},
    theme::{Palette, TypeScale},
    window::remember_place,
};
use gpui_kit::{
    App, Context, Entity, FocusHandle, Focusable, IntoElement, KeyBinding, KeyDownEvent,
    MouseButton, NavigationDirection, Render, SharedString, Subscription, Task, Window, actions,
    base::input::{InputEvent, InputState},
    div,
    prelude::*,
};
use lms_library::Shelf;
use page::Page;
use std::{path::Path, time::Duration};

/// How long a page may take to be ready before it is shown without its details.
const LONGEST_WAIT: Duration = Duration::from_millis(120);
/// How often the server is asked for new titles while the window is in use.
const REFRESH_INTERVAL: Duration = Duration::from_secs(30);
const MESSAGE_TIME: Duration = Duration::from_secs(3);

actions!(
    shell,
    [
        GoBack,
        Cancel,
        StartSearch,
        GoToResults,
        ShowFilms,
        ShowShows,
        ShowMusic
    ]
);

/// Everything inside the window: the title bar, and below it the library, a page over it, or
/// signing in.
pub struct Shell {
    sources: Sources,
    search: Entity<InputState>,
    sign_in: Entity<SignInScreen>,
    account: Entity<AccountScreen>,
    films: Entity<Browse>,
    shows: Entity<Browse>,
    music: Entity<Browse>,
    shelf: Shelf,
    is_on_account: bool,
    /// Pages opened from the library, the newest last. Each keeps its own place.
    pages: Vec<Page>,
    /// A page that is waiting for its details, so that it appears complete.
    opening: Option<(Page, Task<()>)>,
    message: Option<(SharedString, Task<()>)>,
    /// The player asked last, until Windows has started it.
    starting: Task<()>,
    focus: FocusHandle,
    _refreshing: Task<()>,
    _subscriptions: Vec<Subscription>,
}

pub fn bind_keys(cx: &mut App) {
    let everywhere = Some("Shell");
    cx.bind_keys([
        KeyBinding::new("escape", Cancel, everywhere),
        KeyBinding::new("alt-left", GoBack, everywhere),
        KeyBinding::new("ctrl-f", StartSearch, everywhere),
        KeyBinding::new("ctrl-f", StartSearch, Some("Input")),
        KeyBinding::new("ctrl-1", ShowFilms, everywhere),
        KeyBinding::new("ctrl-2", ShowShows, everywhere),
        KeyBinding::new("ctrl-3", ShowMusic, everywhere),
        KeyBinding::new("down", GoToResults, Some("Search > Input")),
    ]);
}

impl Shell {
    pub fn new(
        preferences: Entity<Preferences>,
        data_folder: &Path,
        profile: Option<&str>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let remembered = preferences.clone();
        let pc_name = std::env::var("COMPUTERNAME").unwrap_or_default();
        let session = cx.new(|cx| Session::new(remembered, profile, pc_name, cx));
        let catalogue = cx.new(|cx| Catalogue::new(session.clone(), cx));
        let pictures =
            cx.new(|cx| Pictures::new(data_folder.join("pictures"), session.clone(), cx));
        let sources = Sources {
            session,
            catalogue,
            pictures,
            preferences,
        };

        let search = cx.new(|cx| InputState::new(window, cx).placeholder("Search"));
        let browse = |shelf, window: &mut Window, cx: &mut Context<Self>| {
            let (sources, search) = (sources.clone(), search.clone());
            cx.new(|cx| Browse::new(shelf, sources, search, window, cx))
        };
        let films = browse(Shelf::Films, window, cx);
        let shows = browse(Shelf::Shows, window, cx);
        let music = browse(Shelf::Music, window, cx);

        let subscriptions =
            Self::subscribe(&sources, &search, [&films, &shows, &music], window, cx);
        let Sources {
            session,
            catalogue,
            preferences,
            ..
        } = sources.clone();
        let (person, remembered) = (session.clone(), preferences.clone());
        let mut shell = Self {
            sign_in: cx.new(|cx| SignInScreen::new(person, &remembered, window, cx)),
            account: cx.new(|cx| AccountScreen::new(session, catalogue, preferences, cx)),
            sources,
            search,
            films,
            shows,
            music,
            shelf: Shelf::Films,
            is_on_account: false,
            pages: Vec::new(),
            opening: None,
            message: None,
            starting: Task::ready(()),
            focus: cx.focus_handle(),
            _refreshing: Self::keep_refreshing(window, cx),
            _subscriptions: subscriptions,
        };
        shell.apply_theme(window, cx);
        shell
    }

    fn subscribe(
        sources: &Sources,
        search: &Entity<InputState>,
        shelves: [&Entity<Browse>; 3],
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Vec<Subscription> {
        let mut subscriptions = vec![
            cx.observe(&sources.session, |_, _, cx| cx.notify()),
            cx.observe(&sources.catalogue, |_, _, cx| cx.notify()),
            // A page's colour comes with its picture.
            cx.observe(&sources.pictures, |_, _, cx| cx.notify()),
            cx.observe_in(&sources.preferences, window, |this, _, window, cx| {
                this.apply_theme(window, cx);
            }),
            cx.subscribe_in(&sources.session, window, Self::on_session),
            cx.subscribe_in(search, window, |this, _, event, _, cx| {
                if matches!(event, InputEvent::Change) {
                    this.close_pages(cx);
                }
            }),
            cx.observe_window_appearance(window, Self::apply_theme),
            cx.observe_window_activation(window, Self::refresh_if_active),
            cx.observe_window_bounds(window, |this, window, cx| {
                remember_place(&this.sources.preferences, window, cx);
                cx.notify();
            }),
        ];
        for browse in shelves {
            subscriptions.push(
                cx.subscribe_in(browse, window, |this, _, event, window, cx| {
                    this.on_screen_event(event, window, cx);
                }),
            );
        }
        subscriptions
    }

    /// Shows what a scan finds without the person having to ask for it.
    fn keep_refreshing(window: &mut Window, cx: &mut Context<Self>) -> Task<()> {
        cx.spawn_in(window, async move |this, cx| {
            loop {
                cx.background_executor().timer(REFRESH_INTERVAL).await;
                if this.update_in(cx, Self::refresh_if_active).is_err() {
                    return;
                }
            }
        })
    }

    fn refresh_if_active(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if window.is_window_active() {
            self.sources
                .catalogue
                .update(cx, |catalogue, cx| catalogue.refresh(cx));
        }
    }

    fn on_session(
        &mut self,
        _: &Entity<Session>,
        event: &SessionEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        match event {
            SessionEvent::SignedIn => self.browse().update(cx, |b, cx| b.focus(window, cx)),
            SessionEvent::SignedOut => {
                self.pages.clear();
                self.opening = None;
                self.is_on_account = false;
                self.shelf = Shelf::Films;
                self.search
                    .update(cx, |search, cx| search.set_value("", window, cx));
            }
            SessionEvent::Returned => {}
        }
        cx.notify();
    }

    fn on_screen_event(
        &mut self,
        event: &ScreenEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        match event {
            ScreenEvent::Open { shelf, id } => self.open(*shelf, id, window, cx),
            ScreenEvent::Play(request) => self.play(request, cx),
            ScreenEvent::Ready => self.show_opened(window, cx),
            ScreenEvent::Back => self.go_back(window, cx),
        }
    }

    fn browse(&self) -> &Entity<Browse> {
        match self.shelf {
            Shelf::Films => &self.films,
            Shelf::Shows => &self.shows,
            Shelf::Music => &self.music,
        }
    }

    fn apply_theme(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let choice = self.sources.preferences.read(cx).get().theme;
        Palette::apply(choice, window.appearance(), cx);
        cx.refresh_windows();
    }

    fn open(&mut self, shelf: Shelf, id: &str, window: &mut Window, cx: &mut Context<Self>) {
        let catalogue = self.sources.catalogue.read(cx);
        let Some(title) = catalogue.shelves().find(shelf, id).cloned() else {
            return;
        };
        let back_to = match self.pages.last() {
            Some(page) => page.name(cx),
            None => self.shelf.name().into(),
        };
        let sources = self.sources.clone();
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
        let waiting = cx.spawn_in(window, async move |this, cx| {
            cx.background_executor().timer(LONGEST_WAIT).await;
            this.update_in(cx, Self::show_opened).ok();
        });
        self.opening = Some((page, waiting));
    }

    fn follow<S: Render + gpui_kit::EventEmitter<ScreenEvent>>(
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

    fn show_opened(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some((page, _)) = self.opening.take() else {
            return;
        };
        self.pages.push(page);
        self.focus.focus(window, cx);
        cx.notify();
    }

    fn go_back(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.opening = None;
        if self.is_on_account {
            self.is_on_account = false;
        } else {
            self.pages.pop();
        }
        if self.pages.is_empty() {
            self.browse()
                .update(cx, |browse, cx| browse.focus(window, cx));
        }
        cx.notify();
    }

    fn close_pages(&mut self, cx: &mut Context<Self>) {
        self.pages.clear();
        self.opening = None;
        self.is_on_account = false;
        cx.notify();
    }

    fn go_to(&mut self, shelf: Shelf, window: &mut Window, cx: &mut Context<Self>) {
        if !self.is_signed_in(cx) {
            return;
        }
        self.shelf = shelf;
        self.close_pages(cx);
        self.browse()
            .update(cx, |browse, cx| browse.focus(window, cx));
    }

    /// Closes the page, or clears the search when there is none.
    fn cancel(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let has_page = self.is_on_account || !self.pages.is_empty() || self.opening.is_some();
        if has_page {
            return self.go_back(window, cx);
        }
        self.search
            .update(cx, |search, cx| search.set_value("", window, cx));
        self.browse()
            .update(cx, |browse, cx| browse.focus(window, cx));
        cx.notify();
    }

    fn start_search(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.is_signed_in(cx) {
            self.search
                .update(cx, |search, cx| search.focus(window, cx));
        }
    }

    /// Any letter or number starts a search, wherever the keyboard is.
    fn key_down(&mut self, event: &KeyDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        let key = &event.keystroke;
        let has_modifier = key.modifiers.control || key.modifiers.alt || key.modifiers.platform;
        let is_typing = self.search.focus_handle(cx).is_focused(window);
        if has_modifier || is_typing || !self.is_signed_in(cx) {
            return;
        }
        let Some(typed) = key.key_char.as_deref() else {
            return;
        };
        if typed == "/" {
            self.start_search(window, cx);
        } else if typed.chars().all(char::is_alphanumeric) && !typed.is_empty() {
            let typed = typed.to_owned();
            self.search.update(cx, |search, cx| {
                search.focus(window, cx);
                search.insert(typed, window, cx);
            });
        } else {
            return;
        }
        cx.stop_propagation();
    }

    fn play(&mut self, request: &PlayRequest, cx: &mut Context<Self>) {
        let player = request.player().name();
        self.say(format!("Opening {player}"), cx);

        let request = request.clone();
        let started = cx.background_spawn(async move { request.start() });
        self.starting = cx.spawn(async move |this, cx| {
            let Err(error) = started.await else {
                return;
            };
            eprintln!("Could not start a player: {error}");
            let advice = format!("To play from here, install or update {player}.");
            this.update(cx, |this, cx| this.say(advice, cx)).ok();
        });
    }

    fn say(&mut self, message: impl Into<SharedString>, cx: &mut Context<Self>) {
        let hide = cx.spawn(async move |this, cx| {
            cx.background_executor().timer(MESSAGE_TIME).await;
            this.update(cx, |this: &mut Self, cx| {
                this.message = None;
                cx.notify();
            })
            .ok();
        });
        self.message = Some((message.into(), hide));
        cx.notify();
    }

    fn is_signed_in(&self, cx: &App) -> bool {
        self.sources.session.read(cx).account().is_some()
    }
}

impl Focusable for Shell {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus.clone()
    }
}

impl Render for Shell {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        self.sources
            .pictures
            .update(cx, |pictures, cx| pictures.begin_frame(cx));
        let page = self.pages.last().filter(|_| !self.is_on_account).cloned();
        let palette = page
            .as_ref()
            .map_or_else(|| Palette::of(cx), |page| page.palette(cx));
        let backdrop = page.and_then(|page| page.backdrop(window, cx));

        div()
            .key_context("Shell")
            .track_focus(&self.focus)
            .on_key_down(cx.listener(Self::key_down))
            .on_action(cx.listener(|this, _: &Cancel, window, cx| this.cancel(window, cx)))
            .on_action(cx.listener(|this, _: &GoBack, window, cx| this.go_back(window, cx)))
            .on_action(cx.listener(|this, _: &StartSearch, window, cx| {
                this.start_search(window, cx);
            }))
            .on_action(cx.listener(|this, _: &GoToResults, window, cx| {
                this.browse()
                    .update(cx, |browse, cx| browse.go_to_first(window, cx));
            }))
            .on_action(cx.listener(|this, _: &ShowFilms, window, cx| {
                this.go_to(Shelf::Films, window, cx);
            }))
            .on_action(cx.listener(|this, _: &ShowShows, window, cx| {
                this.go_to(Shelf::Shows, window, cx);
            }))
            .on_action(cx.listener(|this, _: &ShowMusic, window, cx| {
                this.go_to(Shelf::Music, window, cx);
            }))
            .on_mouse_down(
                MouseButton::Navigate(NavigationDirection::Back),
                cx.listener(|this, _, window, cx| this.go_back(window, cx)),
            )
            .relative()
            .size_full()
            .text_body()
            .bg(palette.ground)
            .text_color(palette.ink)
            .children(backdrop)
            .child(
                div()
                    .relative()
                    .size_full()
                    .flex()
                    .flex_col()
                    .child(self.title_bar(palette, window, cx))
                    .children(self.away_notice(palette, cx))
                    .child(div().flex_1().min_h_0().child(self.content(cx))),
            )
            .children(self.message_box(palette))
    }
}
