use crate::{
    controls::{Shape, Tile},
    theme::Layout,
};
use gpui_kit::{Pixels, Size, px, size};
use lms_library::{Fit, Row, Shelf, Spot, fill_rows};
use std::{ops::Range, rc::Rc};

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

/// How high rows of videos are by the smallest poster width of the same step. High enough for
/// a name under an upright one.
const VIDEO_HEIGHT: f32 = 1.3;
/// What can't be read is taken for a common video.
const COMMON_ASPECT: f32 = 16.0 / 9.0;
/// Videos beyond these shapes are cut to them.
const NARROWEST: f32 = 0.45;
const WIDEST: f32 = 2.4;

/// What is shown on a page of the library.
#[derive(Clone, Debug)]
pub struct Content {
    pub shelf: Shelf,
    pub is_list: bool,
    pub size_step: usize,
    /// The width of each title's picture by its height, where that is known.
    pub titles: Vec<Option<f32>>,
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

/// The titles in one row, by position, and where the row is.
#[derive(Clone, Debug)]
struct TitleRow {
    titles: Range<usize>,
    top: f32,
    height: f32,
}

/// Where everything on the page is. All heights are known before anything is drawn, so the
/// scrollbar never jumps.
#[derive(Clone, Debug)]
pub struct Plan {
    pub cards: Fit,
    pub shape: Shape,
    pub is_narrow: bool,
    content: Content,
    head: Vec<(Line, f32)>,
    rows: Vec<TitleRow>,
    /// The width and shape of each title's picture on a wall. Empty for a list.
    pictures: Vec<(f32, Shape)>,
    /// The width all rows share.
    width: f32,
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
        let mut head = vec![(Line::Space, TOP)];
        if content.watching > 0 {
            let cards = Tile::height(Shape::Wide, cards.tile_width);
            head.push((Line::Watching, WATCHING_HEADING + cards + WATCHING_GAP));
        }
        head.push((Line::Heading, HEADING));
        if content.titles.is_empty() {
            head.push((Line::Notice, NOTICE));
        } else if content.is_list {
            head.push((Line::ListHeader, LIST_HEADER));
        }

        let mut plan = Self {
            cards,
            shape,
            is_narrow: layout.is_narrow,
            content,
            head,
            rows: Vec::new(),
            pictures: Vec::new(),
            width,
        };
        plan.place_titles();
        plan
    }

    fn place_titles(&mut self) {
        let count = self.content.titles.len();
        if self.content.is_list {
            for position in 0..count {
                self.add_row(position..position + 1, LIST_ROW);
            }
            return;
        }

        let smallest = SMALLEST_POSTERS[self.content.size_step];
        if self.shape == Shape::Wide {
            self.place_videos(smallest * VIDEO_HEIGHT);
            return;
        }
        let fit = Fit::new(self.width, smallest, TILE_GAP);
        self.pictures = vec![(fit.tile_width, self.shape); count];
        let height = (Tile::height(self.shape, fit.tile_width) + ROW_GAP).round();
        for row in 0..fit.rows(count) {
            let first = row * fit.columns;
            self.add_row(first..(first + fit.columns).min(count), height);
        }
    }

    /// Every video in its own shape, in rows that fill the page.
    fn place_videos(&mut self, height: f32) {
        let shown = |aspect: &Option<f32>| aspect.unwrap_or(COMMON_ASPECT).clamp(NARROWEST, WIDEST);
        let aspects: Vec<f32> = self.content.titles.iter().map(shown).collect();
        for row in fill_rows(&aspects, self.width, height, TILE_GAP) {
            let pictures = aspects[row.tiles.clone()]
                .iter()
                .map(|aspect| (aspect * row.height, Shape::Own(*aspect)));
            self.pictures.extend(pictures);
            let (width, shape) = self.pictures[row.tiles.start];
            self.add_row(row.tiles, (Tile::height(shape, width) + ROW_GAP).round());
        }
    }

    fn add_row(&mut self, titles: Range<usize>, height: f32) {
        let top = self.rows.last().map_or_else(
            || self.head.iter().map(|(_, height)| height).sum(),
            |above| above.top + above.height,
        );
        self.rows.push(TitleRow {
            titles,
            top,
            height,
        });
    }

    pub fn line(&self, index: usize) -> Line {
        if let Some((line, _)) = self.head.get(index) {
            return *line;
        }
        let row = index - self.head.len();
        if row < self.rows.len() {
            Line::Titles(row)
        } else {
            Line::Space
        }
    }

    /// The titles in a row, by position.
    pub fn titles_in(&self, row: usize) -> Range<usize> {
        self.rows[row].titles.clone()
    }

    /// The width and shape of a title's picture on the wall.
    pub fn picture(&self, position: usize) -> (f32, Shape) {
        self.pictures[position]
    }

    /// The heights of all lines, as the list wants them.
    pub fn sizes(&self) -> Rc<Vec<Size<Pixels>>> {
        // The width is taken from the window; only heights count.
        let line = |height: f32| size(px(1.), px(height));
        let head = self.head.iter().map(|(_, height)| line(*height));
        let rows = self.rows.iter().map(|row| line(row.height));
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
        let cards = Row::even(self.shown_cards(), self.cards.columns);
        let titles = self.rows.iter().map(|row| {
            if self.content.is_list {
                return Row::even(1, 1);
            }
            let pictures = &self.pictures[row.titles.clone()];
            let widths: Vec<f32> = pictures.iter().map(|(width, _)| *width).collect();
            Row::of_widths(&widths, TILE_GAP, self.width)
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
        let TitleRow { top, height, .. } = self.rows[title_row];
        // The heading of a list lies over its first rows while it is scrolled.
        let covered = if self.content.is_list {
            LIST_HEADER
        } else {
            0.0
        };
        (top - covered, top + height)
    }

    /// Where the title at `position` is among `key_rows`.
    pub fn spot_of(&self, position: usize) -> Spot {
        let row = self.rows.partition_point(|row| row.titles.end <= position);
        Spot {
            row: row + 1,
            column: position - self.rows[row].titles.start,
        }
    }

    pub fn position_at(&self, spot: Spot) -> Option<usize> {
        let row = spot.row.checked_sub(1)?;
        Some(self.rows[row].titles.start + spot.column)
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
            titles: vec![None; titles],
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
    fn keeps_the_shapes_of_videos() {
        let content = Content {
            shelf: Shelf::Videos,
            is_list: false,
            size_step: 2,
            titles: vec![
                Some(0.563),
                None,
                Some(1.0),
                Some(0.1),
                Some(1.778),
                Some(0.5),
            ],
            watching: 0,
        };
        let layout = Layout {
            is_narrow: false,
            side: 32.0,
        };
        let plan = Plan::new(content, layout, 1280.0);
        for (position, aspect) in [(0, 0.563), (1, COMMON_ASPECT), (2, 1.0), (3, NARROWEST)] {
            let (width, shape) = plan.picture(position);
            assert!((width / shape.height(width) - aspect).abs() < 0.001);
        }
        assert_eq!(plan.position_at(plan.spot_of(5)), Some(5));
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
            assert_eq!(bottom, above + plan.rows[spot.row - 1].height);
            assert!(top <= above);
        }
    }
}
