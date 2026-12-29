//! What the boxes below the list of the Server pages tell.

use crate::{Shelf, dates};
use lms_api::{LibraryDetails, Person};

/// The room that one kind of media takes up, in all libraries.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct StoragePart {
    pub shelf: Shelf,
    pub bytes: u64,
}

/// By kind, without those there is nothing of.
pub fn storage(libraries: &[LibraryDetails]) -> Vec<StoragePart> {
    let parts = Shelf::ALL.into_iter().map(|shelf| {
        let bytes = libraries.iter().map(|library| bytes_of(library, shelf));
        StoragePart {
            shelf,
            bytes: bytes.sum(),
        }
    });
    parts.filter(|part| part.bytes > 0).collect()
}

fn bytes_of(library: &LibraryDetails, shelf: Shelf) -> u64 {
    match (library.bytes_by_kind, shelf) {
        (Some(bytes), Shelf::Films) => bytes.movies,
        (Some(bytes), Shelf::Shows) => bytes.shows,
        (Some(bytes), Shelf::Videos) => bytes.videos,
        (Some(bytes), Shelf::Music) => bytes.music,
        (None, _) if Shelf::of(library.kind) == shelf => library.bytes,
        (None, _) => 0,
    }
}

/// Who used the server today, the last one first.
pub fn here_today(people: &[Person]) -> Vec<&Person> {
    let mut here: Vec<_> = people
        .iter()
        .filter(|person| {
            person
                .last_active_at
                .as_deref()
                .is_some_and(dates::is_today)
        })
        .collect();
    // All these times are written alike and in UTC, so they sort as text.
    here.sort_by(|one, other| other.last_active_at.cmp(&one.last_active_at));
    here
}

#[cfg(test)]
mod tests {
    use super::*;
    use jiff::{Timestamp, ToSpan};
    use lms_api::{BytesByKind, LibraryKind, Role};

    fn library(kind: LibraryKind, bytes: u64) -> LibraryDetails {
        LibraryDetails {
            id: "one".into(),
            name: "One".into(),
            kind,
            folders: Vec::new(),
            closed_folders: Vec::new(),
            files: 1,
            bytes,
            bytes_by_kind: None,
            titles: 1,
            unmatched: 0,
            overlaps: Vec::new(),
            last_scan_at: None,
            last_scan_error: None,
            scan: None,
        }
    }

    fn person(name: &str, last_active_at: Option<Timestamp>) -> Person {
        Person {
            id: name.into(),
            name: name.into(),
            role: Role::Member,
            all_libraries: true,
            library_ids: Vec::new(),
            password_set: true,
            invite_expires_at: None,
            last_active_at: last_active_at.map(|time| format!("{time:.3}")),
        }
    }

    #[test]
    fn adds_up_the_libraries_of_a_kind() {
        let libraries = [
            library(LibraryKind::Music, 5),
            library(LibraryKind::Movies, 100),
            library(LibraryKind::Shows, 0),
            library(LibraryKind::Movies, 20),
        ];
        let expected = [(Shelf::Films, 120), (Shelf::Music, 5)];
        let expected = expected.map(|(shelf, bytes)| StoragePart { shelf, bytes });
        assert_eq!(storage(&libraries), expected);
        assert!(storage(&[]).is_empty());
    }

    #[test]
    fn counts_shows_in_a_library_of_films_as_shows() {
        let mut mixed = library(LibraryKind::Movies, 150);
        mixed.bytes_by_kind = Some(BytesByKind {
            movies: 100,
            shows: 40,
            videos: 10,
            music: 0,
        });
        let expected = [(Shelf::Films, 100), (Shelf::Shows, 40), (Shelf::Videos, 10)];
        let expected = expected.map(|(shelf, bytes)| StoragePart { shelf, bytes });
        assert_eq!(storage(&[mixed]), expected);
    }

    #[test]
    fn puts_the_last_one_here_first() {
        let now = Timestamp::now();
        let people = [
            person("Earlier", Some(now - 5.milliseconds())),
            person("Never", None),
            person("Last week", Some(now - 168.hours())),
            person("Now", Some(now)),
        ];
        let names: Vec<_> = here_today(&people)
            .iter()
            .map(|person| person.name.as_str())
            .collect();
        assert_eq!(names, ["Now", "Earlier"]);
    }
}
