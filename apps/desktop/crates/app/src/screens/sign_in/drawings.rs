//! The film reel and its film as shapes of one colour each, lying on one another: only those can be
//! turned. They match `reel.svg` and `film.svg` in `apps/web/public/sign-in`.

use gpui_kit::{Rgba, Svg, prelude::*, rgb, rgba, svg};
use std::{f32::consts::TAU, sync::LazyLock};

pub const REEL_SIZE: f32 = 470.0;
/// The film repeats after this length.
pub const FILM_LENGTH: f32 = 384.0;
pub const FILM_HEIGHT: f32 = 72.0;

const DARK: u32 = 0x121117;
const PAPER: u32 = 0xf6f2ea;

const HOLES: usize = 5;
const PICTURE_TOP: f32 = 12.0;

pub static REEL: LazyLock<Vec<Shape>> = LazyLock::new(reel);
/// The film that is wound on the reel, seen through its holes.
pub static WINDINGS: LazyLock<Shape> = LazyLock::new(windings);
pub static FILM: LazyLock<Vec<Shape>> = LazyLock::new(film);

pub struct Shape {
    colour: Rgba,
    drawing: String,
}

impl Shape {
    pub fn draw(&self) -> Svg {
        svg()
            .data(self.drawing.as_bytes())
            .absolute()
            .text_color(self.colour)
    }

    fn on_reel(colour: Rgba, shapes: impl AsRef<str>) -> Self {
        Self::new(colour, REEL_SIZE, REEL_SIZE, shapes.as_ref())
    }

    fn on_film(colour: Rgba, shapes: impl AsRef<str>) -> Self {
        Self::new(colour, FILM_LENGTH, FILM_HEIGHT, shapes.as_ref())
    }

    fn new(colour: Rgba, width: f32, height: f32, shapes: &str) -> Self {
        let size = format!(r#"viewBox="0 0 {width} {height}""#);
        Self {
            colour,
            drawing: format!(r#"<svg xmlns="http://www.w3.org/2000/svg" {size}>{shapes}</svg>"#),
        }
    }
}

fn reel() -> Vec<Shape> {
    const MIDDLE: f32 = REEL_SIZE / 2.0;
    let disc = |radius: f32| format!(r#"<circle cx="{MIDDLE}" cy="{MIDDLE}" r="{radius}"/>"#);
    let holes = around(136.0, 18.0);
    let small_holes = around(203.0, 54.0);

    let mut face = circle_path(MIDDLE, MIDDLE, 234.0);
    face.extend(holes.map(|(x, y)| circle_path(x, y, 58.0)));
    face.extend(small_holes.map(|(x, y)| circle_path(x, y, 9.0)));
    let rims: String = holes.map(|(x, y)| ring(x, y, 60.0, 2.0)).concat();
    let keys: String = [0, 120, 240]
        .map(|turn| {
            let place = format!(r#"transform="rotate({turn} {MIDDLE} {MIDDLE})""#);
            format!(r#"<rect x="231" y="211" width="8" height="12" rx="1.5" {place}/>"#)
        })
        .concat();

    vec![
        Shape::on_reel(
            rgb(0xaeb2bd),
            format!(r#"<path fill-rule="evenodd" d="{face}"/>"#),
        ),
        Shape::on_reel(rgba(0xffffff59), rims),
        Shape::on_reel(rgba(0x1211172e), ring(MIDDLE, MIDDLE, 228.0, 3.0)),
        Shape::on_reel(rgb(0x1b1a22), disc(62.0)),
        Shape::on_reel(rgb(0xff8c38), disc(56.0)),
        Shape::on_reel(rgba(0x12111733), ring(MIDDLE, MIDDLE, 48.0, 1.5)),
        Shape::on_reel(rgb(DARK), disc(16.0) + &keys),
    ]
}

fn windings() -> Shape {
    const FIRST: usize = 15;
    const LAST: usize = 54;
    const DISTANCE: f32 = 4.0;
    let middle = REEL_SIZE / 2.0;
    let rings: String = (FIRST..LAST)
        .map(|number| ring(middle, middle, number as f32 * DISTANCE, 2.0))
        .collect();
    Shape::on_reel(rgb(0x2a2530), rings)
}

fn film() -> Vec<Shape> {
    let sprockets: String = (0..FILM_LENGTH as usize / 16)
        .flat_map(|number| [(number * 16 + 4, 3.5), (number * 16 + 4, 63.5)])
        .map(|(x, y)| format!(r#"<rect x="{x}" y="{y}" width="8" height="5" rx="1.2"/>"#))
        .collect();
    let mut film = vec![Shape::on_film(rgba(0xe9e4f5d1), sprockets)];
    for (left, scene) in [(8, SUNSET), (104, SAILING), (200, CITY), (296, MOUNTAINS)] {
        film.extend(scene.iter().map(|(colour, shapes)| {
            let place = format!(r#"transform="translate({left} {PICTURE_TOP})""#);
            Shape::on_film(rgb(*colour), format!("<g {place}>{shapes}</g>"))
        }));
    }
    film
}

/// A picture on the film, 80 by 48: colours with their shapes, the lowest first.
type Scene = &'static [(u32, &'static str)];

const SUNSET: Scene = &[
    (0xff8c38, r#"<rect width="80" height="48"/>"#),
    (0xffd9a8, r#"<circle cx="54" cy="27" r="11"/>"#),
    (0xa33a2c, r#"<path d="M0 48V34Q18 24 36 33T80 30V48Z"/>"#),
];

const SAILING: Scene = &[
    (0x2c2466, r#"<rect width="80" height="48"/>"#),
    (0x4a3aa8, r#"<rect y="31" width="80" height="17"/>"#),
    (
        PAPER,
        r#"<circle cx="24" cy="15" r="6"/><path d="M34 31l10-14v14zM46 31V20l8 11z"/>"#,
    ),
];

const CITY: Scene = &[
    (0xff4f9a, r#"<rect width="80" height="48"/>"#),
    (
        0x5b1a4e,
        r#"<path d="M6 48V26h12v22zM20 48V16h14v32zM36 48V30h10v18zM48 48V11h12v37zM62 48V24h13v24z"/>"#,
    ),
];

const MOUNTAINS: Scene = &[
    (0x8259ff, r#"<rect width="80" height="48"/>"#),
    (0x33218a, r#"<path d="M0 48L26 15L44 38L56 24L80 48Z"/>"#),
    (PAPER, r#"<path d="M26 15l8 10-8 3-7-4z"/>"#),
];

/// Places evenly around the middle of the reel, the first one at `first_degrees`.
fn around(distance: f32, first_degrees: f32) -> [(f32, f32); HOLES] {
    let middle = REEL_SIZE / 2.0;
    std::array::from_fn(|number| {
        let angle = first_degrees.to_radians() + TAU * number as f32 / HOLES as f32;
        let (down, right) = angle.sin_cos();
        (middle + distance * right, middle + distance * down)
    })
}

fn circle_path(x: f32, y: f32, radius: f32) -> String {
    let (left, width) = (x - radius, 2.0 * radius);
    format!("M{left} {y}a{radius} {radius} 0 1 0 {width} 0a{radius} {radius} 0 1 0 -{width} 0Z")
}

fn ring(x: f32, y: f32, radius: f32, width: f32) -> String {
    let stroke = format!(r##"fill="none" stroke="#000" stroke-width="{width}""##);
    format!(r#"<circle cx="{x}" cy="{y}" r="{radius}" {stroke}/>"#)
}
