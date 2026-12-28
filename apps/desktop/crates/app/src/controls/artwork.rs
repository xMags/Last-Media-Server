use crate::{
    state::{PictureSize, Pictures},
    theme::{Palette, TypeScale},
};
use gpui_kit::{
    App, BoxShadow, Entity, ImageSource, IntoElement, ObjectFit, RenderOnce, SharedString, Window,
    div, hsla, img, point, prelude::*, px, rgba,
};

/// Over the picture while the pointer is on it.
const HOVER_LIGHT: u32 = 0xffffff1a;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Shape {
    Poster,
    Cover,
    Wide,
}

impl Shape {
    pub fn height(self, width: f32) -> f32 {
        match self {
            Self::Poster => width * 1.5,
            Self::Cover => width,
            Self::Wide => width * 9.0 / 16.0,
        }
    }
}

/// A poster, cover or wide picture in its place, whether it is loaded yet or not.
#[derive(IntoElement)]
pub struct Artwork {
    pictures: Entity<Pictures>,
    address: Option<SharedString>,
    name: SharedString,
    shape: Shape,
    width: f32,
    radius: f32,
    has_shadow: bool,
    /// The group whose hover lightens the picture.
    hover_group: Option<SharedString>,
    palette: Palette,
}

impl Artwork {
    pub fn new(
        pictures: &Entity<Pictures>,
        address: Option<impl Into<SharedString>>,
        name: impl Into<SharedString>,
        shape: Shape,
        width: f32,
        palette: Palette,
    ) -> Self {
        Self {
            pictures: pictures.clone(),
            address: address.map(Into::into),
            name: name.into(),
            shape,
            width,
            radius: 6.0,
            has_shadow: false,
            hover_group: None,
            palette,
        }
    }

    pub fn radius(mut self, radius: f32) -> Self {
        self.radius = radius;
        self
    }

    pub fn shadow(mut self) -> Self {
        self.has_shadow = true;
        self
    }

    pub fn hover_group(mut self, group: impl Into<SharedString>) -> Self {
        self.hover_group = Some(group.into());
        self
    }
}

impl RenderOnce for Artwork {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self { width, palette, .. } = self;
        let height = self.shape.height(width);
        let radius = px(self.radius);
        let size = PictureSize::new(width, height, window.scale_factor());

        let (picture, is_missing) = match &self.address {
            Some(address) => self.pictures.update(cx, |pictures, _| {
                (pictures.get(address, size), pictures.is_missing(address))
            }),
            None => (None, true),
        };
        let opacity = match &picture {
            Some(picture) if !cx.reduce_motion() => picture.opacity(),
            _ => 1.0,
        };
        if opacity < 1.0 {
            window.request_animation_frame();
        }

        let shows_name = is_missing && self.width >= 100.0;
        let edge = div()
            .absolute()
            .inset_0()
            .rounded(radius)
            .border_1()
            .border_color(palette.edge);
        div()
            .relative()
            .flex_none()
            .w(px(width))
            .h(px(height))
            .rounded(radius)
            .bg(palette.up)
            // The empty place is see-through, so a shadow would show inside it.
            .when(self.has_shadow && picture.is_some(), |art| {
                art.shadow(soft_shadow())
            })
            .children(picture.map(|picture| {
                img(ImageSource::Render(picture.image))
                    .size_full()
                    .rounded(radius)
                    .object_fit(ObjectFit::Cover)
                    .opacity(opacity)
            }))
            .when(shows_name, |art| {
                art.child(
                    div()
                        .absolute()
                        .inset_0()
                        .p(px(10.))
                        .flex()
                        .items_center()
                        .justify_center()
                        .text_center()
                        .overflow_hidden()
                        .text_tile_name()
                        .text_color(palette.ink2)
                        .child(div().w_full().child(self.name)),
                )
            })
            .child(edge.when_some(self.hover_group, |edge, group| {
                edge.group_hover(group, |edge| edge.bg(rgba(HOVER_LIGHT)))
            }))
    }
}

fn soft_shadow() -> Vec<BoxShadow> {
    let shadow = |down: f32, blur: f32, alpha: f32| BoxShadow {
        color: hsla(0., 0., 0., alpha),
        offset: point(px(0.), px(down)),
        blur_radius: px(blur),
        spread_radius: px(0.),
        inset: false,
    };
    vec![shadow(1., 2., 0.25), shadow(6., 16., 0.18)]
}
