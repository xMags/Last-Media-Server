//! The library as a table.

use super::{
    Browse,
    plan::{LIST_HEADER, LIST_ROW, Plan},
};
use crate::{
    controls::{
        Artwork, CELL_SIDE, Shape, cell, control_cell, focus_ring, growing, key_stop, said,
        spoken_line,
    },
    icons::Icon,
    theme::{Palette, TypeScale},
};
use gpui_kit::{ClickEvent, Context, Div, FontWeight, IntoElement, Role, div, prelude::*, px, svg};
use lms_library::{Shelf, Sort, Title, words};

const YEAR_WIDTH: f32 = 72.0;
const LENGTH_WIDTH: f32 = 110.0;
const FORMAT_WIDTH: f32 = 140.0;
const SIZE_WIDTH: f32 = 90.0;
const POSTER_WIDTH: f32 = 28.0;
const COVER_WIDTH: f32 = 40.0;
const WIDE_WIDTH: f32 = 72.0;
const HEADING_RADIUS: f32 = 3.0;

/// The widths that differ between shelves.
#[derive(Clone, Copy)]
pub struct ListColumns {
    shape: Shape,
    picture: f32,
    /// The genre or artist. Left out in a narrow window, so that names have room.
    has_by: bool,
    has_year: bool,
}

impl ListColumns {
    pub fn new(plan: &Plan) -> Self {
        let picture = match plan.shape {
            Shape::Poster => POSTER_WIDTH,
            Shape::Cover => COVER_WIDTH,
            Shape::Wide | Shape::Own(_) => WIDE_WIDTH,
        };
        let is_video = plan.shape == Shape::Wide;
        Self {
            shape: plan.shape,
            picture,
            has_by: !plan.is_narrow && !is_video,
            has_year: !is_video,
        }
    }

    /// The cells of a row in their places. Name and genre share what the others leave.
    fn place(self, cells: [Div; 7]) -> Div {
        let [picture, name, by, year, length, format, size] = cells;
        let fixed = |cell: Div, width: f32| cell.w(px(width)).flex_none();
        div()
            .relative()
            // The text lines up with the headings; the hover reaches a little past it.
            .mx(px(-CELL_SIDE))
            .flex()
            .items_center()
            .child(fixed(picture, self.picture + 2.0 * CELL_SIDE))
            .child(growing(name, 3.0))
            .children(self.has_by.then(|| growing(by, 2.0)))
            .children(self.has_year.then(|| fixed(year, YEAR_WIDTH)))
            .child(fixed(length, LENGTH_WIDTH))
            .child(fixed(format, FORMAT_WIDTH))
            .child(fixed(size, SIZE_WIDTH))
    }
}

pub fn header(
    shelf: Shelf,
    sort: Sort,
    columns: ListColumns,
    cx: &mut Context<Browse>,
) -> impl IntoElement + use<> {
    let palette = Palette::of(cx);
    let (by, format) = match shelf {
        Shelf::Music => ("Artist", "Format"),
        Shelf::Films | Shelf::Shows | Shelf::Videos => ("Genre", "Picture"),
    };
    let sorted = |by: Sort, cx: &mut Context<Browse>| {
        let is_active = by == sort;
        let icon = if by.is_descending() {
            Icon::ArrowDown
        } else {
            Icon::ArrowUp
        };
        let label = match (is_active, by.is_descending()) {
            (false, _) => format!("Sort by {}", by.label()),
            (true, true) => format!("Sorted by {}, descending", by.label()),
            (true, false) => format!("Sorted by {}, ascending", by.label()),
        };
        let heading = div()
            .id(by.key())
            .role(Role::Button)
            .aria_label(label)
            .flex()
            .items_center()
            .gap(px(5.))
            .cursor_pointer()
            .hover(|heading| heading.text_color(palette.ink))
            .when(is_active, |heading| heading.text_color(palette.ink))
            .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| this.sort_by(by, cx)))
            .child(by.label())
            .when(is_active, |heading| {
                heading.child(svg().path(icon.path()).size(px(9.)).text_color(palette.ink))
            });
        control_cell().child(key_stop(heading, HEADING_RADIUS, palette))
    };

    columns
        .place([
            cell(),
            sorted(Sort::Name, cx),
            cell().child(said(by)),
            sorted(Sort::Year, cx),
            cell().child(said("Length")),
            cell().child(said(format)),
            sorted(Sort::Size, cx),
        ])
        .h(px(LIST_HEADER))
        .border_b_1()
        .border_color(palette.line)
        .text_small()
        .text_color(palette.ink3)
}

pub fn row(
    browse: &Browse,
    title: &Title,
    columns: ListColumns,
    is_focused: bool,
    cx: &mut Context<Browse>,
) -> impl IntoElement + use<> {
    let palette = Palette::of(cx);
    // Without its own name in such a small place.
    let artwork = Artwork::new(
        &browse.pictures,
        title.picture.clone(),
        title.name.clone(),
        columns.shape,
        columns.picture,
        palette,
    )
    .whole(title.shelf == Shelf::Videos);
    let plain = |text: String| cell().text_color(palette.ink2).child(text);
    let length = match title.shelf {
        Shelf::Videos => words::clip_length,
        Shelf::Films | Shelf::Shows | Shelf::Music => words::length,
    };
    let id = title.id.clone();
    let year = title.year.map(|year| year.to_string()).unwrap_or_default();
    let length = title.duration_sec.map(length).unwrap_or_default();
    let format = title.format.clone().unwrap_or_default();
    let size = words::size(title.size_bytes);
    let label = spoken_line([&*title.name, &title.by, &year, &length, &format, &size]);

    columns
        .place([
            cell().child(artwork.radius(3.0)),
            cell()
                .font_weight(FontWeight::MEDIUM)
                .child(title.name.clone()),
            plain(title.by.clone()),
            plain(year),
            plain(length),
            plain(format),
            plain(size),
        ])
        .id(gpui_kit::ElementId::Name(id.clone().into()))
        .role(Role::Button)
        .aria_label(label)
        .h(px(LIST_ROW))
        .border_b_1()
        .border_color(palette.line)
        .cursor_pointer()
        .hover(|row| row.bg(palette.up))
        .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| this.open(id.clone(), cx)))
        .when(is_focused, |row| {
            row.aria_active_descendant().child(focus_ring(0., palette))
        })
}
