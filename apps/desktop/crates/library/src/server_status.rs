//! The line below each name in the list of the Server pages.

use crate::{
    outside::domain_of,
    words::{counted, files_need_a_name, joined},
};
use lms_api::{
    ConnectedApp, LibraryDetails, Outside, Person, Service, ServiceStatus, TunnelState, WayIn,
};

const NEEDS_PERMISSION: &str = "Needs your permission";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tone {
    Plain,
    /// Waits for the owner, or for something to finish.
    Waiting,
    Failing,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ServerStatus {
    pub text: String,
    pub tone: Tone,
}

impl ServerStatus {
    fn plain(text: impl Into<String>) -> Self {
        Self::new(text, Tone::Plain)
    }

    fn waiting(text: impl Into<String>) -> Self {
        Self::new(text, Tone::Waiting)
    }

    fn failing(text: impl Into<String>) -> Self {
        Self::new(text, Tone::Failing)
    }

    fn new(text: impl Into<String>, tone: Tone) -> Self {
        let text = text.into();
        Self { text, tone }
    }
}

pub fn libraries_status(libraries: &[LibraryDetails], unnamed_files: usize) -> ServerStatus {
    if libraries.is_empty() {
        return ServerStatus::plain("None yet");
    }
    if libraries.iter().any(|library| library.scan.is_some()) {
        return ServerStatus::plain("Scanning");
    }
    if libraries
        .iter()
        .any(|library| !library.closed_folders.is_empty())
    {
        return ServerStatus::waiting(NEEDS_PERMISSION);
    }
    if libraries
        .iter()
        .any(|library| library.last_scan_error.is_some())
    {
        return ServerStatus::failing("Last scan failed");
    }
    if unnamed_files > 0 {
        return ServerStatus::waiting(files_need_a_name(unnamed_files));
    }
    let titles = libraries.iter().map(|library| library.titles).sum();
    ServerStatus::plain(counted(titles, "title", "titles"))
}

pub fn people_status(people: &[Person], apps: &[ConnectedApp]) -> ServerStatus {
    let people = counted(people.len(), "person", "people");
    let has_apps = !apps.is_empty();
    let apps = has_apps.then(|| counted(apps.len(), "app", "apps"));
    ServerStatus::plain(joined([Some(people), apps]))
}

pub fn add_ons_status(services: &[Service]) -> ServerStatus {
    if services.is_empty() {
        return ServerStatus::plain("None yet");
    }
    let in_use = services.iter().filter(|service| service.enabled);
    let failing = in_use
        .clone()
        .filter(|service| service.status == ServiceStatus::Error);
    match (failing.count(), in_use.count()) {
        (0, 0) => ServerStatus::plain("All off"),
        (0, on) => ServerStatus::plain(format!("{on} on")),
        (failing, _) => ServerStatus::failing(format!("{failing} not responding")),
    }
}

pub fn outside_status(outside: &Outside) -> ServerStatus {
    if outside.mode == WayIn::Off {
        return ServerStatus::plain("Home network only");
    }
    if outside.mode == WayIn::Tunnel && outside.tunnel.token_set {
        if !outside.tunnel.is_allowed {
            return ServerStatus::waiting(NEEDS_PERMISSION);
        }
        match outside.tunnel.state {
            TunnelState::Starting => return ServerStatus::waiting("Connecting"),
            TunnelState::Retrying => return ServerStatus::failing("Not connected"),
            TunnelState::Failed => return ServerStatus::failing("Can't start"),
            TunnelState::Off | TunnelState::Connected => {}
        }
    }
    if outside.outside_url.is_empty() {
        return ServerStatus::waiting("Not set up yet");
    }
    ServerStatus::plain(domain_of(&outside.outside_url))
}

pub fn settings_status(version: &str) -> ServerStatus {
    ServerStatus::plain(format!("Version {version}"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use lms_api::{LibraryKind, SavedAddresses, Scan, ScanWaiting, ServiceKind, Tunnel};

    fn library() -> LibraryDetails {
        LibraryDetails {
            id: "films".into(),
            name: "Films".into(),
            kind: LibraryKind::Movies,
            folders: Vec::new(),
            closed_folders: Vec::new(),
            files: 1300,
            bytes: 0,
            bytes_by_kind: None,
            titles: 1200,
            unmatched: 0,
            overlaps: Vec::new(),
            last_scan_at: None,
            last_scan_error: None,
            scan: None,
        }
    }

    fn service(enabled: bool, status: ServiceStatus) -> Service {
        Service {
            id: "one".into(),
            kind: ServiceKind::Addon,
            name: "One".into(),
            address: String::new(),
            has_token: false,
            enabled,
            hide_catalogs: false,
            relayed: false,
            logo: None,
            custom_logo: false,
            addon: None,
            status,
            last_error: None,
            last_check_at: None,
        }
    }

    fn outside(mode: WayIn, state: TunnelState, url: &str) -> Outside {
        Outside {
            mode,
            outside_url: url.into(),
            saved: SavedAddresses {
                tunnel: String::new(),
                proxy: String::new(),
            },
            tunnel: Tunnel {
                state,
                error: None,
                token_set: state != TunnelState::Off,
                tunnel_id: None,
                is_allowed: true,
            },
            port: 4810,
        }
    }

    #[test]
    fn says_what_matters_most_about_the_libraries() {
        assert_eq!(libraries_status(&[], 0), ServerStatus::plain("None yet"));
        assert_eq!(
            libraries_status(&[library()], 0),
            ServerStatus::plain("1,200 titles")
        );
        assert_eq!(
            libraries_status(&[library()], 2),
            ServerStatus::waiting("2 files need a name")
        );

        let failed = LibraryDetails {
            last_scan_error: Some("Folder not found".into()),
            ..library()
        };
        let status = libraries_status(&[library(), failed.clone()], 2);
        assert_eq!(status, ServerStatus::failing("Last scan failed"));

        let closed = LibraryDetails {
            closed_folders: vec![r"D:\Films".into()],
            ..failed.clone()
        };
        let status = libraries_status(&[library(), closed], 2);
        assert_eq!(status, ServerStatus::waiting("Needs your permission"));

        let scanning = LibraryDetails {
            scan: Some(Scan::Waiting(ScanWaiting::Queued)),
            ..failed
        };
        let status = libraries_status(&[scanning], 2);
        assert_eq!(status, ServerStatus::plain("Scanning"));
    }

    #[test]
    fn counts_the_add_ons_in_use() {
        let working = service(true, ServiceStatus::Online);
        let failing = service(true, ServiceStatus::Error);
        // One that is off may still carry its last failure.
        let off = service(false, ServiceStatus::Error);

        assert_eq!(add_ons_status(&[]).text, "None yet");
        assert_eq!(add_ons_status(std::slice::from_ref(&off)).text, "All off");
        let status = add_ons_status(&[working.clone(), off]);
        assert_eq!(status, ServerStatus::plain("1 on"));
        let status = add_ons_status(&[working, failing]);
        assert_eq!(status, ServerStatus::failing("1 not responding"));
    }

    #[test]
    fn says_how_the_server_is_reached() {
        let url = "https://media.example.com";
        let cases = [
            (WayIn::Off, TunnelState::Connected, url, "Home network only"),
            (WayIn::Tunnel, TunnelState::Off, "", "Not set up yet"),
            (WayIn::Tunnel, TunnelState::Connected, "", "Not set up yet"),
            (WayIn::Tunnel, TunnelState::Starting, url, "Connecting"),
            (WayIn::Tunnel, TunnelState::Retrying, url, "Not connected"),
            (WayIn::Tunnel, TunnelState::Failed, url, "Can't start"),
            (
                WayIn::Tunnel,
                TunnelState::Connected,
                url,
                "media.example.com",
            ),
            // A tunnel that is kept but not in use says nothing.
            (WayIn::Proxy, TunnelState::Failed, url, "media.example.com"),
        ];
        for (mode, state, url, words) in cases {
            assert_eq!(outside_status(&outside(mode, state, url)).text, words);
        }

        let mut held = outside(WayIn::Tunnel, TunnelState::Retrying, url);
        held.tunnel.is_allowed = false;
        let status = ServerStatus::waiting("Needs your permission");
        assert_eq!(outside_status(&held), status);
    }
}
