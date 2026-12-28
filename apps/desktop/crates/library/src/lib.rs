//! The rules of the app that need no interface: what is listed in which order, how things are
//! put into words, which colour a page takes and where an arrow key leads.

mod colour;
mod episodes;
mod glide;
mod grid;
mod links;
mod naming;
mod search;
mod sort;
mod titles;
pub mod words;

pub use colour::{ArtworkColour, PageColour};
pub use episodes::{EpisodeRow, EpisodeState, episode_rows, season_name};
pub use glide::Glide;
pub use grid::{Direction, Fit, Row, Spot, step};
pub use links::{album_link, episode_link, film_link};
pub use naming::{FileToName, KnownTitle, TitleSearch, episode_number};
pub use search::SearchText;
pub use sort::Sort;
pub use titles::{Shelf, Shelves, Title, more_in_genre};
