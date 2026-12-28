//! What a folder suggests about the library it becomes.

use crate::words;
use lms_api::{FolderCounts, LibraryKind};

/// This many files that look like episodes make a folder one of shows.
const FEWEST_EPISODES: f64 = 2.0;
const EPISODE_SHARE: f64 = 0.3;
/// A name this short is likely an abbreviation, as in `tv`.
const ABBREVIATION_LENGTH: usize = 3;

pub fn suggested_kind(counts: FolderCounts) -> LibraryKind {
    if counts.audio > counts.videos {
        return LibraryKind::Music;
    }
    let enough = FEWEST_EPISODES.max(counts.videos as f64 * EPISODE_SHARE);
    if counts.episodes as f64 >= enough {
        LibraryKind::Shows
    } else {
        LibraryKind::Movies
    }
}

/// `home_videos` becomes `Home Videos`.
pub fn suggested_name(folder: &str) -> String {
    if folder.chars().count() <= ABBREVIATION_LENGTH {
        return folder.to_uppercase();
    }
    let mut name = String::new();
    let mut starts_word = true;
    for letter in folder.chars() {
        if starts_word {
            name.extend(letter.to_uppercase());
        } else {
            name.push(letter);
        }
        starts_word = letter.is_whitespace() || letter == '_' || letter == '-';
    }
    name.replace('_', " ")
}

/// The last part of a path, whichever separator its server uses. A drive keeps its name.
pub fn folder_name(path: &str) -> &str {
    let mut parts = path.split(['/', '\\']).filter(|part| !part.is_empty());
    parts.next_back().unwrap_or(path)
}

/// `212 videos`, `12 videos, 480 songs`, or that there is nothing to play.
pub fn holds(counts: FolderCounts) -> String {
    let more = if counts.complete { "" } else { "+" };
    let kinds = [
        (counts.videos, "video", "videos"),
        (counts.audio, "song", "songs"),
    ];
    let parts: Vec<_> = kinds
        .into_iter()
        .filter(|(number, ..)| *number > 0)
        .map(|(number, one, several)| {
            let name = if number == 1 && more.is_empty() {
                one
            } else {
                several
            };
            format!("{}{more} {name}", words::count(number))
        })
        .collect();
    if parts.is_empty() {
        return "No videos or music".into();
    }
    parts.join(", ")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn counts(videos: usize, audio: usize, episodes: usize) -> FolderCounts {
        FolderCounts {
            videos,
            audio,
            episodes,
            complete: true,
        }
    }

    #[test]
    fn suggests_a_kind_from_the_files() {
        assert_eq!(suggested_kind(counts(3, 40, 0)), LibraryKind::Music);
        assert_eq!(suggested_kind(counts(20, 0, 7)), LibraryKind::Shows);
        assert_eq!(suggested_kind(counts(20, 0, 5)), LibraryKind::Movies);
        assert_eq!(suggested_kind(counts(1, 0, 1)), LibraryKind::Movies);
        assert_eq!(suggested_kind(counts(0, 0, 0)), LibraryKind::Movies);
    }

    #[test]
    fn suggests_a_name_from_the_folder() {
        assert_eq!(suggested_name("home_videos"), "Home Videos");
        assert_eq!(suggested_name("tv"), "TV");
        assert_eq!(suggested_name("Films (4K)"), "Films (4K)");
        assert_eq!(suggested_name("élan vital"), "Élan Vital");
    }

    #[test]
    fn names_the_last_part_of_a_path() {
        assert_eq!(folder_name("/media/films"), "films");
        assert_eq!(folder_name(r"D:\Media\Films\"), "Films");
        assert_eq!(folder_name(r"D:\"), "D:");
    }

    #[test]
    fn says_what_a_folder_holds() {
        assert_eq!(holds(counts(1, 0, 0)), "1 video");
        assert_eq!(holds(counts(1212, 3, 0)), "1,212 videos, 3 songs");
        assert_eq!(holds(counts(0, 0, 0)), "No videos or music");
        let unfinished = FolderCounts {
            complete: false,
            ..counts(500, 0, 0)
        };
        assert_eq!(holds(unfinished), "500+ videos");
    }
}
