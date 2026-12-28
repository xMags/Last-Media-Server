//! The app's own controls. They only draw and pass on what was done to them.

mod artwork;
mod box_table;
mod button;
mod choice_bar;
mod copy;
mod dialog;
mod field;
mod key_stop;
mod logo;
mod menu;
mod scroll;
mod setting;
mod size_slider;
mod spoken;
mod table;
mod tile;
mod toggle;

pub use artwork::{Artwork, Shape};
pub use box_table::{BoxTable, TALL_ROW, box_cell, box_control, cell_note, path_cell};
pub use button::{back_link, button, icon_button, link, main_button, remove_button, row_button};
pub use choice_bar::ChoiceBar;
pub use copy::{copy_field, labelled_copy};
pub use dialog::dialog;
pub use field::{field, field_box, field_label, search_field};
pub use key_stop::{KeyStop, focus_ring, key_stop};
pub use logo::logo;
pub use menu::{Chosen, MENU_KEYS, Menu};
pub use scroll::{Scroller, scroll_bar, wheel_area};
pub use setting::{CONTROL_WIDTH, fact, setting, setting_box, setting_value, setting_with_notes};
pub use size_slider::{SIZE_STEPS, SizeSlider};
pub use spoken::{alert, announcement, heading, said, spoken_line};
pub use table::{CELL_SIDE, Column, TextTable, cell, control_cell, growing};
pub use tile::{Tile, progress_bar};
pub use toggle::{Toggle, checkbox, switch};
