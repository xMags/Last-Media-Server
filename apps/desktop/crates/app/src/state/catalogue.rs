use super::session::{Session, SessionEvent};
use gpui_kit::{Context, Entity, EventEmitter, Subscription, Task};
use lms_api::{Error, Fresh, Library, TitleKind, WatchingItem};
use lms_library::{Shelf, Shelves};

/// Tells open pages that something may have changed on the server.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Refreshed;

/// Owns the full list of films, shows, videos and albums, and what is being watched. Sorting
/// and searching happen here on the PC, so typing never waits for the network.
pub struct Catalogue {
    session: Entity<Session>,
    server_name: String,
    shelves: Shelves,
    watching: Watching,
    is_loaded: bool,
    /// Grows whenever the list changes, so views know when to arrange it again.
    revision: u64,
    problem: Option<Error>,
    library_tag: Option<String>,
    watching_tag: Option<String>,
    loading: Option<Task<()>>,
    _session: Subscription,
}

/// What was left halfway, by the shelf it is on.
#[derive(Default)]
pub struct Watching {
    films: Vec<WatchingItem>,
    shows: Vec<WatchingItem>,
    videos: Vec<WatchingItem>,
}

impl Watching {
    fn new(items: Vec<WatchingItem>) -> Self {
        let mut watching = Self::default();
        for item in items {
            let shelf = match item.kind {
                TitleKind::Show => &mut watching.shows,
                TitleKind::Film if item.is_video => &mut watching.videos,
                TitleKind::Film => &mut watching.films,
            };
            shelf.push(item);
        }
        watching
    }

    pub fn on(&self, shelf: Shelf) -> &[WatchingItem] {
        match shelf {
            Shelf::Films => &self.films,
            Shelf::Shows => &self.shows,
            Shelf::Videos => &self.videos,
            Shelf::Music => &[],
        }
    }
}

impl EventEmitter<Refreshed> for Catalogue {}

impl Catalogue {
    pub fn new(session: Entity<Session>, cx: &mut Context<Self>) -> Self {
        let on_session = cx.subscribe(&session, |this, _, event, cx| match event {
            SessionEvent::SignedIn | SessionEvent::Returned => this.refresh(cx),
            SessionEvent::SignedOut => this.clear(cx),
        });
        Self {
            session,
            server_name: String::new(),
            shelves: Shelves::default(),
            watching: Watching::default(),
            is_loaded: false,
            revision: 0,
            problem: None,
            library_tag: None,
            watching_tag: None,
            loading: None,
            _session: on_session,
        }
    }

    pub fn server_name(&self) -> &str {
        &self.server_name
    }

    pub fn shelves(&self) -> &Shelves {
        &self.shelves
    }

    pub fn watching(&self) -> &Watching {
        &self.watching
    }

    pub fn is_loaded(&self) -> bool {
        self.is_loaded
    }

    pub fn revision(&self) -> u64 {
        self.revision
    }

    /// Why there is no list, while there is none.
    pub fn problem(&self) -> Option<&Error> {
        self.problem.as_ref().filter(|_| !self.is_loaded)
    }

    /// Asks for anything new. The server answers in a word when there is nothing.
    pub fn refresh(&mut self, cx: &mut Context<Self>) {
        if self.session.read(cx).account().is_none() {
            return;
        }
        let (library_tag, watching_tag) = (self.library_tag.clone(), self.watching_tag.clone());
        let (library, watching) = self.session.update(cx, |session, cx| {
            let library = session.request(move |c| c.library(library_tag.as_deref()), cx);
            let watching = session.request(move |c| c.watching(watching_tag.as_deref()), cx);
            (library, watching)
        });

        // Starting again drops the older request, so its answer can't replace a newer one.
        self.loading = Some(cx.spawn(async move |this, cx| {
            let library = library.await;
            let watching = watching.await;
            this.update(cx, |this, cx| {
                this.take_library(library);
                this.take_watching(watching);
                cx.emit(Refreshed);
                cx.notify();
            })
            .ok();
        }));
    }

    fn take_library(&mut self, answer: Result<Fresh<Library>, Error>) {
        match answer {
            Ok(Fresh::Same) => self.problem = None,
            Ok(Fresh::New { answer, tag }) => {
                self.server_name = answer.server_name.clone();
                self.shelves = Shelves::new(answer);
                self.library_tag = tag;
                self.is_loaded = true;
                self.revision += 1;
                self.problem = None;
            }
            Err(error) => self.problem = Some(error),
        }
    }

    /// Without it the library still works, so a failure here only leaves the row as it was.
    fn take_watching(&mut self, answer: Result<Fresh<Vec<WatchingItem>>, Error>) {
        let Ok(Fresh::New { answer, tag }) = answer else {
            return;
        };
        self.watching = Watching::new(answer);
        self.watching_tag = tag;
    }

    fn clear(&mut self, cx: &mut Context<Self>) {
        self.loading = None;
        self.shelves = Shelves::default();
        self.watching = Watching::default();
        self.is_loaded = false;
        self.revision += 1;
        self.problem = None;
        self.library_tag = None;
        self.watching_tag = None;
        cx.notify();
    }
}
