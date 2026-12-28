//! The boxes below the list of the Server pages: how full the server is and who was here.

use crate::{
    controls::{said, spoken_line},
    theme::{Palette, TypeScale},
};
use gpui_kit::{
    Div, FontWeight, Rgba, Role, SharedString, Stateful, div, prelude::*, px, relative,
};
use lms_api::Person;
use lms_library::{StoragePart, dates, words};

/// How strong the ink is for each part of the bar, in the order of the shelves.
const PART_STRENGTHS: [f32; 4] = [1.0, 0.62, 0.38, 0.2];
/// Enough for the smallest part to be seen.
const LEAST_PART_WIDTH: f32 = 3.0;
const MOST_PEOPLE: usize = 3;

/// A bar with the part each kind of library takes, and their sizes below it.
pub fn storage_box(parts: &[StoragePart], palette: Palette) -> Stateful<Div> {
    let total: u64 = parts.iter().map(|part| part.bytes).sum();
    let bar = parts.iter().map(|part| {
        div()
            .h_full()
            .w(relative(part.bytes as f32 / total as f32))
            .min_w(px(LEAST_PART_WIDTH))
            .bg(part_ink(part, palette))
    });
    let rows = parts.iter().map(|part| {
        let mark = div()
            .size(px(7.))
            .flex_none()
            .rounded(px(2.))
            .bg(part_ink(part, palette));
        row(part.shelf.name(), words::size(part.bytes), mark, palette)
    });
    glance_box("Storage", Some(words::size(total)), palette)
        .child(
            div()
                .h(px(6.))
                .mt(px(8.))
                .mb(px(6.))
                .flex()
                .gap(px(2.))
                .rounded(px(3.))
                .overflow_hidden()
                .children(bar),
        )
        .children(rows)
}

pub fn here_today_box(people: &[&Person], palette: Palette) -> Stateful<Div> {
    let more = people.len().saturating_sub(MOST_PEOPLE);
    let more = (more > 0).then(|| format!("and {more} more"));
    let rows = people.iter().take(MOST_PEOPLE).map(|person| {
        let when = dates::when(person.last_active_at.as_deref());
        row(&person.name, when, initial(&person.name, palette), palette).h(px(30.))
    });
    glance_box("Here today", None, palette)
        .child(div().pt(px(4.)).children(rows))
        .children(more.map(|more| {
            div()
                .pt(px(2.))
                .text_caption()
                .text_color(palette.ink3)
                .child(said(more))
        }))
}

fn part_ink(part: &StoragePart, palette: Palette) -> Rgba {
    Rgba {
        a: PART_STRENGTHS[part.shelf as usize],
        ..palette.ink
    }
}

fn glance_box(name: &'static str, tally: Option<String>, palette: Palette) -> Stateful<Div> {
    let heading = div()
        .flex()
        .justify_between()
        .gap(px(8.))
        .text_small()
        .child(div().font_weight(FontWeight::SEMIBOLD).child(said(name)))
        .children(tally.map(|tally| div().text_color(palette.ink3).child(said(tally))));
    div()
        .id(name)
        .role(Role::Group)
        .aria_label(name)
        .px(px(12.))
        .py(px(10.))
        .border_1()
        .border_color(palette.line)
        .rounded(px(8.))
        .bg(palette.card)
        .child(heading)
}

fn row(name: &str, value: String, mark: Div, palette: Palette) -> Stateful<Div> {
    div()
        .id(SharedString::from(name.to_owned()))
        .role(Role::Label)
        .aria_value(spoken_line([name, &value]))
        .h(px(20.))
        .flex()
        .items_center()
        .gap(px(8.))
        .text_caption()
        .child(mark)
        .child(
            div()
                .flex_1()
                .min_w_0()
                .truncate()
                .text_color(palette.ink2)
                .child(name.to_owned()),
        )
        .child(div().flex_none().text_color(palette.ink3).child(value))
}

/// The first letter of a name in a circle.
fn initial(name: &str, palette: Palette) -> Div {
    let letter: String = name.chars().take(1).flat_map(char::to_uppercase).collect();
    div()
        .size(px(22.))
        .flex()
        .flex_none()
        .items_center()
        .justify_center()
        .rounded_full()
        .bg(palette.up2)
        .text_color(palette.ink2)
        .child(letter)
}
