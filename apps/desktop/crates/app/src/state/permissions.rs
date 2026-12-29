use super::{
    owned::Owned,
    session::{Session, SessionEvent},
};
use gpui_kit::{AppContext, Context, Entity, EventEmitter, SharedString, Subscription, Task};
use lms_api::{Client, LibraryDetails, Outside, WayIn};
use lms_host::{FolderProblem, LocalServer};
use std::path::Path;

/// What the server of this PC isn't allowed yet but was told to use.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Needed {
    pub folders: Vec<String>,
    pub tunnel_id: Option<String>,
    /// The libraries that the folders belong to.
    libraries: Vec<String>,
}

/// Something couldn't be allowed, and why.
pub struct NotAllowed(pub SharedString);

/// Lets the server of this PC reach folders and use its tunnel. Only the app can do that, as
/// the server itself is kept from everything that nobody allowed.
pub struct Permissions {
    session: Entity<Session>,
    owned: Owned,
    allowing: Option<Task<()>>,
    /// The server hears of it a moment later, so its answers still ask for this one.
    allowed_tunnel: Option<String>,
    _subscriptions: Vec<Subscription>,
}

impl EventEmitter<NotAllowed> for Permissions {}

impl Permissions {
    pub fn new(session: Entity<Session>, owned: Owned, cx: &mut Context<Self>) -> Self {
        let subscriptions = vec![
            cx.subscribe(&session, |this, _, event, cx| match event {
                SessionEvent::SignedIn | SessionEvent::Returned => this.look(cx),
                SessionEvent::SignedOut => this.allowing = None,
            }),
            cx.observe(&owned.libraries, |_, _, cx| cx.notify()),
            cx.observe(&owned.outside, |_, _, cx| cx.notify()),
        ];
        Self {
            session,
            owned,
            allowing: None,
            allowed_tunnel: None,
            _subscriptions: subscriptions,
        }
    }

    /// Nothing for the server of another PC, where this app can't allow anything.
    pub fn needed(&self, cx: &Context<impl Sized>) -> Option<Needed> {
        if !self.session.read(cx).is_server_here() {
            return None;
        }
        let libraries = self.owned.libraries.read(cx).value();
        let outside = self.owned.outside.read(cx).value();
        let outside = outside.filter(|outside| {
            let is_done =
                self.allowed_tunnel.is_some() && self.allowed_tunnel == outside.tunnel.tunnel_id;
            !is_done
        });
        needed(libraries.map_or(&[], Vec::as_slice), outside)
    }

    pub fn is_allowing(&self) -> bool {
        self.allowing.is_some()
    }

    /// Allows everything that is needed, and has the libraries scanned.
    pub fn allow(&mut self, cx: &mut Context<Self>) {
        let Some(needed) = self.needed(cx).filter(|_| !self.is_allowing()) else {
            return;
        };
        let server = self.session.read(cx).local_server().clone();
        let tunnel_id = needed.tunnel_id.clone();
        let ids = needed.libraries.clone();
        let allowed = cx.background_spawn(async move { allow_all(&server, &needed) });
        self.allowing = Some(cx.spawn(async move |this, cx| {
            let Allowed {
                has_tunnel,
                problem,
            } = allowed.await;
            let scan = move |client: &Client| ids.iter().try_for_each(|id| client.scan_library(id));
            let scanned = this.update(cx, |this, cx| {
                this.session
                    .update(cx, |session, cx| session.request(scan, cx))
            });
            if let Ok(scanned) = scanned {
                // The libraries themselves tell when a scan went wrong.
                let _ = scanned.await;
            }
            this.update(cx, |this, cx| {
                this.allowing = None;
                if has_tunnel {
                    this.allowed_tunnel = tunnel_id;
                }
                if let Some(problem) = problem {
                    cx.emit(NotAllowed(problem));
                }
                this.look(cx);
                cx.notify();
            })
            // The window was closed meanwhile.
            .ok();
        }));
        cx.notify();
    }

    /// Allows the tunnel that was just entered in this window.
    pub fn allow_tunnel(&self, tunnel_id: String, cx: &mut Context<Self>) {
        if !self.session.read(cx).is_server_here() {
            return;
        }
        let server = self.session.read(cx).local_server().clone();
        cx.background_spawn(async move {
            if let Err(error) = server.allow_tunnel(&tunnel_id) {
                // The window goes on saying that the tunnel needs a permission.
                eprintln!("Could not allow the tunnel: {error:#}");
            }
        })
        .detach();
    }

    fn look(&self, cx: &mut Context<Self>) {
        let session = self.session.read(cx);
        let is_owner = session
            .account()
            .is_some_and(|account| account.me.is_owner());
        if is_owner && session.is_server_here() {
            self.owned
                .libraries
                .update(cx, |libraries, cx| libraries.refresh(cx));
            self.owned
                .outside
                .update(cx, |outside, cx| outside.refresh(cx));
        }
    }
}

/// Opens a folder to the server, and says in plain words why it couldn't. Windows may ask the
/// person first, so this must not run on the window's own thread.
pub fn open_folder(server: &LocalServer, folder: &Path) -> Result<String, SharedString> {
    let opened = match server.open_folder(folder) {
        Err(FolderProblem::NotYours) => server.open_folder_as_admin(folder),
        opened => opened,
    };
    opened.map_err(|problem| in_words(folder, problem).into())
}

fn in_words(folder: &Path, problem: FolderProblem) -> String {
    let folder = folder.display();
    match problem {
        FolderProblem::NotYours => {
            format!("Windows didn't let the server into {folder}. Only an administrator can.")
        }
        FolderProblem::Private => {
            format!("{folder} holds more than media. Choose a folder with only media in it.")
        }
        FolderProblem::NoPermissions => format!(
            "The server can't read {folder}. Its disk has to be formatted as NTFS, and most USB \
             sticks aren't."
        ),
        FolderProblem::Elsewhere => {
            format!("{folder} is on another device. Choose a folder on a disk of this PC.")
        }
        FolderProblem::Missing => format!("{folder} isn't there. Is its disk connected?"),
        FolderProblem::Other(error) => {
            eprintln!("Could not open {folder} to the server: {error:#}");
            format!("{folder} couldn't be opened to the server.")
        }
    }
}

/// How it went when everything needed was allowed at once.
struct Allowed {
    has_tunnel: bool,
    /// The first of them.
    problem: Option<SharedString>,
}

/// Goes on after a problem, as the other folders are of use without it.
fn allow_all(server: &LocalServer, needed: &Needed) -> Allowed {
    let opened = needed
        .folders
        .iter()
        .map(|folder| open_folder(server, Path::new(folder)));
    let problems: Vec<_> = opened.filter_map(Result::err).collect();
    let tunnel = needed.tunnel_id.as_ref().map(|id| server.allow_tunnel(id));
    let has_tunnel = matches!(tunnel, Some(Ok(())));
    let tunnel = tunnel.and_then(Result::err).map(|error| {
        eprintln!("Could not allow the tunnel: {error:#}");
        SharedString::from("The tunnel couldn't be allowed.")
    });
    Allowed {
        has_tunnel,
        problem: problems.into_iter().next().or(tunnel),
    }
}

fn needed(libraries: &[LibraryDetails], outside: Option<&Outside>) -> Option<Needed> {
    let closed = libraries
        .iter()
        .filter(|library| !library.closed_folders.is_empty());
    let mut folders: Vec<_> = closed
        .clone()
        .flat_map(|library| library.closed_folders.clone())
        .collect();
    folders.sort();
    folders.dedup();
    let waits = |outside: &&Outside| outside.mode == WayIn::Tunnel && !outside.tunnel.is_allowed;
    let needed = Needed {
        folders,
        tunnel_id: outside
            .filter(waits)
            .and_then(|outside| outside.tunnel.tunnel_id.clone()),
        libraries: closed.map(|library| library.id.clone()).collect(),
    };
    (needed != Needed::default()).then_some(needed)
}
