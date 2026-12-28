//! Files the server found no title for: what is known about them, and what a person types to
//! find the title.

use crate::Shelf;
use lms_api::{EpisodeNumber, FilmPage, TitleKind, UnnamedFile};
use std::ops::RangeInclusive;

/// The digits of an IMDb ID, after its `tt`.
const ID_DIGITS: RangeInclusive<usize> = 5..=10;
/// The highest numbers the server takes.
const LAST_SEASON: u32 = 999;
const LAST_EPISODE: u32 = 9999;

/// A file on its way to getting its title.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FileToName {
    pub id: String,
    pub name: String,
    pub folder: Option<String>,
    pub size_bytes: u64,
    pub kind: TitleKind,
    /// What to search for before anything is typed.
    pub first_search: String,
    pub season: Option<u32>,
    pub episode: Option<u32>,
    /// Set when only the episode number is missing.
    pub known_title: Option<KnownTitle>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct KnownTitle {
    pub imdb_id: String,
    pub name: String,
}

impl FileToName {
    pub fn waiting(file: &UnnamedFile) -> Self {
        let (folder, name) = match file.path.rfind(['/', '\\']) {
            Some(end) => (Some(&file.path[..end]), &file.path[end + 1..]),
            None => (None, &file.path[..]),
        };
        let guess = file.guess.as_ref();
        let known_title = guess
            .filter(|guess| guess.episode.is_none())
            .and_then(|guess| {
                Some(KnownTitle {
                    imdb_id: guess.imdb_id.clone()?,
                    name: guess.name.clone(),
                })
            });
        let is_show = Shelf::of_file(file) == Shelf::Shows;

        Self {
            id: file.id.clone(),
            name: name.to_owned(),
            folder: folder.map(str::to_owned),
            size_bytes: file.size_bytes,
            kind: if is_show {
                TitleKind::Show
            } else {
                TitleKind::Film
            },
            first_search: guess.map_or_else(|| words_of(name), |guess| guess.name.clone()),
            season: guess.and_then(|guess| guess.season),
            episode: guess.and_then(|guess| guess.episode),
            known_title: known_title.filter(|_| is_show),
        }
    }

    /// The file of a film that has the wrong title, or of a video that may be a film or an
    /// episode. Its other files follow it.
    pub fn of_film(film: &FilmPage) -> Option<Self> {
        let file = film.files.first()?;
        let find_as = film.find_as.as_ref();
        Some(Self {
            id: file.id.clone(),
            name: file.name.clone(),
            folder: file.folder.clone(),
            size_bytes: file.size_bytes,
            kind: find_as.map_or(TitleKind::Film, |find_as| find_as.kind),
            first_search: find_as.map_or(&film.name, |find_as| &find_as.name).clone(),
            season: find_as.and_then(|find_as| find_as.season),
            episode: None,
            known_title: None,
        })
    }
}

/// A file name without its ending, with spaces where files often have other signs.
fn words_of(file_name: &str) -> String {
    let stem = file_name
        .rsplit_once('.')
        .map_or(file_name, |(stem, _)| stem);
    let spaced = stem.replace(['.', '_'], " ");
    spaced.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// What to look for in the catalogue.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TitleSearch {
    /// Names one title, so there is nothing to search.
    Id(String),
    Words(String),
}

impl TitleSearch {
    /// `first` is used until something is typed.
    pub fn new(typed: &str, first: &str) -> Self {
        let typed = typed.trim();
        if is_imdb_id(typed) {
            return Self::Id(typed.to_owned());
        }
        let words = if typed.is_empty() { first } else { typed };
        Self::Words(words.to_owned())
    }
}

fn is_imdb_id(text: &str) -> bool {
    text.strip_prefix("tt").is_some_and(|digits| {
        ID_DIGITS.contains(&digits.len()) && digits.bytes().all(|digit| digit.is_ascii_digit())
    })
}

/// The numbers as typed, when both are ones an episode can have.
pub fn episode_number(season: &str, episode: &str) -> Option<EpisodeNumber> {
    let number = |text: &str, last: u32| {
        let number = text.trim().parse().ok()?;
        (number <= last).then_some(number)
    };
    Some(EpisodeNumber {
        season: number(season, LAST_SEASON)?,
        episode: number(episode, LAST_EPISODE)?,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use lms_api::{Guess, LibraryInfo, LibraryKind};

    fn unnamed(path: &str, kind: LibraryKind, guess: Option<Guess>) -> UnnamedFile {
        UnnamedFile {
            id: "File1".into(),
            path: path.into(),
            size_bytes: 700,
            library: LibraryInfo {
                id: "Library1".into(),
                name: "Library".into(),
                kind,
            },
            problem: None,
            guess,
        }
    }

    fn guess(imdb_id: Option<&str>, episode: Option<u32>) -> Guess {
        Guess {
            kind: None,
            name: "Northbound".into(),
            imdb_id: imdb_id.map(str::to_owned),
            season: Some(2),
            episode,
        }
    }

    #[test]
    fn splits_the_folder_from_the_name() {
        let file = unnamed(
            "/media/films/new/some_film.2021.mkv",
            LibraryKind::Movies,
            None,
        );
        let file = FileToName::waiting(&file);
        assert_eq!(file.name, "some_film.2021.mkv");
        assert_eq!(file.folder.as_deref(), Some("/media/films/new"));
        assert_eq!(file.first_search, "some film 2021");
        assert_eq!(file.kind, TitleKind::Film);
    }

    #[test]
    fn asks_only_for_the_episode_when_the_show_is_known() {
        let known = |guess| {
            let file = unnamed("/media/tv/a.mkv", LibraryKind::Shows, Some(guess));
            FileToName::waiting(&file).known_title.is_some()
        };
        assert!(known(guess(Some("tt1000002"), None)));
        assert!(!known(guess(None, None)));
        assert!(!known(guess(Some("tt1000002"), Some(3))));
    }

    #[test]
    fn takes_an_episode_among_films_for_one() {
        let kind = |kind| {
            let guess = Guess {
                kind,
                ..guess(None, Some(3))
            };
            let file = unnamed("/media/films/a.mkv", LibraryKind::Movies, Some(guess));
            FileToName::waiting(&file).kind
        };
        assert_eq!(kind(Some(TitleKind::Show)), TitleKind::Show);
        assert_eq!(kind(Some(TitleKind::Film)), TitleKind::Film);
        assert_eq!(kind(None), TitleKind::Film);
    }

    #[test]
    fn knows_an_id_from_a_title() {
        let search = |typed| TitleSearch::new(typed, "Metropolis");
        assert_eq!(search(" tt0013427 "), TitleSearch::Id("tt0013427".into()));
        assert_eq!(search("tt12"), TitleSearch::Words("tt12".into()));
        assert_eq!(search("ttitle123"), TitleSearch::Words("ttitle123".into()));
        assert_eq!(search("  "), TitleSearch::Words("Metropolis".into()));
    }

    #[test]
    fn takes_only_numbers_an_episode_can_have() {
        let special = EpisodeNumber {
            season: 0,
            episode: 3,
        };
        assert_eq!(episode_number("0", " 3 "), Some(special));
        for (season, episode) in [("", "3"), ("1", ""), ("1", "x"), ("1000", "1"), ("1", "-2")] {
            assert_eq!(episode_number(season, episode), None);
        }
    }
}
