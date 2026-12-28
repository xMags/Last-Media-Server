//! What the server sends. The server only ever adds fields, so unknown ones are ignored and
//! every known one is required: an answer without it is from a server that doesn't fit.

use serde::Deserialize;

#[derive(Clone, Debug, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Health {
    pub ok: bool,
    pub version: String,
    /// Missing on servers from before this app existed.
    pub oldest_desktop_app: Option<String>,
}

#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum Role {
    Owner,
    Member,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
pub struct Me {
    pub name: String,
    pub role: Role,
}

impl Me {
    pub fn is_owner(&self) -> bool {
        self.role == Role::Owner
    }
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Library {
    pub server_name: String,
    pub libraries: Vec<LibraryInfo>,
    pub films: Vec<FilmItem>,
    pub shows: Vec<ShowItem>,
    pub albums: Vec<AlbumItem>,
}

#[derive(Clone, Debug, Deserialize, PartialEq)]
pub struct LibraryInfo {
    pub id: String,
    pub name: String,
    pub kind: LibraryKind,
}

#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum LibraryKind {
    Movies,
    Shows,
    Music,
}

impl LibraryKind {
    pub(crate) fn key(self) -> &'static str {
        match self {
            Self::Movies => "movies",
            Self::Shows => "shows",
            Self::Music => "music",
        }
    }
}

#[derive(Clone, Debug, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct FilmItem {
    pub id: String,
    pub library_id: String,
    pub name: String,
    pub year: Option<i32>,
    pub genres: Vec<String>,
    /// A UTC time as text, which sorts as it is.
    pub added_at: String,
    pub size_bytes: u64,
    pub duration_sec: Option<u32>,
    pub quality: Option<String>,
    pub poster: Option<String>,
}

#[derive(Clone, Debug, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct ShowItem {
    pub id: String,
    pub library_id: String,
    pub name: String,
    pub year: Option<i32>,
    pub genres: Vec<String>,
    pub added_at: String,
    pub size_bytes: u64,
    pub duration_sec: Option<u32>,
    pub quality: Option<String>,
    pub poster: Option<String>,
    pub episodes: EpisodeCount,
}

#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
pub struct EpisodeCount {
    pub held: u32,
    /// The held ones and those already aired that have no file.
    pub aired: u32,
}

#[derive(Clone, Debug, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct AlbumItem {
    pub id: String,
    pub library_id: String,
    pub name: String,
    pub artist: String,
    pub year: Option<i32>,
    pub genre: Option<String>,
    pub added_at: String,
    pub size_bytes: u64,
    pub duration_sec: u32,
    pub track_count: u32,
    pub format: Option<String>,
    pub cover: Option<String>,
}

#[derive(Clone, Copy, Debug, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Progress {
    pub position_sec: f64,
    pub duration_sec: f64,
    pub watched: bool,
}

#[derive(Clone, Debug, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct FilmPage {
    pub id: String,
    pub play_id: String,
    pub name: String,
    pub year: Option<i32>,
    pub genres: Vec<String>,
    pub overview: Option<String>,
    pub duration_sec: Option<u32>,
    pub poster: Option<String>,
    pub backdrop: Option<String>,
    pub progress: Option<Progress>,
    pub files: Vec<FileDetails>,
}

#[derive(Clone, Debug, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct FileDetails {
    pub id: String,
    pub name: String,
    /// Only the owner is told.
    pub folder: Option<String>,
    pub size_bytes: u64,
    pub duration_sec: Option<u32>,
    pub picture: Option<String>,
    pub sound: Vec<String>,
    pub subtitles: Vec<String>,
}

#[derive(Clone, Debug, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct ShowPage {
    pub id: String,
    pub play_id: String,
    pub name: String,
    pub year: Option<i32>,
    pub genres: Vec<String>,
    pub overview: Option<String>,
    pub poster: Option<String>,
    pub backdrop: Option<String>,
    pub episodes: EpisodeCount,
    pub seasons: Vec<Season>,
    pub next: Option<NextEpisode>,
}

#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
pub struct NextEpisode {
    pub season: u32,
    pub episode: u32,
}

#[derive(Clone, Debug, Deserialize, PartialEq)]
pub struct Season {
    /// 0 holds the specials.
    pub number: u32,
    pub episodes: Vec<Episode>,
}

#[derive(Clone, Debug, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Episode {
    pub number: u32,
    pub play_id: String,
    pub name: Option<String>,
    pub overview: Option<String>,
    pub duration_sec: Option<u32>,
    pub picture: Option<String>,
    pub held: bool,
    /// The file to play. Missing on servers from before the players could be started.
    pub file_id: Option<String>,
    pub progress: Option<Progress>,
}

#[derive(Clone, Debug, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct AlbumPage {
    pub id: String,
    pub name: String,
    pub artist: String,
    pub year: Option<i32>,
    pub genre: Option<String>,
    pub duration_sec: u32,
    pub format: Option<String>,
    pub cover: Option<String>,
    pub discs: Vec<Disc>,
}

#[derive(Clone, Debug, Deserialize, PartialEq)]
pub struct Disc {
    pub number: u32,
    pub tracks: Vec<Track>,
}

#[derive(Clone, Debug, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Track {
    pub id: String,
    pub number: Option<u32>,
    pub name: String,
    pub artist: Option<String>,
    pub duration_sec: Option<u32>,
}

#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum TitleKind {
    Film,
    Show,
}

#[derive(Clone, Debug, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct WatchingItem {
    pub kind: TitleKind,
    pub title_id: String,
    pub play_id: String,
    /// As on an episode.
    pub file_id: Option<String>,
    pub name: String,
    pub episode: Option<WatchingEpisode>,
    pub progress: Option<Progress>,
    pub picture: Option<String>,
}

#[derive(Clone, Debug, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct WatchingEpisode {
    pub season: u32,
    pub number: u32,
    pub name: Option<String>,
    pub several_seasons: bool,
}

/// A file the server found no title for, or no episode number.
#[derive(Clone, Debug, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct UnnamedFile {
    pub id: String,
    pub path: String,
    pub size_bytes: u64,
    pub library: LibraryInfo,
    /// Why it has no title.
    pub problem: Option<String>,
    pub guess: Option<Guess>,
}

/// What the server read from the name of a file.
#[derive(Clone, Debug, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Guess {
    pub name: String,
    /// Known when only the episode number is missing.
    pub imdb_id: Option<String>,
    pub season: Option<u32>,
    pub episode: Option<u32>,
}

/// A title of the catalogue that a file may be.
#[derive(Clone, Debug, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Candidate {
    pub imdb_id: String,
    pub name: String,
    pub year: Option<i32>,
    pub picture: Option<String>,
}
