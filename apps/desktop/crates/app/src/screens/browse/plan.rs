use crate::{
    controls::{Shape, Tile},
    theme::Layout,
};
use gpui_kit::{Pixels, Size, px, size};
use lms_library::{Fit, Row, Shelf, Spot};
use std::rc::Rc;

pub const TILE_GAP: f32 = 20.0;
const ROW_GAP: f32 = 24.0;
const TOP: f32 = 12.0;
const BOTTOM: f32 = 48.0;
const HEADING: f32 = 46.0;
const WATCHING_HEADING: f32 = 40.0;
const WATCHING_GAP: f32 = 28.0;
const SMALLEST_CARD: f32 = 232.0;
pub const LIST_ROW: f32 = 54.0;
pub const LIST_HEADER: f32 = 36.0;
const NOTICE: f32 = 200.0;
/// The smallest poster width for each step of the size slider.
const SMALLEST_POSTERS: [f32; crate::controls::SIZE_STEPS] = [110.0, 136.0, 164.0, 208.0, 270.0];

/// How much wider a wide picture is, so that it isn't tiny beside a poster of the same step.
const WIDE_TO_POSTER: f32 = 1.5;

/// What is shown on a page of the library.
#[derive(Clone, Copy, Debug)]
pub struct Content {
    pub shelf: Shelf,
    pub is_list: bool,
    pub size_step: usize,
    pub titles: usize,
    pub watching: usize,
}

/// One entry of the long list the page is drawn as.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Line {
    Space,
    Watching,
    Heading,
    ListHeader,
    /// Shown when there are no titles.
    Notice,
    /// A row of posters or of the list, counted from 0.
    Titles(usize),
}

/// Where everything on the page is. All heights are known before anything is drawn, so the
/// scrollbar never jumps.
#[derive(Clone, Debug)]
pub struct Plan {
    pub fit: Fit,
    pub cards: Fit,
    pub shape: Shape,
    pub is_narrow: bool,
    content: Content,
    head: Vec<(Line, f32)>,
    row_height: f32,
    rows: usize,
}

impl Plan {
    pub fn new(content: Content, layout: Layout, window_width: f32) -> Self {
        let width = window_width - 2.0 * layout.side;
        let cards = Fit::new(width, SMALLEST_CARD, TILE_GAP);
        let shape = match content.shelf {
            Shelf::Films | Shelf::Shows => Shape::Poster,
            Shelf::Videos => Shape::Wide,
            Shelf::Music => Shape::Cover,
        };
        let fit = if content.is_list {
            Fit {
                columns: 1,
                tile_width: width,
            }
        } else {
            Fit::new(width, smallest_tile(shape, content.size_step), TILE_GAP)
        };

        let mut head = vec![(Line::Space, TOP)];
        if content.watching > 0 {
            let cards = Tile::height(Shape::Wide, cards.tile_width);
            head.push((Line::Watching, WATCHING_HEADING + cards + WATCHING_GAP));
        }
        head.push((Line::Heading, HEADING));
        if content.titles == 0 {
            head.push((Line::Notice, NOTICE));
        } else if content.is_list {
            head.push((Line::ListHeader, LIST_HEADER));
        }

        let row_height = if content.is_list {
            LIST_ROW
        } else {
            (Tile::height(shape, fit.tile_width) + ROW_GAP).round()
        };
        Self {
            rows: fit.rows(content.titles),
            fit,
            cards,
            shape,
            is_narrow: layout.is_narrow,
            content,
            head,
            row_height,
        }
    }

    pub fn line(&self, index: usize) -> Line {
        if let Some((line, _)) = self.head.get(index) {
            return *line;
        }
        let row = index - self.head.len();
        if row < self.rows {
            Line::Titles(row)
        } else {
            Line::Space
        }
    }

    /// The titles in a row, by position.
    pub fn titles_in(&self, row: usize) -> std::ops::Range<usize> {
        let first = row * self.fit.columns;
        first.min(self.content.titles)..(first + self.fit.columns).min(self.content.titles)
    }

    /// The heights of all lines, as the list wants them.
    pub fn sizes(&self) -> Rc<Vec<Size<Pixels>>> {
        // The width is taken from the window; only heights count.
        let line = |height: f32| size(px(1.), px(height));
        let head = self.head.iter().map(|(_, height)| line(*height));
        let rows = std::iter::repeat_n(line(self.row_height), self.rows);
        Rc::new(head.chain(rows).chain([line(BOTTOM)]).collect())
    }

    /// How far down the heading of the list is.
    pub fn list_header_top(&self) -> Option<f32> {
        let index = self
            .head
            .iter()
            .position(|(line, _)| *line == Line::ListHeader)?;
        Some(self.head[..index].iter().map(|(_, height)| height).sum())
    }

    /// Cards that don't fit are left out, not cut.
    pub fn shown_cards(&self) -> usize {
        self.content.watching.min(self.cards.columns)
    }

    /// The rows the arrow keys move through. Continue watching is row 0, also when it's empty.
    pub fn key_rows(&self) -> Vec<Row> {
        let cards = Row {
            tiles: self.shown_cards(),
            columns: self.cards.columns,
        };
        let titles = (0..self.rows).map(|row| Row {
            tiles: self.titles_in(row).len(),
            columns: self.fit.columns,
        });
        std::iter::once(cards).chain(titles).collect()
    }

    /// The top and bottom of a row of `key_rows` on the page.
    pub fn extent(&self, row: usize) -> (f32, f32) {
        let Some(title_row) = row.checked_sub(1) else {
            return (
                0.0,
                self.head[..2.min(self.head.len())]
                    .iter()
                    .map(|(_, h)| h)
                    .sum(),
            );
        };
        let head: f32 = self.head.iter().map(|(_, height)| height).sum();
        let top = head + title_row as f32 * self.row_height;
        // The heading of a list lies over its first rows while it is scrolled.
        let covered = if self.content.is_list {
            LIST_HEADER
        } else {
            0.0
        };
        (top - covered, top + self.row_height)
    }

    /// Where the title at `position` is among `key_rows`.
    pub fn spot_of(&self, position: usize) -> Spot {
        Spot {
            row: position / self.fit.columns + 1,
            column: position % self.fit.columns,
        }
    }

    pub fn position_at(&self, spot: Spot) -> Option<usize> {
        let row = spot.row.checked_sub(1)?;
        Some(row * self.fit.columns + spot.column)
    }
}

fn smallest_tile(shape: Shape, size_step: usize) -> f32 {
    let poster = SMALLEST_POSTERS[size_step];
    match shape {
        Shape::Wide => poster * WIDE_TO_POSTER,
        Shape::Poster | Shape::Cover => poster,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn plan(is_list: bool, titles: usize, watching: usize) -> Plan {
        let content = Content {
            shelf: Shelf::Films,
            is_list,
            size_step: 2,
            titles,
            watching,
        };
        Plan::new(
            content,
            Layout {
                is_narrow: false,
                side: 32.0,
            },
            1280.0,
        )
    }

    #[test]
    fn lists_every_line_once() {
        let plan = plan(false, 13, 7);
        let lines: Vec<_> = (0..plan.sizes().len())
            .map(|index| plan.line(index))
            .collect();
        assert_eq!(
            lines,
            [
                Line::Space,
                Line::Watching,
                Line::Heading,
                Line::Titles(0),
                Line::Titles(1),
                Line::Titles(2),
                Line::Space,
            ]
        );
        assert_eq!(plan.titles_in(2), 12..13);
        assert_eq!(plan.shown_cards(), 4);
    }

    #[test]
    fn says_so_when_there_is_nothing() {
        let plan = plan(true, 0, 0);
        assert_eq!(plan.line(2), Line::Notice);
        assert_eq!(plan.sizes().len(), 4);
        assert_eq!(plan.list_header_top(), None);
    }

    #[test]
    fn finds_a_title_again() {
        for plan in [plan(false, 40, 0), plan(true, 40, 3)] {
            let spot = plan.spot_of(17);
            assert_eq!(plan.position_at(spot), Some(17));
            let (top, bottom) = plan.extent(spot.row);
            let sizes = plan.sizes();
            let lines =
                (0..sizes.len()).take_while(|line| plan.line(*line) != Line::Titles(spot.row - 1));
            let above: f32 = lines.map(|line| f32::from(sizes[line].height)).sum();
            assert_eq!(bottom, above + plan.row_height);
            assert!(top <= above);
        }
    }
}
