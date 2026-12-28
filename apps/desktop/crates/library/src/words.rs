//! Sizes, lengths and counts as people read them.

use lms_api::{EpisodeCount, FilmPage, Progress, ShowPage, Totals, WatchingItem};

const SEPARATOR: &str = " · ";

/// The parts that are known, with a dot between them.
pub fn joined(parts: impl IntoIterator<Item = Option<String>>) -> String {
    let known: Vec<_> = parts
        .into_iter()
        .flatten()
        .filter(|part| !part.is_empty())
        .collect();
    known.join(SEPARATOR)
}

/// `61.2 GB`, `678 GB`, `1.4 TB`. In steps of 1000, as the console counts.
pub fn size(bytes: u64) -> String {
    let (unit, name) = match bytes {
        0 => return "0".into(),
        1..1_000_000 => return format!("{} KB", bytes.div_ceil(1000)),
        1_000_000..1_000_000_000 => (1e6, "MB"),
        1_000_000_000..1_000_000_000_000 => (1e9, "GB"),
        _ => (1e12, "TB"),
    };
    let amount = bytes as f64 / unit;
    if name == "MB" || amount >= 100.0 {
        format!("{amount:.0} {name}")
    } else {
        format!("{amount:.1} {name}")
    }
}

/// `2 h 33 min`, or `51 min`. Never less than a minute.
pub fn length(seconds: u32) -> String {
    let minutes = ((f64::from(seconds) / 60.0).round() as u32).max(1);
    match (minutes / 60, minutes % 60) {
        (0, minutes) => format!("{minutes} min"),
        (hours, 0) => format!("{hours} h"),
        (hours, minutes) => format!("{hours} h {minutes} min"),
    }
}

/// `3:05`, as songs and clips are written.
pub fn clip_length(seconds: u32) -> String {
    let (hours, minutes, seconds) = (seconds / 3600, seconds / 60 % 60, seconds % 60);
    if hours > 0 {
        format!("{hours}:{minutes:02}:{seconds:02}")
    } else {
        format!("{minutes}:{seconds:02}")
    }
}

/// `12,480`.
pub fn count(number: usize) -> String {
    let digits = number.to_string();
    let mut text = String::new();
    for (index, digit) in digits.chars().enumerate() {
        if index > 0 && (digits.len() - index).is_multiple_of(3) {
            text.push(',');
        }
        text.push(digit);
    }
    text
}

/// `3 files`, `1 file`.
pub fn counted(number: usize, one: &str, several: &str) -> String {
    format!(
        "{} {}",
        count(number),
        if number == 1 { one } else { several }
    )
}

/// `184 films · 12 shows · 640 episodes · 4.2 TB`, leaving out what there is none of.
pub fn holdings(totals: Totals) -> String {
    let kinds = [
        (totals.films, "film", "films"),
        (totals.shows, "show", "shows"),
        (totals.episodes, "episode", "episodes"),
        (totals.videos, "video", "videos"),
        (totals.albums, "album", "albums"),
        (totals.tracks, "song", "songs"),
    ];
    let held = kinds.map(|(number, one, several)| {
        let has_any = number > 0;
        has_any.then(|| counted(number, one, several))
    });
    let has_files = totals.bytes > 0;
    joined(
        held.into_iter()
            .chain([has_files.then(|| size(totals.bytes))]),
    )
}

/// `8 of 12 episodes`, or `10 episodes` when none is missing.
pub fn episode_count(episodes: EpisodeCount) -> String {
    let EpisodeCount { held, aired } = episodes;
    if aired > held {
        return format!("{held} of {aired} episodes");
    }
    format!("{held} {}", if held == 1 { "episode" } else { "episodes" })
}

/// `3 files need a name`.
pub fn files_need_a_name(files: usize) -> String {
    let files_need = if files == 1 {
        "file needs"
    } else {
        "files need"
    };
    format!("{} {files_need} a name", count(files))
}

/// `41 min left` for something stopped halfway, else nothing.
pub fn time_left(progress: Option<Progress>) -> Option<String> {
    let progress = progress.filter(|progress| !progress.watched && progress.position_sec > 0.0)?;
    let left = (progress.duration_sec - progress.position_sec).max(0.0);
    Some(format!("{} left", length(left.round() as u32)))
}

/// How much has been watched, from 0 to 1, for something stopped halfway.
pub fn watching_share(progress: Option<Progress>) -> Option<f32> {
    let progress = progress.filter(|progress| !progress.watched && progress.position_sec > 0.0)?;
    Some((progress.position_sec / progress.duration_sec).min(1.0) as f32)
}

/// The line under a title of Continue watching.
pub fn watching_line(item: &WatchingItem) -> String {
    let left = time_left(item.progress);
    let Some(episode) = &item.episode else {
        return left.unwrap_or_default();
    };
    let which = episode_label(episode.season, episode.number, episode.several_seasons);
    joined([Some(which), left.or_else(|| episode.name.clone())])
}

/// `Episode 4`, or `S2 E4` for a show with several seasons.
pub fn episode_label(season: u32, number: u32, several_seasons: bool) -> String {
    if several_seasons {
        format!("S{season} E{number}")
    } else {
        format!("Episode {number}")
    }
}

/// The second line of a film page.
pub fn film_line(film: &FilmPage) -> String {
    joined([
        film.year.map(|year| year.to_string()),
        film.duration_sec.map(length),
        Some(film.genres.join(", ")),
    ])
}

/// The second line of a show page.
pub fn show_line(show: &ShowPage) -> String {
    joined([
        show.year.map(|year| year.to_string()),
        Some(show.genres.join(", ")),
        Some(episode_count(show.episodes)),
    ])
}

#[cfg(test)]
mod tests {
    use super::*;
    use lms_api::{TitleKind, WatchingEpisode};

    fn progress(position_sec: f64, watched: bool) -> Option<Progress> {
        Some(Progress {
            position_sec,
            duration_sec: 3000.0,
            watched,
        })
    }

    #[test]
    fn writes_sizes() {
        let cases = [
            (0, "0"),
            (1, "1 KB"),
            (999_999, "1000 KB"),
            (45_600_000, "46 MB"),
            (61_249_000_000, "61.2 GB"),
            (678_400_000_000, "678 GB"),
            (1_440_000_000_000, "1.4 TB"),
        ];
        for (bytes, text) in cases {
            assert_eq!(size(bytes), text);
        }
    }

    #[test]
    fn writes_lengths() {
        assert_eq!(length(9180), "2 h 33 min");
        assert_eq!(length(7200), "2 h");
        assert_eq!(length(10), "1 min");
        assert_eq!(length(3599), "1 h");
        assert_eq!(clip_length(185), "3:05");
        assert_eq!(clip_length(3725), "1:02:05");
    }

    #[test]
    fn writes_counts() {
        assert_eq!(count(33), "33");
        assert_eq!(count(12_480), "12,480");
        assert_eq!(count(100_000), "100,000");
        assert_eq!(
            episode_count(EpisodeCount { held: 8, aired: 12 }),
            "8 of 12 episodes"
        );
        assert_eq!(
            episode_count(EpisodeCount { held: 1, aired: 1 }),
            "1 episode"
        );
    }

    #[test]
    fn tells_what_is_left() {
        assert_eq!(
            time_left(progress(600.0, false)).as_deref(),
            Some("40 min left")
        );
        assert_eq!(time_left(progress(0.0, false)), None);
        assert_eq!(time_left(progress(600.0, true)), None);
    }

    #[test]
    fn describes_what_is_being_watched() {
        let mut item = WatchingItem {
            kind: TitleKind::Show,
            is_video: false,
            title_id: "a".into(),
            play_id: "b".into(),
            file_id: None,
            name: "Northbound".into(),
            episode: Some(WatchingEpisode {
                season: 2,
                number: 6,
                name: Some("The Licorice Kid".into()),
                several_seasons: false,
            }),
            progress: None,
            picture: None,
        };
        assert_eq!(watching_line(&item), "Episode 6 · The Licorice Kid");
        item.progress = progress(600.0, false);
        item.episode.as_mut().unwrap().several_seasons = true;
        assert_eq!(watching_line(&item), "S2 E6 · 40 min left");
        item.episode = None;
        assert_eq!(watching_line(&item), "40 min left");
    }
}
