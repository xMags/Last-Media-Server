use crate::icons::Icon;
use gpui_kit::{IntoElement, Rgba, div, prelude::*, px, svg};

const WIDTH_TO_HEIGHT: f32 = 193.0 / 224.0;
const PARTS: [Icon; 3] = [Icon::LogoTop, Icon::LogoMiddle, Icon::LogoBottom];

/// The logo with a colour for each of its parts, from the top one down.
pub fn logo(height: f32, colours: [Rgba; 3]) -> impl IntoElement {
    let parts = PARTS.into_iter().zip(colours).map(|(part, colour)| {
        svg()
            .path(part.path())
            .absolute()
            .size_full()
            .text_color(colour)
    });
    div()
        .relative()
        .flex_none()
        .h(px(height))
        .w(px(height * WIDTH_TO_HEIGHT))
        .children(parts)
}
