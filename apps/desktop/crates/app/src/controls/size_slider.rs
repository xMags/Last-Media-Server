use super::key_stop::focus_ring;
use crate::theme::Palette;
use gpui_kit::{
    App, Entity, FocusHandle, IntoElement, RenderOnce, Window,
    base::{Slider, SliderIndicator, SliderTrack, slider::SliderState},
    div,
    prelude::*,
    px, relative,
};

pub const SIZE_STEPS: usize = 5;
const TRACK_WIDTH: f32 = 84.0;
const HANDLE: f32 = 14.0;

/// The poster size, in five steps.
#[derive(IntoElement)]
pub struct SizeSlider {
    pub state: Entity<SliderState>,
    pub focus: FocusHandle,
    pub palette: Palette,
}

impl RenderOnce for SizeSlider {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let palette = self.palette;
        let at = self.state.read(cx).percentage().end;
        let is_focused = self.focus.is_focused(window) && window.last_input_was_keyboard();

        let track = div()
            .absolute()
            .left_0()
            .right_0()
            .top(px(8.5))
            .h(px(3.))
            .rounded(px(2.));
        let handle = div()
            .absolute()
            .left(relative(at))
            .top(px(3.))
            .ml(px(-HANDLE / 2.0))
            .size(px(HANDLE))
            .rounded_full()
            .bg(palette.ink2)
            .when(is_focused, |handle| {
                handle.child(focus_ring(HANDLE / 2.0, palette))
            });

        Slider::new(&self.state)
            .accessibility_label("Poster size")
            .track_focus(&self.focus)
            .w(px(TRACK_WIDTH + HANDLE))
            .h(px(20.))
            .mx(px(6.))
            .cursor_pointer()
            .child(
                SliderTrack::new(&self.state)
                    .size_full()
                    .px(px(HANDLE / 2.0))
                    .child(
                        SliderIndicator::new(&self.state)
                            .relative()
                            .size_full()
                            .child(track.bg(palette.line))
                            .child(handle),
                    ),
            )
    }
}
