use super::artwork::{Artwork, Shape};
use crate::theme::{Palette, TypeScale};
use gpui_kit::{
    App, BoxShadow, ClickEvent, ElementId, IntoElement, RenderOnce, Rgba, Role, SharedString,
    Window, div, point, prelude::*, px, relative, rgba,
};

const PROGRESS_REST: u32 = 0xffffff59;
const PROGRESS_DONE: u32 = 0xffffffff;

type OnClick = Box<dyn Fn(&ClickEvent, &mut Window, &mut App)>;

/// A picture with its name and one line below, as every wall and row shows it.
#[derive(IntoElement)]
pub struct Tile {
    id: SharedString,
    artwork: Artwork,
    width: f32,
    name: SharedString,
    caption: SharedString,
    /// How much was watched, from 0 to 1.
    progress: Option<f32>,
    is_focused: bool,
    is_tab_stop: bool,
    palette: Palette,
    on_click: OnClick,
}

impl Tile {
    /// The heights of the space, name and caption under the picture.
    const TEXT_HEIGHT: f32 = 10.0 + 18.0 + 17.0;

    pub fn height(shape: Shape, width: f32) -> f32 {
        shape.height(width) + Self::TEXT_HEIGHT
    }

    pub fn new(
        id: impl Into<SharedString>,
        artwork: Artwork,
        width: f32,
        name: impl Into<SharedString>,
        caption: impl Into<SharedString>,
        palette: Palette,
        on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        let id = id.into();
        Self {
            artwork: artwork.hover_group(id.clone()),
            id,
            width,
            name: name.into(),
            caption: caption.into(),
            progress: None,
            is_focused: false,
            is_tab_stop: false,
            palette,
            on_click: Box::new(on_click),
        }
    }

    pub fn progress(mut self, progress: Option<f32>) -> Self {
        self.progress = progress;
        self
    }

    pub fn focused(mut self, is_focused: bool) -> Self {
        self.is_focused = is_focused;
        self
    }

    /// For a tile that isn't part of a wall the arrow keys move through.
    pub fn tab_stop(mut self) -> Self {
        self.is_tab_stop = true;
        self
    }
}

impl RenderOnce for Tile {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let palette = self.palette;
        let picture = div()
            .relative()
            .child(self.artwork)
            .children(self.progress.map(progress_bar))
            .when(self.is_focused, |picture| {
                picture.child(focus_ring(6., palette))
            });

        div()
            .id(ElementId::Name(self.id.clone()))
            .role(Role::Button)
            .aria_label(format!("{}, {}", self.name, self.caption))
            .group(self.id)
            .w(px(self.width))
            .flex_none()
            .cursor_pointer()
            .on_click(self.on_click)
            .when(self.is_tab_stop, |tile| {
                tile.tab_index(0)
                    .rounded(px(6.))
                    .focus_visible(|tile| tile.bg(palette.ground).shadow(outline(palette)))
            })
            .child(picture)
            .child(
                div()
                    .mt(px(10.))
                    .text_tile_name()
                    .truncate()
                    .child(self.name),
            )
            .child(
                div()
                    .text_caption()
                    .text_color(palette.ink3)
                    .truncate()
                    .child(self.caption),
            )
    }
}

/// Where the keyboard is: a line two pixels away from something with this corner radius.
pub fn focus_ring(radius: f32, palette: Palette) -> impl IntoElement {
    div()
        .absolute()
        .inset(px(-4.))
        .rounded(px(radius + 4.0))
        .border_2()
        .border_color(palette.ink)
}

/// The same line for something whose focus only GPUI knows of: a shadow is all it can add then.
/// The ground on top of the ink leaves its edge.
fn outline(palette: Palette) -> Vec<BoxShadow> {
    let layer = |colour: Rgba, spread: f32| BoxShadow {
        color: colour.into(),
        offset: point(px(0.), px(0.)),
        blur_radius: px(0.),
        spread_radius: px(spread),
        inset: false,
    };
    vec![layer(palette.ink, 6.), layer(palette.ground, 4.)]
}

fn progress_bar(progress: f32) -> impl IntoElement {
    let done = div()
        .h_full()
        .w(relative(progress.clamp(0.0, 1.0)))
        .rounded(px(2.))
        .bg(rgba(PROGRESS_DONE));
    div()
        .absolute()
        .left(px(10.))
        .right(px(10.))
        .bottom(px(10.))
        .h(px(3.))
        .rounded(px(2.))
        .bg(rgba(PROGRESS_REST))
        .child(done)
}
