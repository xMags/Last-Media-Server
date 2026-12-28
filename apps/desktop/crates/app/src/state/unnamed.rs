use super::{
    catalogue::{Catalogue, Refreshed},
    session::{Session, SessionEvent},
};
use gpui_kit::{Context, Entity, EventEmitter, Subscription, Task};
use lms_api::{Client, Error, FileName, UnnamedFile};
use lms_library::{FileToName, Shelf};
use std::collections::HashSet;

/// How naming or ignoring a file ended.
#[derive(Clone, Debug)]
pub struct Settled {
    pub file_id: String,
    pub result: Result<(), Error>,
}

/// Owns the list of files that need a name, and gives them one. The list stays empty for
/// anyone but the owner of the server.
pub struct Unnamed {
    session: Entity<Session>,
    catalogue: Entity<Catalogue>,
    files: Vec<UnnamedFile>,
    /// Grows with every change made here, so that a list asked for before it is not taken up.
    changes: u64,
    loading: Option<Task<()>>,
    saving: Option<Task<()>>,
    _subscriptions: [Subscription; 2],
}

impl EventEmitter<Settled> for Unnamed {}

impl Unnamed {
    pub fn new(
        session: Entity<Session>,
        catalogue: Entity<Catalogue>,
        cx: &mut Context<Self>,
    ) -> Self {
        let subscriptions = [
            cx.subscribe(&catalogue, |this, _, _: &Refreshed, cx| this.load(cx)),
            cx.subscribe(&session, |this, _, event, cx| {
                if *event == SessionEvent::SignedOut {
                    this.clear(cx);
                }
            }),
        ];
        Self {
            session,
            catalogue,
            files: Vec::new(),
            changes: 0,
            loading: None,
            saving: None,
            _subscriptions: subscriptions,
        }
    }

    pub fn all(&self) -> &[UnnamedFile] {
        &self.files
    }

    pub fn count(&self, shelf: Shelf) -> usize {
        self.on(shelf).count()
    }

    /// The next file of a shelf that isn't among those already `passed`.
    pub fn next(&self, shelf: Shelf, passed: &HashSet<String>) -> Option<FileToName> {
        self.on(shelf)
            .find(|file| !passed.contains(&file.id))
            .map(FileToName::waiting)
    }

    pub fn is_saving(&self) -> bool {
        self.saving.is_some()
    }

    pub fn name(&mut self, file_id: String, name: FileName, cx: &mut Context<Self>) {
        self.change(file_id, move |client, id| client.name_file(id, &name), cx);
    }

    pub fn ignore(&mut self, file_id: String, cx: &mut Context<Self>) {
        self.change(file_id, |client, id| client.ignore_file(id), cx);
    }

    fn on(&self, shelf: Shelf) -> impl Iterator<Item = &UnnamedFile> {
        self.files
            .iter()
            .filter(move |file| Shelf::of(file.library.kind) == shelf)
    }

    fn load(&mut self, cx: &mut Context<Self>) {
        let account = self.session.read(cx).account();
        if !account.is_some_and(|account| account.me.is_owner()) {
            return;
        }
        let changes = self.changes;
        let answer = self
            .session
            .update(cx, |session, cx| session.request(Client::unnamed, cx));
        self.loading = Some(cx.spawn(async move |this, cx| {
            // The library works without it, so a failure leaves the list as it was.
            let Ok(files) = answer.await else {
                return;
            };
            this.update(cx, |this, cx| {
                if this.changes == changes && this.files != files {
                    this.files = files;
                    cx.notify();
                }
            })
            .ok();
        }));
    }

    /// Changes one file, then asks for the list again: naming one file may name others too.
    fn change(
        &mut self,
        file_id: String,
        ask: impl FnOnce(&Client, &str) -> Result<(), Error> + Send + 'static,
        cx: &mut Context<Self>,
    ) {
        if self.is_saving() {
            return;
        }
        self.changes += 1;
        let id = file_id.clone();
        let answer = self.session.update(cx, |session, cx| {
            let ask = move |client: &Client| {
                ask(client, &id)?;
                Ok(client.unnamed().ok())
            };
            session.request(ask, cx)
        });
        self.saving = Some(cx.spawn(async move |this, cx| {
            let answer = answer.await;
            this.update(cx, |this, cx| this.settle(file_id, answer, cx))
                .ok();
        }));
        cx.notify();
    }

    fn settle(
        &mut self,
        file_id: String,
        answer: Result<Option<Vec<UnnamedFile>>, Error>,
        cx: &mut Context<Self>,
    ) {
        self.saving = None;
        self.changes += 1;
        let result = answer.map(|files| {
            match files {
                Some(files) => self.files = files,
                None => self.files.retain(|file| file.id != file_id),
            }
            self.catalogue
                .update(cx, |catalogue, cx| catalogue.refresh(cx));
        });
        cx.emit(Settled { file_id, result });
        cx.notify();
    }

    fn clear(&mut self, cx: &mut Context<Self>) {
        self.changes += 1;
        self.loading = None;
        self.saving = None;
        self.files.clear();
        cx.notify();
    }
}
