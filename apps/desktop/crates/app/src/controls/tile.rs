use super::artwork::{Artwork, Shape};
use crate::theme::{Palette, TypeScale};
use gpui_kit::{
    App, ClickEvent, ElementId, IntoElement, RenderOnce, Role, SharedString, Window, div,
    prelude::*, px, relative, rgba,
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
