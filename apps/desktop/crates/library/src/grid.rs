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

/// A row the arrow keys can move through: `tiles` of them where `columns` would fit.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Row {
    pub tiles: usize,
    pub columns: usize,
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
            let row = rows[..from.row].iter().rposition(|row| row.tiles > 0)?;
            Some(Spot {
                row,
                column: rows[row].tiles - 1,
            })
        }
        Direction::Right if from.column + 1 < here.tiles => Some(Spot {
            column: from.column + 1,
            ..from
        }),
        Direction::Right => Some(Spot {
            row: next_row(rows, from.row)?,
            column: 0,
        }),
        Direction::Up => {
            let row = rows[..from.row].iter().rposition(|row| row.tiles > 0)?;
            Some(Spot {
                row,
                column: nearest_column(*here, from.column, rows[row]),
            })
        }
        Direction::Down => {
            let row = next_row(rows, from.row)?;
            Some(Spot {
                row,
                column: nearest_column(*here, from.column, rows[row]),
            })
        }
    }
}

fn next_row(rows: &[Row], after: usize) -> Option<usize> {
    let below = rows[after + 1..].iter().position(|row| row.tiles > 0)?;
    Some(after + 1 + below)
}

fn nearest_column(from: Row, column: usize, to: Row) -> usize {
    let centre = (column as f32 + 0.5) / from.columns as f32;
    let column = (centre * to.columns as f32 - 0.5).round().max(0.0) as usize;
    column.min(to.tiles - 1)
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
    fn moves_between_rows_of_different_widths() {
        let cards = Row {
            tiles: 3,
            columns: 5,
        };
        let wall = Row {
            tiles: 7,
            columns: 7,
        };
        let end = Row {
            tiles: 2,
            columns: 7,
        };
        let rows = [
            cards,
            Row {
                tiles: 0,
                columns: 1,
            },
            wall,
            end,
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
