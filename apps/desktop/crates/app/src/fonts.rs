//! The two fonts of the pages before the library. Everything else is set in the fonts of Windows.

use anyhow::Result;
use gpui_kit::App;
use std::borrow::Cow;

/// For the name of the app.
pub const SLEEVE_DISPLAY: &str = "Sleeve Display";
/// For the small lines at the top and bottom. The space between its letters is in the font.
pub const SLEEVE_LABEL: &str = "Sleeve Label";

const FILES: [&[u8]; 2] = [
    include_bytes!("../fonts/sleeve-display.ttf"),
    include_bytes!("../fonts/sleeve-label.ttf"),
];

pub fn add_fonts(cx: &App) -> Result<()> {
    cx.text_system()
        .add_fonts(FILES.map(Cow::Borrowed).to_vec())
}
