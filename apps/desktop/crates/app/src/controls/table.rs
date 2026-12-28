use crate::theme::{Palette, TypeScale};
use gpui_kit::{AnyElement, Div, SharedString, Stateful, div, prelude::*, px};

pub const CELL_SIDE: f32 = 12.0;
const ROW_HEIGHT: f32 = 44.0;
const HEADER_HEIGHT: f32 = 36.0;

/// A cell whose text ends in … when it doesn't fit.
pub fn cell() -> Div {
    div().px(px(CELL_SIDE)).min_w_0().truncate()
}

/// Gives a cell a share of the width that fixed cells leave.
pub fn growing(cell: Div, share: f32) -> Div {
    let mut cell = cell.flex_1();
    cell.style().flex_grow = Some(share);
    cell
}

/// Gives a cell the width of its column.
pub fn placed(cell: Div, column: Column) -> Div {
    match column {
        Column::Fixed(width) => cell.w(px(width)).flex_none(),
        Column::Right(width) => cell.w(px(width)).flex_none().text_right(),
        Column::Share(share) => growing(cell, share),
        Column::Hidden => cell.hidden(),
    }
}

#[derive(Clone, Copy)]
pub enum Column {
    Fixed(f32),
    /// Fixed, with its text at the right.
    Right(f32),
    Share(f32),
    /// Left out of a boxed table.
    Hidden,
}

/// Lays out the rows of a table on a page: lines between them, no box around them.
#[derive(Clone, Copy)]
pub struct TextTable<const N: usize> {
    pub columns: [Column; N],
    pub palette: Palette,
}

impl<const N: usize> TextTable<N> {
    pub fn header(&self, names: [&'static str; N]) -> Div {
        self.header_cells(names.map(|name| cell().child(name)))
    }

    pub fn header_cells(&self, cells: [Div; N]) -> Div {
        self.line(cells)
            .h(px(HEADER_HEIGHT))
            .border_b_1()
            .text_small()
            .text_color(self.palette.ink3)
    }

    /// A row, with a line below unless it's the last one.
    pub fn row(&self, id: SharedString, cells: [Div; N], is_last: bool) -> Stateful<Div> {
        self.line(cells)
            .id(id)
            .h(px(ROW_HEIGHT))
            .when(!is_last, |row| row.border_b_1())
    }

    pub fn body(rows: Vec<AnyElement>) -> Div {
        // The text lines up with the page; the hover reaches a little past it.
        div().mx(px(-CELL_SIDE)).children(rows)
    }

    fn line(&self, cells: [Div; N]) -> Div {
        let places = cells
            .into_iter()
            .zip(self.columns)
            .map(|(cell, column)| placed(cell, column));
        div()
            .flex()
            .items_center()
            .border_color(self.palette.line)
            .children(places)
    }
}
