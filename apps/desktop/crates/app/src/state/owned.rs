use super::{remote::Remote, session::Session};
use gpui_kit::{App, AppContext, Entity};
use lms_api::{
    Client, ConnectedApp, LibraryDetails, MyAccount, Outside, Overview, Person, Service, Settings,
    UnnamedFile, WayIn,
};
use std::time::Duration;

const SCAN_PAUSE: Duration = Duration::from_secs(1);
const TUNNEL_PAUSE: Duration = Duration::from_secs(3);

/// What is changed on the pages for running a server. All but `my_account` is only for its owner.
#[derive(Clone)]
pub struct Owned {
    pub overview: Entity<Remote<Overview>>,
    pub libraries: Entity<Remote<Vec<LibraryDetails>>>,
    pub ignored_files: Entity<Remote<Vec<UnnamedFile>>>,
    pub people: Entity<Remote<Vec<Person>>>,
    pub apps: Entity<Remote<Vec<ConnectedApp>>>,
    pub services: Entity<Remote<Vec<Service>>>,
    pub outside: Entity<Remote<Outside>>,
    pub settings: Entity<Remote<Settings>>,
    pub my_account: Entity<Remote<MyAccount>>,
}

impl Owned {
    pub fn new(session: &Entity<Session>, cx: &mut App) -> Self {
        Self {
            overview: cx.new(|cx| Remote::new(session.clone(), Client::overview, cx)),
            libraries: cx.new(|cx| {
                Remote::new(session.clone(), Client::libraries, cx)
                    .asking_again_after(|libraries| is_scanning(libraries).then_some(SCAN_PAUSE))
            }),
            ignored_files: cx.new(|cx| Remote::new(session.clone(), Client::ignored_files, cx)),
            people: cx.new(|cx| Remote::new(session.clone(), Client::people, cx)),
            apps: cx.new(|cx| Remote::new(session.clone(), Client::connected_apps, cx)),
            services: cx.new(|cx| Remote::new(session.clone(), Client::services, cx)),
            outside: cx.new(|cx| {
                Remote::new(session.clone(), Client::outside, cx).asking_again_after(tunnel_pause)
            }),
            settings: cx.new(|cx| Remote::new(session.clone(), Client::settings, cx)),
            my_account: cx.new(|cx| Remote::new(session.clone(), Client::my_account, cx)),
        }
    }

    pub fn is_scanning(&self, cx: &App) -> bool {
        let libraries = self.libraries.read(cx).value();
        libraries.is_some_and(|libraries| is_scanning(libraries))
    }
}

fn is_scanning(libraries: &[LibraryDetails]) -> bool {
    libraries.iter().any(|library| library.scan.is_some())
}

/// A tunnel connects and breaks off by itself.
fn tunnel_pause(outside: &Outside) -> Option<Duration> {
    let is_used = outside.mode == WayIn::Tunnel && outside.tunnel.token_set;
    is_used.then_some(TUNNEL_PAUSE)
}
