mod view;

use super::{ScreenEvent, browse::Sources};
use crate::{
    controls::Scroller,
    state::{Settled, Unnamed},
};
use gpui_kit::{
    Context, Entity, EventEmitter, ScrollHandle, SharedString, Subscription, Task, Window,
    base::input::{InputEvent, InputState},
    prelude::*,
};
use lms_api::{Candidate, EpisodeNumber, Error, FileName, TitleKind};
use lms_library::{FileToName, Shelf, TitleSearch, episode_number};
use std::{collections::HashSet, time::Duration};

/// How long typing has to pause before the catalogue is asked.
const TYPING_PAUSE: Duration = Duration::from_millis(400);

/// A file to find the title of.
#[derive(Clone, Debug, PartialEq)]
pub struct NamingRequest {
    pub file: FileToName,
    /// The shelf whose other files come after it. `None` for a title that is wrong.
    pub queue: Option<Shelf>,
}

/// Finds the title of a file, or of one file after the other.
pub struct NamingScreen {
    sources: Sources,
    back_to: SharedString,
    file: FileToName,
    queue: Option<Shelf>,
    /// Files that were named, ignored or skipped since the page was opened.
    passed: HashSet<String>,
    title: Entity<InputState>,
    season: Entity<InputState>,
    episode: Entity<InputState>,
    results: Results,
    searching: Option<Task<()>>,
    /// What to say once the change under way is saved.
    saying: Option<SharedString>,
    problem: Option<SharedString>,
    scroller: Scroller,
    _subscriptions: Vec<Subscription>,
}

/// What there is to choose from.
enum Results {
    Searching,
    Id(String),
    Found {
        words: String,
        candidates: Vec<Candidate>,
    },
    Failed(Error),
}

impl EventEmitter<ScreenEvent> for NamingScreen {}

impl NamingScreen {
    pub fn new(
        request: NamingRequest,
        back_to: SharedString,
        sources: Sources,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let NamingRequest { file, queue } = request;
        let title = cx.new(|cx| InputState::new(window, cx));
        let season = cx.new(|cx| InputState::new(window, cx));
        let episode = cx.new(|cx| InputState::new(window, cx));

        let mut subscriptions = vec![
            cx.observe(&sources.session, |_, _, cx| cx.notify()),
            cx.observe(&sources.pictures, |_, _, cx| cx.notify()),
            cx.observe(&sources.unnamed, |_, _, cx| cx.notify()),
            cx.subscribe_in(&sources.unnamed, window, Self::on_settled),
            cx.subscribe_in(&title, window, |this, _, event, window, cx| match event {
                InputEvent::Change => this.search_after(TYPING_PAUSE, cx),
                InputEvent::PressEnter { .. } => this.choose_id(window, cx),
                _ => {}
            }),
        ];
        for number in [&season, &episode] {
            subscriptions.push(
                cx.subscribe_in(number, window, |this, _, event, window, cx| match event {
                    InputEvent::Change => this.show_problem(None, cx),
                    InputEvent::PressEnter { .. } => this.choose_known(window, cx),
                    _ => {}
                }),
            );
        }

        let mut screen = Self {
            sources,
            back_to,
            file: file.clone(),
            queue,
            passed: HashSet::new(),
            title,
            season,
            episode,
            results: Results::Searching,
            searching: None,
            saying: None,
            problem: None,
            scroller: Scroller::new(ScrollHandle::new()),
            _subscriptions: subscriptions,
        };
        screen.show(file, window, cx);
        screen
    }

    /// Puts the keyboard where something has to be typed first.
    pub fn focus(&self, window: &mut Window, cx: &mut Context<Self>) {
        let field = if self.file.known_title.is_none() {
            &self.title
        } else if self.file.season.is_none() {
            &self.season
        } else {
            &self.episode
        };
        field.update(cx, |field, cx| field.focus(window, cx));
    }

    fn show(&mut self, file: FileToName, window: &mut Window, cx: &mut Context<Self>) {
        let text = |number: Option<u32>| number.map(|n| n.to_string()).unwrap_or_default();
        let fields = [
            (&self.title, String::new()),
            (&self.season, text(file.season)),
            (&self.episode, text(file.episode)),
        ];
        for (field, value) in fields {
            field.update(cx, |field, cx| field.set_value(value, window, cx));
        }
        self.file = file;
        self.results = Results::Searching;
        self.scroller.jump_to(0.0);
        self.search_after(Duration::ZERO, cx);
    }

    /// Forgets that the show is known, to choose another one.
    fn choose_other_show(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.file.known_title = None;
        self.search_after(Duration::ZERO, cx);
        self.focus(window, cx);
    }

    fn search_after(&mut self, pause: Duration, cx: &mut Context<Self>) {
        self.show_problem(None, cx);
        self.searching = None;
        if self.file.known_title.is_some() {
            return;
        }
        let typed = self.title.read(cx).value();
        let words = match TitleSearch::new(&typed, &self.file.first_search) {
            TitleSearch::Id(id) => {
                self.results = Results::Id(id);
                return;
            }
            TitleSearch::Words(words) => words,
        };

        let (session, kind) = (self.sources.session.clone(), self.file.kind);
        // Typing on drops the older search, so its answer can't replace a newer one.
        self.searching = Some(cx.spawn(async move |this, cx| {
            cx.background_executor().timer(pause).await;
            let asked = words.clone();
            let answer = session.update(cx, |session, cx| {
                session.request(move |client| client.candidates(kind, &asked), cx)
            });
            let answer = answer.await;
            this.update(cx, |this, cx| {
                this.results = match answer {
                    Ok(candidates) => Results::Found { words, candidates },
                    Err(error) => Results::Failed(error),
                };
                cx.emit(ScreenEvent::Ready);
                cx.notify();
            })
            .ok();
        }));
    }

    /// Nothing can be changed while a change is under way or the server is away.
    fn is_busy(&self, cx: &Context<Self>) -> bool {
        self.sources.unnamed.read(cx).is_saving() || self.sources.session.read(cx).is_away()
    }

    fn choose(
        &mut self,
        imdb_id: String,
        title: Option<&str>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.is_busy(cx) {
            return;
        }
        let episode = self.typed_episode(cx);
        if self.file.kind == TitleKind::Show && episode.is_none() {
            return self.ask_for_episode(window, cx);
        }

        let said = title.map_or("Saved".into(), |title| format!("Named {title}"));
        self.saying = Some(said.into());
        self.show_problem(None, cx);
        let (id, name) = (self.file.id.clone(), FileName { imdb_id, episode });
        self.sources
            .unnamed
            .update(cx, |unnamed, cx| unnamed.name(id, name, cx));
    }

    /// Takes the ID that was typed, if one was.
    fn choose_id(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if let Results::Id(id) = &self.results {
            self.choose(id.clone(), None, window, cx);
        }
    }

    /// Takes the show the server already knows.
    fn choose_known(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(title) = self.file.known_title.clone() {
            self.choose(title.imdb_id, Some(&title.name), window, cx);
        }
    }

    fn typed_episode(&self, cx: &Context<Self>) -> Option<EpisodeNumber> {
        if self.file.kind == TitleKind::Film {
            return None;
        }
        let season = self.season.read(cx).value();
        episode_number(&season, &self.episode.read(cx).value())
    }

    fn ask_for_episode(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let is_season_missing = self.season.read(cx).value().trim().is_empty();
        let field = if is_season_missing {
            &self.season
        } else {
            &self.episode
        };
        field.update(cx, |field, cx| field.focus(window, cx));
        let advice = "Enter the season and episode as numbers. Specials are season 0.";
        self.show_problem(Some(advice.into()), cx);
    }

    fn ignore(&mut self, cx: &mut Context<Self>) {
        if self.is_busy(cx) {
            return;
        }
        self.saying = Some("Left out of the library".into());
        self.show_problem(None, cx);
        let id = self.file.id.clone();
        self.sources
            .unnamed
            .update(cx, |unnamed, cx| unnamed.ignore(id, cx));
    }

    fn on_settled(
        &mut self,
        _: &Entity<Unnamed>,
        settled: &Settled,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if settled.file_id != self.file.id {
            return;
        }
        let Some(said) = self.saying.take() else {
            return;
        };
        match &settled.result {
            Ok(()) => {
                cx.emit(ScreenEvent::Say(said));
                self.go_on(window, cx);
            }
            Err(error) => self.show_problem(Some(error.to_string().into()), cx),
        }
    }

    /// Shows the next file, or goes back when none is left.
    fn go_on(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.passed.insert(self.file.id.clone());
        let unnamed = self.sources.unnamed.read(cx);
        let next = self
            .queue
            .and_then(|shelf| unnamed.next(shelf, &self.passed));
        match next {
            Some(file) => {
                self.show(file, window, cx);
                self.focus(window, cx);
            }
            None => cx.emit(ScreenEvent::Back),
        }
    }

    fn show_problem(&mut self, problem: Option<SharedString>, cx: &mut Context<Self>) {
        // It is written at the end of the page, which a low window doesn't show.
        if problem.is_some() {
            self.scroller.jump_to_end();
        }
        self.problem = problem;
        cx.notify();
    }
}
