use super::{Column, spoken::said, table::placed};
use crate::theme::{Palette, TypeScale};
use gpui_kit::{AnyElement, Div, FontWeight, Role, SharedString, Stateful, div, prelude::*, px};

const ROW_HEIGHT: f32 = 44.0;
/// For a row whose name has a line below it.
pub const TALL_ROW: f32 = 54.0;
const HEADER_HEIGHT: f32 = 36.0;
/// The width of a share in a window too narrow for the whole table.
const LEAST_SHARE: f32 = 72.0;
/// Enough for a name that is still understood when it is cut off.
const LEAST_COLUMN: f32 = 148.0;
const RADIUS: f32 = 8.0;
const CELL_SIDE: f32 = 16.0;

/// A cell of text in a boxed table, cut off where it ends.
pub fn box_cell() -> Div {
    div().px(px(CELL_SIDE)).min_w_0().truncate()
}

/// The quieter line below what a cell says first, for a tall row.
pub fn cell_note(text: impl Into<SharedString>, palette: Palette) -> Div {
    div()
        .truncate()
        .text_small()
        .font_weight(FontWeight::NORMAL)
        .text_color(palette.ink3)
        .child(said(text))
}

/// A cell with a path, which is quieter than the rest. The name at its end says more than the
/// folders before it.
pub fn path_cell(path: String, palette: Palette) -> Div {
    box_cell()
        .text_ellipsis_start()
        .text_small()
        .text_color(palette.ink3)
        .child(said(path))
}

/// A cell of controls, whose rings may reach past it.
pub fn box_control() -> Div {
    div().px(px(CELL_SIDE)).min_w_0().flex().items_center()
}

/// Lays out the rows of a table on the Server pages: a box, with lines between its rows and its
/// columns.
#[derive(Clone, Copy)]
pub struct BoxTable<const N: usize> {
    pub columns: [Column; N],
    pub palette: Palette,
}

impl<const N: usize> BoxTable<N> {
    pub fn header(&self, names: [&'static str; N]) -> Stateful<Div> {
        self.header_cells(names.map(|name| box_cell().child(said(name))))
    }

    pub fn header_cells(&self, cells: [Div; N]) -> Stateful<Div> {
        self.line(cells, Role::ColumnHeader)
            .id("header")
            .role(Role::Row)
            .h(px(HEADER_HEIGHT))
            .border_b_1()
            .text_small()
            .text_color(self.palette.ink3)
    }

    /// A row, with a line below unless it's the last one.
    pub fn row(&self, id: SharedString, cells: [Div; N], is_last: bool) -> Stateful<Div> {
        let palette = self.palette;
        self.line(cells, Role::Cell)
            .id(id)
            .role(Role::Row)
            .h(px(ROW_HEIGHT))
            .text_color(palette.ink2)
            .hover(|row| row.bg(palette.up))
            .when(is_last, |row| row.rounded_b(px(RADIUS)))
            .when(!is_last, |row| row.border_b_1())
    }

    /// In a narrow window the rows keep a readable width and scroll sideways inside the box.
    pub fn body(&self, label: &'static str, rows: Vec<AnyElement>) -> Stateful<Div> {
        div()
            .id(label)
            .role(Role::Table)
            .aria_label(label)
            .overflow_x_scroll()
            // Without this the wheel would move the table sideways instead of the page.
            .restrict_scroll_to_axis()
            .border_1()
            .border_color(self.palette.line)
            .rounded(px(RADIUS))
            .bg(self.palette.card)
            .child(div().min_w(px(self.least_width())).children(rows))
    }

    fn least_width(&self) -> f32 {
        let widths = self.columns.iter().map(|column| match column {
            Column::Fixed(width) | Column::Right(width) => *width,
            Column::Share(share) => least_column(*share),
            Column::Hidden => 0.,
        });
        widths.sum()
    }

    /// The cell that says what its row is about.
    pub fn name_cell(&self) -> Div {
        self.as_name(box_cell())
    }

    /// The same with a line below the name, where there is something to say.
    pub fn name_with_note(&self, name: impl Into<SharedString>, note: Option<String>) -> Div {
        let name = div().truncate().child(said(name));
        let note = note.map(|note| cell_note(note, self.palette));
        self.name_cell().child(name).children(note)
    }

    pub fn as_name(&self, cell: Div) -> Div {
        cell.font_weight(FontWeight::MEDIUM)
            .text_color(self.palette.ink)
    }

    fn line(&self, cells: [Div; N], role: Role) -> Div {
        let line = self.palette.line;
        let shown = cells
            .into_iter()
            .zip(self.columns)
            .filter(|(_, column)| !matches!(column, Column::Hidden));
        let places = shown.enumerate().map(|(index, (cell, column))| {
            let place = div()
                .h_full()
                .flex()
                .items_center()
                .border_color(line)
                .map(|place| match column {
                    Column::Share(share) => place.min_w(px(least_column(share))),
                    _ => place.min_w_0(),
                })
                .when(index > 0, |place| place.border_l_1())
                .child(cell.flex_1());
            placed(place, column).id(index).role(role)
        });
        div()
            .flex()
            .items_center()
            .border_color(line)
            .children(places)
    }
}

fn least_column(share: f32) -> f32 {
    (share * LEAST_SHARE).max(LEAST_COLUMN)
}
