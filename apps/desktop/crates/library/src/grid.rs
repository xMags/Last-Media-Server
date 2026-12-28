use std::ops::Range;

/// How tiles share the width of a row, without an empty band at its end.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Fit {
    pub columns: usize,
    pub tile_width: f32,
}

impl Fit {
    /// As many tiles as fit at `smallest`, all widened equally to fill `width`.
    pub fn new(width: f32, smallest: f32, gap: f32) -> Self {
        let columns = ((width + gap) / (smallest + gap)).floor().max(1.0);
        let tile_width = ((width - gap * (columns - 1.0)) / columns).max(1.0);
        Self {
            columns: columns as usize,
            tile_width,
        }
    }

    pub fn rows(&self, tiles: usize) -> usize {
        tiles.div_ceil(self.columns)
    }
}

/// A row of pictures of one height, each as wide as its own shape asks.
#[derive(Clone, Debug, PartialEq)]
pub struct FilledRow {
    pub tiles: Range<usize>,
    pub height: f32,
}

/// Puts pictures of different shapes in rows that fill `width`, as near to `height` as that
/// allows. `aspects` are their widths by their heights. The last row isn't stretched.
pub fn fill_rows(aspects: &[f32], width: f32, height: f32, gap: f32) -> Vec<FilledRow> {
    let mut rows = Vec::new();
    let mut first = 0;
    while first < aspects.len() {
        let row = fill_row(aspects, first, width, height, gap);
        first = row.tiles.end;
        rows.push(row);
    }
    rows
}

fn fill_row(aspects: &[f32], first: usize, width: f32, height: f32, gap: f32) -> FilledRow {
    let mut sum = 0.0;
    let mut height_before = f32::INFINITY;
    for (index, aspect) in aspects.iter().enumerate().skip(first) {
        sum += aspect;
        let gaps = gap * (index - first) as f32;
        let filled = ((width - gaps) / sum).max(1.0);
        if filled <= height {
            // With this picture the row is too low, without it too high: the nearer one wins.
            let is_nearer_without = height_before / height < height / filled;
            return if is_nearer_without {
                FilledRow {
                    tiles: first..index,
                    height: height_before,
                }
            } else {
                FilledRow {
                    tiles: first..index + 1,
                    height: filled,
                }
            };
        }
        height_before = filled;
    }
    FilledRow {
        tiles: first..aspects.len(),
        height,
    }
}

/// A row the arrow keys can move through.
#[derive(Clone, Debug, PartialEq)]
pub struct Row {
    /// Where the middle of each tile is, from 0 at the left of the row to 1 at its right.
    middles: Vec<f32>,
}

impl Row {
    /// `tiles` of them where `columns` would fit.
    pub fn even(tiles: usize, columns: usize) -> Self {
        let middle = |column: usize| (column as f32 + 0.5) / columns as f32;
        Self {
            middles: (0..tiles).map(middle).collect(),
        }
    }

    /// Tiles of these widths, with a gap between them, in a row `width` wide.
    pub fn of_widths(widths: &[f32], gap: f32, width: f32) -> Self {
        let mut left = 0.0;
        let middles = widths.iter().map(|tile| {
            let middle = left + tile / 2.0;
            left += tile + gap;
            middle / width
        });
        Self {
            middles: middles.collect(),
        }
    }

    pub fn tiles(&self) -> usize {
        self.middles.len()
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Spot {
    pub row: usize,
    pub column: usize,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Direction {
    Left,
    Right,
    Up,
    Down,
}

/// Where an arrow key leads from `from`. Rows of different widths are matched by position on
/// screen, so Down from the third of five cards lands on the poster below it.
pub fn step(rows: &[Row], from: Spot, direction: Direction) -> Option<Spot> {
    let here = rows.get(from.row)?;
    match direction {
        Direction::Left if from.column > 0 => Some(Spot {
            column: from.column - 1,
            ..from
        }),
        Direction::Left => {
            let row = rows[..from.row].iter().rposition(|row| row.tiles() > 0)?;
            Some(Spot {
                row,
                column: rows[row].tiles() - 1,
            })
        }
        Direction::Right if from.column + 1 < here.tiles() => Some(Spot {
            column: from.column + 1,
            ..from
        }),
        Direction::Right => Some(Spot {
            row: next_row(rows, from.row)?,
            column: 0,
        }),
        Direction::Up => {
            let row = rows[..from.row].iter().rposition(|row| row.tiles() > 0)?;
            Some(Spot {
                row,
                column: nearest_column(here, from.column, &rows[row]),
            })
        }
        Direction::Down => {
            let row = next_row(rows, from.row)?;
            Some(Spot {
                row,
                column: nearest_column(here, from.column, &rows[row]),
            })
        }
    }
}

fn next_row(rows: &[Row], after: usize) -> Option<usize> {
    let below = rows[after + 1..].iter().position(|row| row.tiles() > 0)?;
    Some(after + 1 + below)
}

/// `to` has tiles. Between two that are equally near, the right one is taken.
fn nearest_column(from: &Row, column: usize, to: &Row) -> usize {
    let distance = |middle: &f32| (middle - from.middles[column]).abs();
    let mut nearest = 0;
    for (column, middle) in to.middles.iter().enumerate() {
        if distance(middle) <= distance(&to.middles[nearest]) {
            nearest = column;
        }
    }
    nearest
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fills_the_row() {
        let fit = Fit::new(1216.0, 164.0, 20.0);
        assert_eq!(fit.columns, 6);
        assert!((fit.tile_width * 6.0 + 100.0 - 1216.0).abs() < 0.01);
        assert_eq!(fit.rows(13), 3);
        assert_eq!(Fit::new(50.0, 164.0, 20.0).columns, 1);
    }

    #[test]
    fn gives_pictures_their_own_shapes_in_full_rows() {
        let (wide, upright) = (16.0 / 9.0, 9.0 / 16.0);
        let aspects = [wide, upright, wide, upright, upright, wide, wide, upright];
        let rows = fill_rows(&aspects, 1216.0, 213.0, 20.0);

        assert_eq!(rows[0].tiles, 0..5);
        for row in &rows[..rows.len() - 1] {
            let widths: f32 = aspects[row.tiles.clone()].iter().sum::<f32>() * row.height;
            let gaps = 20.0 * (row.tiles.len() - 1) as f32;
            assert!((widths + gaps - 1216.0).abs() < 0.1);
            assert!((150.0..300.0).contains(&row.height), "{}", row.height);
        }
        let last = rows.last().unwrap();
        assert_eq!((last.tiles.end, last.height), (8, 213.0));

        // One picture that is wider than the page still gets a row.
        assert_eq!(fill_rows(&[wide], 160.0, 213.0, 20.0)[0].height, 90.0);
        assert!(fill_rows(&[], 1216.0, 213.0, 20.0).is_empty());
    }

    #[test]
    fn goes_to_the_picture_below_by_place() {
        let rows = [
            Row::of_widths(&[100.0, 300.0, 100.0], 0.0, 500.0),
            Row::of_widths(&[300.0, 100.0], 0.0, 500.0),
        ];
        let below = |column| step(&rows, Spot { row: 0, column }, Direction::Down);
        assert_eq!(below(0), Some(Spot { row: 1, column: 0 }));
        assert_eq!(below(2), Some(Spot { row: 1, column: 1 }));
    }

    #[test]
    fn moves_between_rows_of_different_widths() {
        let rows = [
            Row::even(3, 5),
            Row::even(0, 1),
            Row::even(7, 7),
            Row::even(2, 7),
        ];
        let go = |row, column, direction| {
            step(&rows, Spot { row, column }, direction).map(|spot| (spot.row, spot.column))
        };

        assert_eq!(go(0, 2, Direction::Down), Some((2, 3)));
        assert_eq!(go(2, 6, Direction::Up), Some((0, 2)));
        assert_eq!(go(2, 6, Direction::Down), Some((3, 1)));
        assert_eq!(go(0, 2, Direction::Right), Some((2, 0)));
        assert_eq!(go(2, 0, Direction::Left), Some((0, 2)));
        assert_eq!(go(0, 0, Direction::Up), None);
        assert_eq!(go(3, 1, Direction::Right), None);
    }
}
