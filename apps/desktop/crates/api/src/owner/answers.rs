use crate::{LibraryKind, Role};
use serde::Deserialize;

/// A library as its owner sees it.
#[derive(Clone, Debug, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct LibraryDetails {
    pub id: String,
    pub name: String,
    pub kind: LibraryKind,
    pub folders: Vec<String>,
    /// Those the server isn't allowed to read yet. Servers before 0.2.12 don't say it.
    #[serde(default)]
    pub closed_folders: Vec<String>,
    pub files: usize,
    pub bytes: u64,
    /// Servers before 0.2.11 don't say it.
    pub bytes_by_kind: Option<BytesByKind>,
    /// Films, shows, videos or albums.
    pub titles: usize,
    pub unmatched: usize,
    /// Other libraries that have a folder in common with this one.
    pub overlaps: Vec<String>,
    /// A UTC time, as are all others here.
    pub last_scan_at: Option<String>,
    pub last_scan_error: Option<String>,
    pub scan: Option<Scan>,
}

/// The room each kind of media takes up. A library of films may hold shows and videos too.
#[derive(Clone, Copy, Debug, Default, Deserialize, PartialEq, Eq)]
pub struct BytesByKind {
    pub movies: u64,
    pub shows: u64,
    pub videos: u64,
    pub music: u64,
}

#[derive(Clone, Debug, Deserialize, PartialEq)]
#[serde(untagged)]
pub enum Scan {
    Running(ScanProgress),
    Waiting(ScanWaiting),
}

#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
pub enum ScanWaiting {
    #[serde(rename = "queued")]
    Queued,
}

#[derive(Clone, Debug, Deserialize, PartialEq)]
pub struct ScanProgress {
    pub phase: ScanPhase,
    pub done: usize,
    /// Missing until the files are counted.
    pub total: Option<usize>,
}

#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum ScanPhase {
    Files,
    Metadata,
}

/// One of the server's folders, and the folders in it.
#[derive(Clone, Debug, Deserialize, PartialEq)]
pub struct FolderPage {
    /// Empty for the PC itself, above its drives, which is no folder to pick.
    pub path: String,
    pub parent: Option<String>,
    pub crumbs: Vec<Crumb>,
    pub here: FolderHere,
    pub folders: Vec<Folder>,
}

#[derive(Clone, Debug, Deserialize, PartialEq)]
pub struct Crumb {
    pub name: String,
    pub path: String,
}

#[derive(Clone, Debug, Deserialize, PartialEq)]
pub struct FolderHere {
    #[serde(flatten)]
    pub counts: FolderCounts,
    #[serde(flatten)]
    pub owners: FolderOwners,
}

#[derive(Clone, Debug, Deserialize, PartialEq)]
pub struct Folder {
    pub name: String,
    pub path: String,
    #[serde(flatten)]
    pub counts: FolderCounts,
    #[serde(flatten)]
    pub owners: FolderOwners,
}

/// What a folder holds. At least that much, while `complete` is false.
#[derive(Clone, Copy, Debug, Default, Deserialize, PartialEq, Eq)]
pub struct FolderCounts {
    pub videos: usize,
    pub audio: usize,
    pub episodes: usize,
    pub complete: bool,
}

/// The libraries that have a folder, or something in it, already.
#[derive(Clone, Debug, Default, Deserialize, PartialEq)]
pub struct FolderOwners {
    pub library: Option<Named>,
    pub holds: Vec<String>,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
pub struct Named {
    pub id: String,
    pub name: String,
}

#[derive(Clone, Debug, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Person {
    pub id: String,
    pub name: String,
    pub role: crate::Role,
    pub all_libraries: bool,
    pub library_ids: Vec<String>,
    /// Whether they took up an invite and chose a password.
    pub password_set: bool,
    pub invite_expires_at: Option<String>,
    pub last_active_at: Option<String>,
}

/// The secret end of an invite link. The server doesn't show it again.
#[derive(Clone, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct Invite {
    pub token: String,
    pub expires_at: String,
}

/// What a key is made for.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum KeyApp {
    Halo,
    Lmp,
    Subsonic,
    Any,
    /// This app, which signs in and has no key.
    Desktop,
}

impl KeyApp {
    pub(super) fn key(self) -> &'static str {
        match self {
            Self::Halo => "halo",
            Self::Lmp => "lmp",
            Self::Subsonic => "subsonic",
            Self::Any => "any",
            Self::Desktop => "desktop",
        }
    }
}

#[derive(Clone, Debug, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct ConnectedApp {
    pub id: String,
    pub label: String,
    pub app: KeyApp,
    /// The end of its key. Empty for an app that signed in with a password.
    pub last4: String,
    pub user: Named,
    pub created_at: Option<String>,
    pub last_used_at: Option<String>,
}

/// A key that was just made. The server doesn't show it again.
#[derive(Clone, Deserialize, PartialEq, Eq)]
pub struct NewKey {
    pub key: String,
}

/// What anyone sees of their own account.
#[derive(Clone, Debug, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct MyAccount {
    pub role: Role,
    pub outside_url: String,
    pub keys: Vec<ConnectedApp>,
    /// How many keys a member may have. The owner has no limit.
    pub key_limit: usize,
}

/// How much the libraries hold together.
#[derive(Clone, Debug, Deserialize, PartialEq)]
pub struct Overview {
    /// Of the server.
    pub version: Option<String>,
    pub totals: Totals,
}

#[derive(Clone, Copy, Debug, Default, Deserialize, PartialEq, Eq)]
pub struct Totals {
    pub films: usize,
    pub shows: usize,
    pub episodes: usize,
    #[serde(default)]
    pub videos: usize,
    pub albums: usize,
    pub tracks: usize,
    pub bytes: u64,
}

/// Another server whose films or music this one passes on.
#[derive(Clone, Debug, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Service {
    pub id: String,
    pub kind: ServiceKind,
    pub name: String,
    /// Without the secret parts.
    pub address: String,
    pub has_token: bool,
    pub enabled: bool,
    pub hide_catalogs: bool,
    pub relayed: bool,
    /// The add-on's own, or the one the owner chose.
    pub logo: Option<String>,
    pub custom_logo: bool,
    pub addon: Option<AddonFacts>,
    pub status: ServiceStatus,
    pub last_error: Option<String>,
    pub last_check_at: Option<String>,
}

#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum ServiceKind {
    Addon,
    Provider,
}

#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum ServiceStatus {
    Online,
    Error,
    Paused,
    Unknown,
}

/// What an add-on says about itself.
#[derive(Clone, Debug, Deserialize, PartialEq)]
pub struct AddonFacts {
    pub version: Option<String>,
    pub description: Option<String>,
    pub types: Vec<String>,
    pub resources: Vec<String>,
    /// What a music add-on can do, in its own words.
    pub abilities: Vec<String>,
    pub catalogs: Vec<Catalog>,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
pub struct Catalog {
    #[serde(rename = "type")]
    pub kind: String,
    pub name: String,
}

#[derive(Clone, Debug, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct ServicePage {
    #[serde(flatten)]
    pub service: Service,
    /// The add-on's own settings page. It may hold secrets, so it is only opened, not shown.
    pub configure_url: Option<String>,
}

/// How a server is reached from outside the home.
#[derive(Clone, Debug, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Outside {
    pub mode: WayIn,
    /// Checked, or empty.
    pub outside_url: String,
    pub saved: SavedAddresses,
    pub tunnel: Tunnel,
    pub port: u16,
}

#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum WayIn {
    Off,
    Tunnel,
    Proxy,
}

impl WayIn {
    pub(super) fn key(self) -> &'static str {
        match self {
            Self::Off => "off",
            Self::Tunnel => "tunnel",
            Self::Proxy => "proxy",
        }
    }
}

/// The address each way in keeps while another one is chosen.
#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
pub struct SavedAddresses {
    pub tunnel: String,
    pub proxy: String,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct Tunnel {
    pub state: TunnelState,
    pub error: Option<String>,
    pub token_set: bool,
    pub tunnel_id: Option<String>,
    /// False while it waits for the owner's word. Servers before 0.2.12 don't say it.
    #[serde(default = "yes")]
    pub is_allowed: bool,
}

fn yes() -> bool {
    true
}

#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum TunnelState {
    Off,
    Starting,
    Connected,
    Retrying,
    Failed,
}

#[derive(Clone, Debug, Deserialize, PartialEq)]
pub struct OutsideCheck {
    pub result: CheckResult,
    pub view: Outside,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
pub struct CheckResult {
    pub ok: bool,
    /// Why the address didn't lead here.
    pub message: Option<String>,
}

#[derive(Clone, Debug, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Settings {
    pub server_name: String,
    pub watch_folders: bool,
    /// 0 for never.
    pub rescan_hours: u32,
    /// Empty for the whole world.
    pub music_country: String,
    /// Whether another program at home passes the visitors on.
    pub behind_proxy: bool,
    pub outside_mode: WayIn,
    /// The checked address from outside the home, or empty.
    pub outside_url: String,
    pub tmdb_key: TmdbKey,
    /// The folder the server is kept to. Missing on a server that may use any.
    pub media_root: Option<String>,
    pub port: u16,
}

#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum TmdbKey {
    None,
    Working,
    Refused,
}
