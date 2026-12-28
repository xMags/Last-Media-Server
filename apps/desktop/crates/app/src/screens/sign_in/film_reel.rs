//! The film reel behind the sleeve, and how it moves. Sizes and times are those of `sign-in.css` in
//! `apps/web/public/sign-in`.

use super::drawings::{FILM, FILM_HEIGHT, FILM_LENGTH, REEL, REEL_SIZE, WINDINGS};
use gpui_kit::{
    App, BoxShadow, Div, Image, ImageFormat, Transformation, Window, base::animation::cubic_bezier,
    div, img, linear_color_stop, linear_gradient, point, prelude::*, px, rgb, rgba,
};
use std::{
    f32::consts::TAU,
    sync::{Arc, LazyLock},
    time::{Duration, Instant},
};

const REEL_LEFT: f32 = 250.0;
const REEL_TOP: f32 = 25.0;
const FILM_LEFT: f32 = 485.0;
const FILM_TOP: f32 = 417.0;
/// The wound film doesn't reach the edge of the reel.
const WINDINGS_SIZE: f32 = 430.0;

/// At normal speed.
const TURN_SECONDS: f32 = 20.0;
const FILM_SECONDS: f32 = 6.0;
const BUSY_SPEED: f32 = 4.0;
/// How long the reel takes to get most of the way to another speed.
const SPEED_UP_SECONDS: f32 = 0.25;
/// After a pause, such as a window that was minimised, it goes on from where it was.
const LONGEST_FRAME: Duration = Duration::from_millis(100);

const SLEEVE_APPEARS: Part = Part::new(0.0, 0.35);
const SLEEVE_RISES: Part = Part::new(0.0, 0.7);
const REEL_SLIDES: Part = Part::new(0.35, 1.2);
const FILM_UNROLLS: Part = Part::new(1.35, 1.1);
const SLEEVE_RISE: f32 = 18.0;
const REEL_SLIDE: f32 = 200.0;
/// A sixth of a turn, in seconds of turning.
const REEL_ROLL: f32 = TURN_SECONDS / 6.0;

/// The light on the metal: a picture, since it goes around the reel. It stays while the reel turns.
static LIGHT: LazyLock<Arc<Image>> = LazyLock::new(|| {
    let file = include_bytes!("../../../sign-in/reel-light.png");
    Arc::new(Image::from_bytes(ImageFormat::Png, file.to_vec()))
});

/// A part of what happens when the page opens.
struct Part {
    begins: f32,
    seconds: f32,
}

impl Part {
    const fn new(begins: f32, seconds: f32) -> Self {
        Self { begins, seconds }
    }

    fn progress(&self, open_seconds: f32) -> f32 {
        ((open_seconds - self.begins) / self.seconds).clamp(0.0, 1.0)
    }
}

/// Where everything is at the moment.
#[derive(Clone, Copy)]
pub struct Pose {
    pub sleeve_opacity: f32,
    pub sleeve_drop: f32,
    /// Not before the sleeve has appeared, or it would show through.
    is_reel_shown: bool,
    reel_shift: f32,
    /// How long the reel has turned, in seconds at normal speed.
    turned: f32,
    /// How much of the film has come out, from 0 to 1.
    unrolled: f32,
}

impl Pose {
    const REST: Self = Self {
        sleeve_opacity: 1.0,
        sleeve_drop: 0.0,
        is_reel_shown: true,
        reel_shift: 0.0,
        turned: 0.0,
        unrolled: 1.0,
    };
}

pub struct FilmReel {
    last_frame: Option<Instant>,
    open_seconds: f32,
    turned: f32,
    speed: f32,
}

impl FilmReel {
    pub fn new() -> Self {
        Self {
            last_frame: None,
            open_seconds: 0.0,
            turned: 0.0,
            speed: 1.0,
        }
    }

    /// Goes on to this frame and asks for the next one. It runs faster while `is_busy`.
    pub fn advance(&mut self, is_busy: bool, window: &Window, cx: &App) -> Pose {
        if cx.reduce_motion() {
            return Pose::REST;
        }
        window.request_animation_frame();

        let now = Instant::now();
        let passed = self
            .last_frame
            .replace(now)
            .map_or(Duration::ZERO, |last| now - last);
        self.pass(passed.min(LONGEST_FRAME).as_secs_f32(), is_busy);
        self.pose()
    }

    fn pass(&mut self, seconds: f32, is_busy: bool) {
        let wanted = if is_busy { BUSY_SPEED } else { 1.0 };
        let change = 1.0 - (-seconds / SPEED_UP_SECONDS).exp();
        self.speed += (wanted - self.speed) * change;
        self.open_seconds += seconds;
        // Both the reel and the film are back where they began after this time, so nothing jumps.
        self.turned = (self.turned + seconds * self.speed) % (TURN_SECONDS * FILM_SECONDS);
    }

    fn pose(&self) -> Pose {
        let ease_out = cubic_bezier(0.0, 0.0, 0.58, 1.0);
        let decelerate = cubic_bezier(0.2, 0.8, 0.2, 1.0);
        let sleeve = decelerate(SLEEVE_RISES.progress(self.open_seconds));
        let reel = decelerate(REEL_SLIDES.progress(self.open_seconds));
        let film = cubic_bezier(0.45, 0.0, 0.25, 1.0)(FILM_UNROLLS.progress(self.open_seconds));
        Pose {
            sleeve_opacity: ease_out(SLEEVE_APPEARS.progress(self.open_seconds)),
            sleeve_drop: SLEEVE_RISE * (1.0 - sleeve),
            is_reel_shown: self.open_seconds >= REEL_SLIDES.begins,
            reel_shift: -(1.0 - reel),
            turned: self.turned,
            unrolled: film,
        }
    }
}

/// The reel and its film, for behind the sleeve. Measured from the sleeve's corner of the page.
pub fn film_reel(pose: Pose, window: &Window) -> Div {
    div()
        .absolute()
        .inset_0()
        .when(pose.is_reel_shown, |place| {
            place.child(film(pose, window)).child(reel(pose))
        })
}

fn reel(pose: Pose) -> Div {
    // It turns against the clock, and rolls the other way while it slides out.
    let turns = (pose.reel_shift * REEL_ROLL - pose.turned) / TURN_SECONDS;
    let turned = Transformation::rotate(gpui_kit::radians(turns * TAU));
    let shapes = REEL
        .iter()
        .map(|shape| shape.draw().size_full().with_transformation(turned));
    let windings = div()
        .absolute()
        .inset(px((REEL_SIZE - WINDINGS_SIZE) / 2.0))
        .rounded_full()
        .bg(rgb(0x1b1820))
        .shadow(vec![shadow(34.0, 70.0, 10.0, 0.6)])
        .child(WINDINGS.draw().size_full());
    div()
        .absolute()
        .left(px(REEL_LEFT + pose.reel_shift * REEL_SLIDE))
        .top(px(REEL_TOP))
        .size(px(REEL_SIZE))
        .child(windings)
        .children(shapes)
        .child(img(LIGHT.clone()).absolute().size_full())
}

fn film(pose: Pose, window: &Window) -> Div {
    let width = f32::from(window.viewport_size().width);
    let run = pose.turned / FILM_SECONDS * FILM_LENGTH % FILM_LENGTH;
    // Places are rounded to whole pixels of the screen, which would make a slow film tremble. So
    // the shapes are put on a whole one, and drawn the rest of the way further.
    let scale = window.scale_factor();
    let whole = (run * scale).floor() / scale;
    let rest = Transformation::translate(point(px(run - whole), px(0.0)));

    let lengths = (width / FILM_LENGTH).ceil() as usize + 1;
    let shapes = (0..lengths).flat_map(|number| {
        let left = whole + (number as f32 - 1.0) * FILM_LENGTH;
        FILM.iter().map(move |shape| {
            shape
                .draw()
                .left(px(left))
                .top_0()
                .w(px(FILM_LENGTH))
                .h(px(FILM_HEIGHT))
                .with_transformation(rest)
        })
    });
    let ground = rgba(0x121117bf);
    let end = div()
        .absolute()
        .top_0()
        .left_0()
        .w(px(width))
        .h_full()
        .bg(linear_gradient(
            90.0,
            linear_color_stop(ground.alpha(0.0), 0.2),
            linear_color_stop(ground, 1.0),
        ));
    let strip = div()
        .size_full()
        .relative()
        .overflow_hidden()
        .bg(rgb(0x17151c))
        .children(shapes)
        .child(end);
    div()
        .absolute()
        .left(px(FILM_LEFT))
        .top(px(FILM_TOP))
        .w(px(width * pose.unrolled))
        .h(px(FILM_HEIGHT))
        .shadow(vec![shadow(14.0, 26.0, 0.0, 0.5)])
        .child(strip)
}

/// With the values it would have on the web page, where a blur reaches half as far.
pub fn shadow(down: f32, blur: f32, spread: f32, opacity: f32) -> BoxShadow {
    BoxShadow::new(px(0.0), px(down), gpui_kit::black().opacity(opacity))
        .blur_radius(px(blur / 2.0))
        .spread_radius(px(spread))
}

#[cfg(test)]
mod tests {
    use super::*;

    const FRAME: f32 = 1.0 / 60.0;

    fn run(reel: &mut FilmReel, seconds: f32, is_busy: bool) {
        for _ in 0..(seconds / FRAME).round() as usize {
            reel.pass(FRAME, is_busy);
        }
    }

    #[test]
    fn everything_ends_in_the_place_it_has_without_motion() {
        let mut reel = FilmReel::new();
        assert_eq!(reel.pose().sleeve_opacity, 0.0);
        assert_eq!(reel.pose().unrolled, 0.0);
        assert!(!reel.pose().is_reel_shown);

        while !reel.pose().is_reel_shown {
            reel.pass(FRAME, false);
        }
        assert_eq!(reel.pose().sleeve_opacity, 1.0);

        run(&mut reel, 3.0, false);
        let pose = reel.pose();
        assert_eq!(pose.sleeve_opacity, Pose::REST.sleeve_opacity);
        assert_eq!(pose.sleeve_drop, Pose::REST.sleeve_drop);
        assert_eq!(pose.is_reel_shown, Pose::REST.is_reel_shown);
        assert_eq!(pose.reel_shift, Pose::REST.reel_shift);
        assert_eq!(pose.unrolled, Pose::REST.unrolled);
    }

    #[test]
    fn the_reel_never_jumps_when_its_speed_changes() {
        let mut reel = FilmReel::new();
        run(&mut reel, 5.0, false);
        for is_busy in [true, false] {
            for _ in 0..120 {
                let before = reel.turned;
                reel.pass(FRAME, is_busy);
                assert!(reel.turned - before <= FRAME * BUSY_SPEED * 1.01);
                assert!(reel.turned > before);
            }
        }
        assert!((reel.speed - 1.0).abs() < 0.01);
    }
}
