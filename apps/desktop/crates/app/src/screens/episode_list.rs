//! The episodes of a season on a show page, one below the other.

use crate::{
    controls::{Artwork, CELL_SIDE, Shape, key_stop, progress_bar, spoken_line},
    state::Pictures,
    theme::Palette,
};
use gpui_kit::{
    App, ClickEvent, Div, Entity, FontWeight, IntoElement, Role, SharedString, Stateful, Window,
    div, prelude::*, px,
};
use lms_api::{Episode, NextEpisode, Season};
use lms_library::{EpisodeRow, EpisodeState, episode_rows, words};

const STILL_WIDTH: f32 = 150.0;
const GAP: f32 = 20.0;
const ROW_SIDE: f32 = 10.0;
/// For a row without a picture.
const LEAST_ROW: f32 = 52.0;
/// Wide enough for `1 h 12 min left`.
const STATE_WIDTH: f32 = 110.0;
const DESCRIPTION_WIDTH: f32 = 600.0;
const DESCRIPTION_LINES: usize = 2;
const RING_RADIUS: f32 = 4.0;

/// How the rows of one season look.
#[derive(Clone, Copy)]
struct RowLook {
    /// A season without any pictures doesn't keep room for them.
    has_pictures: bool,
    palette: Palette,
}

/// `play` makes what a click on an episode does.
pub fn episode_list<P>(
    season: &Season,
    next: Option<NextEpisode>,
    pictures: &Entity<Pictures>,
    palette: Palette,
    play: impl Fn(&Episode) -> P,
) -> Stateful<Div>
where
    P: Fn(&ClickEvent, &mut Window, &mut App) + 'static,
{
    let mut held = season.episodes.iter().filter(|episode| episode.held);
    let look = RowLook {
        has_pictures: held.any(|episode| episode.picture.is_some()),
        palette,
    };
    let rows = episode_rows(season, next);
    let last = rows.len().saturating_sub(1);
    let rows = rows.iter().enumerate().map(|(index, row)| {
        let line = match row {
            EpisodeRow::Held { episode, state } => {
                let line = held_line(row.title(), episode, state, pictures, look);
                let line = line.on_click(play(episode));
                key_stop(line, RING_RADIUS, palette)
                    .ring_inside()
                    .into_any_element()
            }
            EpisodeRow::Missing { .. } => missing_line(row.title(), look).into_any_element(),
        };
        div()
            .border_color(palette.line)
            .when(index < last, |place| place.border_b_1())
            .child(line)
    });

    div()
        .id("Episodes")
        .role(Role::Group)
        .aria_label("Episodes")
        .children(rows.collect::<Vec<_>>())
}

fn held_line(
    title: String,
    episode: &Episode,
    state: &EpisodeState,
    pictures: &Entity<Pictures>,
    look: RowLook,
) -> Stateful<Div> {
    let palette = look.palette;
    let length = episode.duration_sec.map(words::length).unwrap_or_default();
    let label = spoken_line([&title, state.text(), &length]);
    let still = look
        .has_pictures
        .then(|| still(episode, &title, pictures, palette));
    line()
        .id(SharedString::from(episode.play_id.clone()))
        .role(Role::Button)
        .aria_label(format!("Play {label}"))
        .cursor_pointer()
        .hover(|row| row.bg(palette.up))
        .children(still)
        .child(about(title, episode.overview.clone(), palette))
        .child(how_far(length, state, palette))
}

fn missing_line(title: String, look: RowLook) -> impl IntoElement {
    let id = SharedString::from(title.clone());
    let before = if look.has_pictures {
        STILL_WIDTH + GAP
    } else {
        0.
    };
    line()
        .id(id)
        .role(Role::ListItem)
        .aria_label(title.clone())
        .text_color(look.palette.ink3)
        .child(div().ml(px(before)).truncate().child(title))
}

/// A row whose picture lines up with the page. The hover reaches a little past it.
fn line() -> Div {
    div()
        .mx(px(-CELL_SIDE))
        .min_h(px(LEAST_ROW))
        .px(px(CELL_SIDE))
        .py(px(ROW_SIDE))
        .flex()
        .items_center()
        .gap(px(GAP))
}

fn still(
    episode: &Episode,
    title: &str,
    pictures: &Entity<Pictures>,
    palette: Palette,
) -> impl IntoElement + use<> {
    let address = episode.picture.clone();
    let name = title.to_owned();
    let picture = Artwork::new(pictures, address, name, Shape::Wide, STILL_WIDTH, palette);
    let watched = words::watching_share(episode.progress);
    div()
        .relative()
        .flex_none()
        .child(picture)
        .children(watched.map(progress_bar))
}

fn about(title: String, overview: Option<String>, palette: Palette) -> Div {
    let overview = overview.map(|overview| {
        div()
            .mt(px(3.))
            .max_w(px(DESCRIPTION_WIDTH))
            .line_clamp(DESCRIPTION_LINES)
            .text_ellipsis()
            .text_color(palette.ink3)
            .child(overview)
    });
    div()
        .flex_1()
        .min_w_0()
        .child(
            div()
                .truncate()
                .font_weight(FontWeight::SEMIBOLD)
                .child(title),
        )
        .children(overview)
}

/// How long the episode is, and below it whether it was watched.
fn how_far(length: String, state: &EpisodeState, palette: Palette) -> Div {
    let ink = match state {
        EpisodeState::Next | EpisodeState::Started(_) => palette.ink,
        EpisodeState::Watched | EpisodeState::Unwatched => palette.ink3,
    };
    let state = state.text();
    div()
        .w(px(STATE_WIDTH))
        .flex_none()
        .text_right()
        .text_color(palette.ink3)
        .child(length)
        .when(!state.is_empty(), |place| {
            place.child(div().text_color(ink).child(state.to_owned()))
        })
}
