use super::{Column, cell, table::placed};
use crate::theme::{Palette, TypeScale};
use gpui_kit::{AnyElement, Div, FontWeight, SharedString, Stateful, div, prelude::*, px};

const ROW_HEIGHT: f32 = 44.0;
const HEADER_HEIGHT: f32 = 36.0;
/// The width of a share in a window too narrow for the whole table.
const LEAST_SHARE: f32 = 72.0;
const RADIUS: f32 = 8.0;

/// Lays out the rows of a table on the Server pages: a box, with lines between its rows and its
/// columns.
#[derive(Clone, Copy)]
pub struct BoxTable<const N: usize> {
    pub columns: [Column; N],
    pub palette: Palette,
}

impl<const N: usize> BoxTable<N> {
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
        let palette = self.palette;
        self.line(cells)
            .id(id)
            .h(px(ROW_HEIGHT))
            .text_color(palette.ink2)
            .hover(|row| row.bg(palette.up))
            .when(is_last, |row| row.rounded_b(px(RADIUS)))
            .when(!is_last, |row| row.border_b_1())
    }

    /// In a narrow window the rows keep a readable width and scroll sideways inside the box.
    pub fn body(&self, id: &'static str, rows: Vec<AnyElement>) -> Stateful<Div> {
        div()
            .id(id)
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
            Column::Share(share) => share * LEAST_SHARE,
            Column::Hidden => 0.,
        });
        widths.sum()
    }

    /// The cell that says what its row is about.
    pub fn name_cell(&self) -> Div {
        cell()
            .font_weight(FontWeight::MEDIUM)
            .text_color(self.palette.ink)
    }

    fn line(&self, cells: [Div; N]) -> Div {
        let line = self.palette.line;
        let shown = cells
            .into_iter()
            .zip(self.columns)
            .filter(|(_, column)| !matches!(column, Column::Hidden));
        let places = shown.enumerate().map(|(index, (cell, column))| {
            let place = div()
                .h_full()
                .min_w_0()
                .flex()
                .items_center()
                .border_color(line)
                .when(index > 0, |place| place.border_l_1())
                .child(cell.flex_1());
            placed(place, column)
        });
        div()
            .flex()
            .items_center()
            .border_color(line)
            .children(places)
    }
}
