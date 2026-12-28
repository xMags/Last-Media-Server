//! The top of film and show pages: the wide picture, and the title over it.

use super::browse::Sources;
use crate::{
    controls::{Artwork, Shape, back_link, heading, said},
    state::{PictureSize, Pictures},
    theme::{Layout, Palette, TypeScale},
};
use gpui_kit::{
    AnyElement, App, ClickEvent, Div, Entity, ImageSource, IntoElement, ObjectFit, Rgba,
    SharedString, Window, div, img, linear_color_stop, linear_gradient, prelude::*, px, rgb,
};
use lms_library::Title;

const BACKDROP_SHARE: f32 = 0.82;
/// The backdrop is gone after this much scrolling.
const FADE_DISTANCE: f32 = 320.0;
/// What has to stay visible under the title.
const BELOW_HERO: f32 = 372.0;
const HERO_SHARE: f32 = 0.44;
/// The way back is above an upright picture.
const ABOVE_UPRIGHT: f32 = 40.0;
const LOWEST_UPRIGHT: f32 = 240.0;
const TEXT_WIDTH: f32 = 640.0;
/// Wide enough to read the colour of a poster from.
const POSTER_WIDTH: f32 = 148.0;
const DESCRIPTION_WIDTH: f32 = 460.0;

/// What a page says about its film or show.
pub struct Hero {
    pub back_to: SharedString,
    pub name: String,
    pub line: String,
    /// `None` until the page's data arrived.
    pub overview: Option<String>,
    pub actions: Vec<AnyElement>,
    /// An upright picture beside the title, instead of a wide one behind it.
    pub upright: Option<Artwork>,
}

impl Hero {
    pub fn render(
        self,
        palette: Palette,
        window: &Window,
        on_back: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> impl IntoElement {
        let view = window.viewport_size();
        let layout = Layout::new(view.width);
        let actions = div()
            .pt(px(10.))
            .flex()
            .flex_wrap()
            .items_center()
            .gap(px(8.));

        let text = div()
            .pt(px(48.))
            .max_w(px(TEXT_WIDTH))
            .flex()
            .flex_col()
            .items_start()
            .gap(px(12.))
            .child(heading(self.name, 1).text_page_title(layout.is_narrow))
            .child(div().text_color(palette.ink2).child(said(self.line)))
            .children(self.overview.map(|overview| {
                div()
                    .max_w(px(DESCRIPTION_WIDTH))
                    .text_description()
                    .child(said(overview))
            }))
            .child(actions.children(self.actions));

        div()
            .min_h(px(hero_height(window)))
            .flex()
            .flex_col()
            .items_start()
            .px(px(layout.side))
            .pt(px(4.))
            .child(back_link(self.back_to, palette, on_back))
            .child(
                div()
                    .mt_auto()
                    .w_full()
                    .flex()
                    .map(|row| {
                        if layout.is_narrow {
                            row.flex_col_reverse()
                        } else {
                            row.items_end().justify_between().gap(px(48.))
                        }
                    })
                    .child(text)
                    .children(self.upright.map(Artwork::shadow)),
            )
    }
}

fn hero_height(window: &Window) -> f32 {
    let view = window.viewport_size();
    f32::from(view.height - px(BELOW_HERO)).min(f32::from(view.width) * HERO_SHARE)
}

/// How wide an upright picture beside the title is, for its width by its height.
pub fn upright_width(aspect: f32, window: &Window) -> f32 {
    let height = hero_height(window) - ABOVE_UPRIGHT;
    height.max(LOWEST_UPRIGHT) * aspect
}

/// The picture behind the title. It stays in place and fades while the page scrolls over it.
pub fn backdrop(
    pictures: &Entity<Pictures>,
    address: Option<&str>,
    scrolled: f32,
    palette: Palette,
    window: &mut Window,
    cx: &mut App,
) -> Option<AnyElement> {
    let address = address?;
    let view = window.viewport_size();
    let share = if Layout::new(view.width).is_narrow {
        1.0
    } else {
        BACKDROP_SHARE
    };
    let width = f32::from(view.width) * share;
    let height = Shape::Wide.height(width).min(view.height.into());
    let size = PictureSize::new(width, height, window.scale_factor());
    let picture = pictures.update(cx, |pictures, _| pictures.get(address, size))?;

    let arriving = if cx.reduce_motion() {
        1.0
    } else {
        picture.opacity()
    };
    if arriving < 1.0 {
        window.request_animation_frame();
    }
    let shown = (1.0 - scrolled / FADE_DISTANCE).clamp(0.0, 1.0);
    // Opacity works on each layer alone, which would show the picture's edges. Covering it all
    // with the page's colour fades it as one.
    let cover = Rgba {
        a: 1.0 - arriving * shown,
        ..palette.ground
    };
    let element = div()
        .absolute()
        .top_0()
        .right_0()
        .w(px(width))
        .h(px(height))
        .child(
            img(ImageSource::Render(picture.image))
                .size_full()
                .object_fit(ObjectFit::Cover),
        )
        .child(shade(
            180.0,
            Rgba {
                a: 0.6,
                ..rgb(0x000000)
            },
            0.22,
        ))
        .child(shade(90.0, palette.ground, 0.68))
        .child(shade(0.0, palette.ground, 0.52))
        .child(over_picture().bg(cover));
    Some(element.into_any_element())
}

/// From a colour to nothing, in the direction of `angle`.
fn shade(angle: f32, colour: Rgba, end: f32) -> impl IntoElement {
    let from = linear_color_stop(colour, 0.0);
    let to = linear_color_stop(Rgba { a: 0.0, ..colour }, end);
    over_picture().bg(linear_gradient(angle, from, to))
}

/// Covers the picture and a hair more to the left and below. Without that, a picture that ends
/// between two pixels shows along its edge as a bright line.
fn over_picture() -> Div {
    div()
        .absolute()
        .top_0()
        .right_0()
        .left(px(-1.))
        .bottom(px(-1.))
}

/// Dark in both themes, on the colour of the poster once that is known.
pub fn page_palette(title: &Title, sources: &Sources, cx: &App) -> Palette {
    let palette = Palette::dark();
    let colour = title
        .picture
        .as_ref()
        .and_then(|poster| sources.pictures.read(cx).colour(poster));
    colour.map_or(palette, |colour| palette.on(colour.film_page()))
}

/// Loads the poster if the page was opened without it having been on screen.
pub fn prepare_colour(title: &Title, sources: &Sources, window: &Window, cx: &mut App) {
    let Some(poster) = &title.picture else {
        return;
    };
    let width = POSTER_WIDTH;
    let size = PictureSize::new(width, Shape::Poster.height(width), window.scale_factor());
    sources.pictures.update(cx, |pictures, _| {
        if pictures.colour(poster).is_none() {
            pictures.prepare(poster, size);
        }
    });
}
