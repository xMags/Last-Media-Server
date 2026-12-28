use crate::words;
use lms_api::{Episode, NextEpisode, Season};

/// One line of a season: an episode, or a gap where the owner has no files.
#[derive(Clone, Debug, PartialEq)]
pub enum EpisodeRow<'a> {
    Held {
        episode: &'a Episode,
        state: EpisodeState,
    },
    Missing {
        first: u32,
        last: u32,
    },
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum EpisodeState {
    Unwatched,
    Next,
    /// How much is left, in words.
    Started(String),
    Watched,
}

impl EpisodeState {
    pub fn text(&self) -> &str {
        match self {
            Self::Unwatched => "",
            Self::Next => "Next",
            Self::Started(left) => left,
            Self::Watched => "Watched",
        }
    }
}

impl EpisodeRow<'_> {
    /// `2. Half Loop`, or which episodes the owner has no files of.
    pub fn title(&self) -> String {
        match self {
            Self::Held { episode, .. } => match &episode.name {
                Some(name) => format!("{}. {name}", episode.number),
                None => format!("Episode {}", episode.number),
            },
            Self::Missing { first, last } if first == last => {
                format!("Episode {first} is not in your folders")
            }
            Self::Missing { first, last } => {
                format!("Episodes {first}–{last} are not in your folders")
            }
        }
    }
}

/// The lines of a season, with neighbouring episodes that have no file drawn together.
pub fn episode_rows(season: &Season, next: Option<NextEpisode>) -> Vec<EpisodeRow<'_>> {
    let mut rows = Vec::with_capacity(season.episodes.len());
    for episode in &season.episodes {
        if episode.held {
            let is_next = next
                .is_some_and(|next| (next.season, next.episode) == (season.number, episode.number));
            rows.push(EpisodeRow::Held {
                episode,
                state: state_of(episode, is_next),
            });
            continue;
        }
        if let Some(EpisodeRow::Missing { last, .. }) = rows.last_mut()
            && *last + 1 == episode.number
        {
            *last = episode.number;
        } else {
            rows.push(EpisodeRow::Missing {
                first: episode.number,
                last: episode.number,
            });
        }
    }
    rows
}

pub fn season_name(number: u32) -> String {
    if number == 0 {
        "Specials".into()
    } else {
        format!("Season {number}")
    }
}

fn state_of(episode: &Episode, is_next: bool) -> EpisodeState {
    if let Some(left) = words::time_left(episode.progress) {
        return EpisodeState::Started(left);
    }
    if is_next {
        return EpisodeState::Next;
    }
    if episode.progress.is_some_and(|progress| progress.watched) {
        return EpisodeState::Watched;
    }
    EpisodeState::Unwatched
}

#[cfg(test)]
mod tests {
    use super::*;
    use lms_api::Progress;

    fn episode(number: u32, held: bool, position_sec: f64, watched: bool) -> Episode {
        Episode {
            number,
            play_id: format!("tt1:1:{number}"),
            file_id: None,
            name: None,
            overview: None,
            duration_sec: Some(1800),
            picture: None,
            held,
            progress: (watched || position_sec > 0.0).then_some(Progress {
                position_sec,
                duration_sec: 1800.0,
                watched,
            }),
        }
    }

    #[test]
    fn draws_gaps_together() {
        let pilot = Episode {
            name: Some("Pilot".into()),
            ..episode(1, true, 0.0, true)
        };
        let season = Season {
            number: 1,
            episodes: vec![
                pilot,
                episode(2, false, 0.0, false),
                episode(3, false, 0.0, false),
                episode(5, false, 0.0, false),
                episode(6, true, 540.0, false),
                episode(7, true, 0.0, false),
                episode(8, true, 0.0, false),
            ],
        };
        let rows = episode_rows(
            &season,
            Some(NextEpisode {
                season: 1,
                episode: 7,
            }),
        );

        let titles: Vec<_> = rows.iter().map(EpisodeRow::title).collect();
        assert_eq!(
            titles,
            [
                "1. Pilot",
                "Episodes 2–3 are not in your folders",
                "Episode 5 is not in your folders",
                "Episode 6",
                "Episode 7",
                "Episode 8",
            ]
        );

        let states: Vec<_> = rows
            .iter()
            .filter_map(|row| match row {
                EpisodeRow::Held { state, .. } => Some(state.text()),
                EpisodeRow::Missing { .. } => None,
            })
            .collect();
        assert_eq!(states, ["Watched", "21 min left", "Next", ""]);
    }

    #[test]
    fn marks_next_only_in_its_own_season() {
        let season = Season {
            number: 2,
            episodes: vec![episode(7, true, 0.0, false)],
        };
        let rows = episode_rows(
            &season,
            Some(NextEpisode {
                season: 1,
                episode: 7,
            }),
        );
        assert!(matches!(
            &rows[0],
            EpisodeRow::Held {
                state: EpisodeState::Unwatched,
                ..
            }
        ));
    }
}
