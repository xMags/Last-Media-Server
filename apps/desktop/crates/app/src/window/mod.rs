//! The window itself: its frame, its title bar and where it was last time.

#[cfg(windows)]
mod hit_test;
mod place;
mod title_bar;

#[cfg(windows)]
pub use hit_test::fix_caption_buttons;
pub use place::{options, remember_place};
pub use title_bar::{BAR_HEIGHT, CaptionButtons, Tab, tab};
