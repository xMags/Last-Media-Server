use crate::theme::Palette;
use gpui_kit::{
    App, DispatchPhase, EntityId, HitboxBehavior, Hsla, IntoElement, ScrollDelta, ScrollEvent,
    ScrollHandle, Styled, Window,
    base::{Scrollbar, ScrollbarHandle, ScrollbarMode},
    canvas, point, px,
};
use lms_library::Glide;
use std::{cell::Cell, rc::Rc, time::Instant};

const LINE_HEIGHT: f32 = 36.0;
/// The space kept around something that is scrolled into view.
const REVEAL_MARGIN: f32 = 16.0;

/// Scrolls a page, smoothly when it is done with a mouse wheel. GPUI on its own jumps by whole
/// turns of the wheel. Touchpads already send small steps and are left alone.
#[derive(Clone)]
pub struct Scroller(Rc<Scrolling>);

struct Scrolling {
    handle: ScrollHandle,
    glide: Cell<Glide>,
    last_step: Cell<Instant>,
}

impl Scroller {
    pub fn new(handle: ScrollHandle) -> Self {
        let glide = Cell::default();
        Self(Rc::new(Scrolling {
            handle,
            glide,
            last_step: Cell::new(Instant::now()),
        }))
    }

    pub fn handle(&self) -> &ScrollHandle {
        &self.0.handle
    }

    /// How far down the page is.
    pub fn position(&self) -> f32 {
        -f32::from(self.0.handle.offset().y)
    }

    pub fn jump_to(&self, position: f32) {
        self.stop();
        self.place(position);
    }

    pub fn jump_to_end(&self) {
        self.jump_to(self.furthest());
    }

    /// Scrolls just far enough to show what lies between `top` and `bottom`.
    pub fn reveal(&self, top: f32, bottom: f32) {
        let seen = f32::from(self.0.handle.bounds().size.height);
        let position = self.position();
        let above = (top - REVEAL_MARGIN).max(0.0);
        let below = bottom + REVEAL_MARGIN - seen;
        if above < position {
            self.jump_to(above);
        } else if below > position {
            self.jump_to(below.min(above));
        }
    }

    fn stop(&self) {
        self.0.glide.set(Glide::default());
    }

    fn place(&self, position: f32) {
        self.0.handle.set_offset(point(px(0.), px(-position)));
    }

    fn furthest(&self) -> f32 {
        f32::from(self.0.handle.max_offset().y)
    }

    fn turn_wheel(&self, lines: f32, view: EntityId, window: &Window, cx: &mut App) {
        let distance = -lines * LINE_HEIGHT;
        if cx.reduce_motion() {
            self.jump_to((self.position() + distance).clamp(0.0, self.furthest()));
            cx.notify(view);
            return;
        }

        let mut glide = self.0.glide.get();
        let was_moving = glide.is_moving();
        glide.push(self.position(), distance, self.furthest());
        self.0.glide.set(glide);
        if !was_moving {
            self.0.last_step.set(Instant::now());
            self.glide_on(view, window);
        }
    }

    fn glide_on(&self, view: EntityId, window: &Window) {
        let this = self.clone();
        window.on_next_frame(move |window, cx| {
            let mut glide = this.0.glide.get();
            if !glide.is_moving() {
                return;
            }
            let now = Instant::now();
            let elapsed = now - this.0.last_step.replace(now);
            this.place(glide.advance(this.position(), elapsed));
            this.0.glide.set(glide);
            cx.notify(view);
            this.glide_on(view, window);
        });
    }
}

/// Lies over a scrolled page and catches the mouse wheel before GPUI does.
pub fn wheel_area(scroller: &Scroller, view: EntityId) -> impl IntoElement + use<> {
    let scroller = scroller.clone();
    canvas(
        |bounds, window, _| window.insert_hitbox(bounds, HitboxBehavior::Normal),
        move |_, hitbox, window, _| {
            window.on_mouse_event(move |event: &ScrollEvent, phase, window, cx| {
                let ScrollDelta::Lines(lines) = event.delta else {
                    return scroller.stop();
                };
                let is_ours = phase == DispatchPhase::Capture
                    && lines.y != 0.0
                    && hitbox.should_handle_scroll(window);
                if is_ours {
                    scroller.turn_wheel(lines.y, view, window, cx);
                    cx.stop_propagation();
                }
            });
        },
    )
    .absolute()
    .inset_0()
}

/// Shows while scrolling and under the pointer, and can be dragged.
pub fn scroll_bar<H: ScrollbarHandle + Clone>(
    handle: &H,
    palette: Palette,
) -> impl IntoElement + use<H> {
    let resting: Hsla = palette.ink.into();
    Scrollbar::vertical(handle)
        .mode(ScrollbarMode::Scrolling)
        .styles(|styles| {
            styles
                .thumb(|thumb| thumb.bg(resting.opacity(0.25)))
                .thumb_hover(|thumb| thumb.bg(resting.opacity(0.4)))
                .thumb_active(|thumb| thumb.bg(resting.opacity(0.5)))
        })
}
