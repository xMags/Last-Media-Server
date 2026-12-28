use crate::preferences::{Preferences, WindowPlace};
use gpui_kit::{
    App, Bounds, Entity, TitlebarOptions, Window, WindowBounds, WindowOptions, point, px, size,
};

const FIRST_WIDTH: f32 = 1280.0;
const FIRST_HEIGHT: f32 = 800.0;
const SMALLEST_WIDTH: f32 = 720.0;
const SMALLEST_HEIGHT: f32 = 520.0;
/// How much of the title bar has to be on a screen for the window to be reachable.
const REACHABLE: f32 = 100.0;

pub fn options(title: String, last: Option<WindowPlace>, cx: &App) -> WindowOptions {
    let first = size(px(FIRST_WIDTH), px(FIRST_HEIGHT));
    let bounds = last.filter(|place| is_reachable(*place, cx)).map_or_else(
        || WindowBounds::Windowed(Bounds::centered(None, first, cx)),
        restore,
    );

    WindowOptions {
        window_bounds: Some(bounds),
        window_min_size: Some(size(px(SMALLEST_WIDTH), px(SMALLEST_HEIGHT))),
        titlebar: Some(TitlebarOptions {
            title: Some(title.into()),
            appears_transparent: true,
            ..Default::default()
        }),
        ..Default::default()
    }
}

pub fn remember_place(preferences: &Entity<Preferences>, window: &Window, cx: &mut App) {
    let bounds = window.window_bounds();
    let place = bounds.get_bounds();
    let place = WindowPlace {
        x: place.origin.x.into(),
        y: place.origin.y.into(),
        width: place.size.width.into(),
        height: place.size.height.into(),
        maximised: matches!(bounds, WindowBounds::Maximized(_)),
    };
    preferences.update(cx, |preferences, cx| {
        preferences.change(|remembered| remembered.window = Some(place), cx);
    });
}

fn restore(place: WindowPlace) -> WindowBounds {
    let bounds = Bounds::new(
        point(px(place.x), px(place.y)),
        size(
            px(place.width.max(SMALLEST_WIDTH)),
            px(place.height.max(SMALLEST_HEIGHT)),
        ),
    );
    if place.maximised {
        WindowBounds::Maximized(bounds)
    } else {
        WindowBounds::Windowed(bounds)
    }
}

/// Whether the place is on a screen that is still connected.
fn is_reachable(place: WindowPlace, cx: &App) -> bool {
    let bar = Bounds::new(
        point(px(place.x), px(place.y)),
        size(px(place.width), px(super::BAR_HEIGHT)),
    );
    cx.displays().iter().any(|display| {
        let seen = display.bounds().intersect(&bar);
        seen.size.width >= px(REACHABLE) && seen.size.height > px(0.)
    })
}
