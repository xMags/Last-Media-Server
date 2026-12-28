use super::{
    artwork::{Artwork, Shape},
    key_stop::focus_ring,
};
use crate::theme::{Palette, TypeScale};
use gpui_kit::{
    App, ClickEvent, ElementId, FocusHandle, IntoElement, RenderOnce, Role, SharedString, Window,
    div, prelude::*, px, relative, rgba,
};

const PICTURE_RADIUS: f32 = 6.0;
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
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let palette = self.palette;
        let id = ElementId::Name(self.id.clone());
        let focus = self.is_tab_stop.then(|| own_focus(id.clone(), window, cx));
        let has_keyboard = focus.as_ref().map_or(self.is_focused, |focus| {
            focus.is_focused(window) && window.last_input_was_keyboard()
        });
        let label = if self.caption.is_empty() {
            self.name.clone()
        } else {
            format!("{}, {}", self.name, self.caption).into()
        };
        let picture = div()
            .relative()
            .child(self.artwork)
            .children(self.progress.map(progress_bar))
            .when(has_keyboard, |picture| {
                picture.child(focus_ring(PICTURE_RADIUS, palette))
            });

        div()
            .id(id)
            .role(Role::Button)
            .aria_label(label)
            .group(self.id)
            .w(px(self.width))
            .flex_none()
            .cursor_pointer()
            .on_click(self.on_click)
            .when_some(focus, |tile, focus| tile.track_focus(&focus))
            // In a wall the wall itself has the focus.
            .when(self.is_focused, |tile| tile.aria_active_descendant())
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

fn own_focus(id: ElementId, window: &mut Window, cx: &mut App) -> FocusHandle {
    let focus = window.use_keyed_state(id, cx, |_, cx| cx.focus_handle().tab_stop(true));
    focus.read(cx).clone()
}

/// Over the lower edge of a picture: how much of it was watched, from 0 to 1.
pub fn progress_bar(progress: f32) -> impl IntoElement {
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
