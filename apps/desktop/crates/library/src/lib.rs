//! The rules of the app that need no interface: what is listed in which order, how things are
//! put into words, which colour a page takes and where an arrow key leads.

mod colour;
mod countries;
pub mod dates;
mod episodes;
pub mod folders;
mod glance;
mod glide;
mod grid;
mod links;
mod naming;
pub mod outside;
mod scans;
mod search;
mod server_status;
mod sort;
mod titles;
pub mod words;

pub use colour::{ArtworkColour, PageColour};
pub use countries::COUNTRIES;
pub use episodes::{EpisodeRow, EpisodeState, episode_rows, season_name};
pub use glance::{StoragePart, here_today, storage};
pub use glide::Glide;
pub use grid::{Direction, FilledRow, Fit, Row, Spot, fill_rows, step};
pub use links::{album_link, episode_link, film_link};
pub use naming::{FileToName, KnownTitle, TitleSearch, episode_number};
pub use scans::{ScanState, scan_line, scan_state};
pub use search::SearchText;
pub use server_status::{
    ServerStatus, Tone, add_ons_status, libraries_status, outside_status, people_status,
    settings_status,
};
pub use sort::Sort;
pub use titles::{Shelf, Shelves, Title, more_in_genre};
