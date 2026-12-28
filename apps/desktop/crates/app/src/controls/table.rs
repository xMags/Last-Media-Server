use super::{key_stop::key_stop, spoken::said};
use crate::theme::{Palette, TypeScale};
use gpui_kit::{
    AnyElement, App, ClickEvent, Div, IntoElement, Role, SharedString, Stateful, Window, div,
    prelude::*, px,
};

pub const CELL_SIDE: f32 = 12.0;
const ROW_HEIGHT: f32 = 44.0;
const HEADER_HEIGHT: f32 = 36.0;
const ROW_RING_RADIUS: f32 = 4.0;

/// A cell whose text ends in … when it doesn't fit.
pub fn cell() -> Div {
    div().px(px(CELL_SIDE)).min_w_0().truncate()
}

/// A cell for something to click. It cuts nothing off, so that the line around what has the
/// keyboard shows in full.
pub fn control_cell() -> Div {
    div().px(px(CELL_SIDE)).min_w_0().flex().items_center()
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
    pub fn header(&self, names: [&'static str; N]) -> Stateful<Div> {
        let cells = names.map(|name| cell().child(said(name)));
        self.cells(cells, Role::ColumnHeader)
            .id("header")
            .role(Role::Row)
            .h(px(HEADER_HEIGHT))
            .border_b_1()
            .text_small()
            .text_color(self.palette.ink3)
    }

    /// A row, with a line below unless it's the last one.
    pub fn row(&self, id: SharedString, cells: [Div; N], is_last: bool) -> Stateful<Div> {
        self.cells(cells, Role::Cell)
            .id(id)
            .role(Role::Row)
            .h(px(ROW_HEIGHT))
            .when(!is_last, |row| row.border_b_1())
    }

    /// A row that is one thing to click. `label` tells screen readers everything it shows.
    pub fn button_row(
        &self,
        id: SharedString,
        label: String,
        cells: [Div; N],
        is_last: bool,
        on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> impl IntoElement {
        let palette = self.palette;
        let row = self
            .plain_row(id, label, cells, is_last)
            .role(Role::Button)
            .cursor_pointer()
            .hover(|row| row.bg(palette.up))
            .on_click(on_click);
        key_stop(row, ROW_RING_RADIUS, palette).ring_inside()
    }

    /// The same for a row that can't be clicked, among others that can.
    pub fn plain_row(
        &self,
        id: SharedString,
        label: String,
        cells: [Div; N],
        is_last: bool,
    ) -> Stateful<Div> {
        self.line(cells)
            .id(id)
            .role(Role::ListItem)
            .aria_label(label)
            .h(px(ROW_HEIGHT))
            .when(!is_last, |row| row.border_b_1())
    }

    /// `role` is `Table` for rows with cells, `Group` for rows to click.
    pub fn body(label: &'static str, role: Role, rows: Vec<AnyElement>) -> Stateful<Div> {
        // The text lines up with the page; the hover reaches a little past it.
        div()
            .id(label)
            .role(role)
            .aria_label(label)
            .mx(px(-CELL_SIDE))
            .children(rows)
    }

    /// Cells that screen readers go through one by one.
    fn cells(&self, cells: [Div; N], role: Role) -> Div {
        self.places(cells, |place, index| {
            place.id(index).role(role).into_any_element()
        })
    }

    fn line(&self, cells: [Div; N]) -> Div {
        self.places(cells, |place, _| place.into_any_element())
    }

    fn places(&self, cells: [Div; N], finish: impl Fn(Div, usize) -> AnyElement) -> Div {
        let places = cells
            .into_iter()
            .zip(self.columns)
            .enumerate()
            .map(|(index, (cell, column))| finish(placed(cell, column), index));
        div()
            .flex()
            .items_center()
            .border_color(self.palette.line)
            .children(places)
    }
}
