//! The app's own controls. They only draw and pass on what was done to them.

mod artwork;
mod box_table;
mod button;
mod choice_bar;
mod copy;
mod dialog;
mod field;
mod menu;
mod scroll;
mod setting;
mod size_slider;
mod table;
mod tile;
mod toggle;

pub use artwork::{Artwork, Shape};
pub use box_table::BoxTable;
pub use button::{
    Button, back_link, button, icon_button, link, main_button, remove_button, row_button,
};
pub use choice_bar::ChoiceBar;
pub use copy::{copy_field, labelled_copy};
pub use dialog::dialog;
pub use field::{field, field_box, search_field};
pub use menu::{Chosen, Menu};
pub use scroll::{Scroller, scroll_bar, wheel_area};
pub use setting::{setting, setting_box, setting_value};
pub use size_slider::{SIZE_STEPS, SizeSlider};
pub use table::{CELL_SIDE, Column, TextTable, cell, growing};
pub use tile::{Tile, focus_ring};
pub use toggle::{Toggle, checkbox, switch};
