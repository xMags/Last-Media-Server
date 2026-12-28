use gpui_kit::{
    App, FontFeatures, FontWeight, Global, Pixels, Rgba, Styled, WindowAppearance, px, rgb, rgba,
};
use lms_library::PageColour;
use serde::{Deserialize, Serialize};
use std::sync::Arc;

const TEXT_FONT: &str = "Segoe UI Variable Text";
const DISPLAY_FONT: &str = "Segoe UI Variable Display";
/// Under this width the window is laid out narrowly, for example on half a screen.
const NARROW_WIDTH: f32 = 820.0;

/// What the person picked. Kept per PC.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ThemeChoice {
    #[default]
    System,
    Light,
    Dark,
}

impl ThemeChoice {
    pub const ALL: [Self; 3] = [Self::System, Self::Light, Self::Dark];

    pub fn label(self) -> &'static str {
        match self {
            Self::System => "System",
            Self::Light => "Light",
            Self::Dark => "Dark",
        }
    }

    fn is_dark(self, system: WindowAppearance) -> bool {
        match self {
            Self::System => {
                matches!(
                    system,
                    WindowAppearance::Dark | WindowAppearance::VibrantDark
                )
            }
            Self::Light => false,
            Self::Dark => true,
        }
    }
}

/// Every colour the interface uses. Anything else comes from artwork.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Palette {
    pub is_dark: bool,
    pub ground: Rgba,
    /// Boxes on the Server pages.
    pub card: Rgba,
    /// Dialogs, messages and menus.
    pub solid: Rgba,
    pub ink: Rgba,
    pub ink2: Rgba,
    pub ink3: Rgba,
    pub on_ink: Rgba,
    pub up: Rgba,
    pub up2: Rgba,
    pub line: Rgba,
    pub edge: Rgba,
    pub warn: Rgba,
    pub red: Rgba,
}

impl Palette {
    /// The colours of the open window.
    pub fn of(cx: &App) -> Self {
        cx.try_global::<WindowPalette>()
            .map_or_else(Self::dark, |palette| palette.0)
    }

    /// Takes up a new choice or a changed Windows theme.
    pub fn apply(choice: ThemeChoice, system: WindowAppearance, cx: &mut App) {
        let palette = if choice.is_dark(system) {
            Self::dark()
        } else {
            Self::light()
        };
        cx.set_global(WindowPalette(palette));
    }

    pub fn dark() -> Self {
        Self {
            is_dark: true,
            ground: rgb(0x191919),
            card: rgb(0x222222),
            solid: rgb(0x2a2a2a),
            ink: rgb(0xf2f2f2),
            ink2: rgb(0xc2c2c2),
            ink3: rgb(0xa6a6a6),
            on_ink: rgb(0x141414),
            up: rgba(0xffffff0f),
            up2: rgba(0xffffff1a),
            line: rgba(0xffffff1a),
            edge: rgba(0xffffff17),
            warn: rgb(0xe9b45c),
            red: rgb(0xff8f84),
        }
    }

    pub fn light() -> Self {
        Self {
            is_dark: false,
            ground: rgb(0xf4f4f4),
            card: rgb(0xffffff),
            solid: rgb(0xffffff),
            ink: rgb(0x1a1a1a),
            ink2: rgb(0x454545),
            ink3: rgb(0x5e5e5e),
            on_ink: rgb(0xffffff),
            up: rgba(0x0000000b),
            up2: rgba(0x00000013),
            line: rgba(0x0000001c),
            edge: rgba(0x0000001a),
            warn: rgb(0x80500a),
            red: rgb(0xb3261e),
        }
    }

    /// The pages before the library: always dark, with boxes that are a sleeve.
    pub fn sign_in() -> Self {
        Self {
            is_dark: true,
            ground: rgb(0x121117),
            card: rgb(0x3a2787),
            solid: rgb(0x26222f),
            ink: rgb(0xf6f2ea),
            ink2: rgb(0xdcd6f2),
            ink3: rgb(0xc9bff0),
            on_ink: rgb(0x121117),
            up: rgba(0x12111759),
            up2: rgba(0xf6f2ea1a),
            line: rgba(0xf6f2ea47),
            edge: rgba(0xffffff1a),
            warn: rgb(0xff8c38),
            red: rgb(0xffe1da),
        }
    }

    /// The same colours on a page that takes its ground from artwork.
    pub fn on(self, ground: PageColour) -> Self {
        Self {
            ground: rgb(ground.0),
            ..self
        }
    }
}

struct WindowPalette(Palette);

impl Global for WindowPalette {}

/// The sizes of the type scale, as pairs of size and line height.
pub trait TypeScale: Styled + Sized {
    /// What everything starts from.
    fn text_body(self) -> Self {
        // Numbers keep one width, so columns and counters don't dance.
        let one_width = FontFeatures(Arc::new(vec![("tnum".into(), 1)]));
        self.font_family(TEXT_FONT)
            .font_features(one_width)
            .text_size(px(14.))
            .line_height(px(20.))
    }

    fn text_page_title(self, is_narrow: bool) -> Self {
        let (size, line) = if is_narrow { (30., 34.) } else { (44., 48.) };
        self.display_text(size, line)
    }

    fn text_album_title(self) -> Self {
        self.display_text(36., 42.)
    }

    fn text_file_name(self) -> Self {
        self.display_text(26., 34.)
    }

    fn text_heading(self) -> Self {
        self.display_text(18., 24.)
    }

    fn text_description(self) -> Self {
        self.text_size(px(15.)).line_height(px(23.))
    }

    fn text_tile_name(self) -> Self {
        self.text_size(px(13.))
            .line_height(px(18.))
            .font_weight(FontWeight::MEDIUM)
    }

    fn text_caption(self) -> Self {
        self.text_size(px(12.)).line_height(px(17.))
    }

    fn text_small(self) -> Self {
        self.text_size(px(12.)).line_height(px(20.))
    }

    fn display_text(self, size: f32, line: f32) -> Self {
        self.font_family(DISPLAY_FONT)
            .font_weight(FontWeight::SEMIBOLD)
            .text_size(px(size))
            .line_height(px(line))
    }
}

impl<E: Styled> TypeScale for E {}

/// The logo's own colours, from its top part down. They are the same in both themes.
pub fn logo_colours() -> [Rgba; 3] {
    [rgb(0x8259ff), rgb(0xff4f9a), rgb(0xff8c38)]
}

/// The measures that change with the width of the window.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Layout {
    pub is_narrow: bool,
    /// The space at both sides of a page.
    pub side: f32,
}

impl Layout {
    pub fn new(window_width: Pixels) -> Self {
        let is_narrow = window_width < px(NARROW_WIDTH);
        Self {
            is_narrow,
            side: if is_narrow { 16.0 } else { 32.0 },
        }
    }
}
