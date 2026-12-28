use crate::{
    controls::{Scroller, scroll_bar, wheel_area},
    theme::Palette,
};
use gpui_kit::{AnyElement, Context, Div, IntoElement, Stateful, div, prelude::*};

/// A scrolled page with its wheel and scrollbar.
pub struct PageFrame {
    content: Stateful<Div>,
    wheel: AnyElement,
    bar: AnyElement,
}

pub fn page_frame<T: 'static>(scroller: &Scroller, palette: Palette, cx: &Context<T>) -> PageFrame {
    PageFrame {
        content: div()
            .id("page")
            .size_full()
            .overflow_y_scroll()
            .track_scroll(scroller.handle())
            .text_color(palette.ink),
        wheel: wheel_area(scroller, cx.entity_id()).into_any_element(),
        bar: scroll_bar(scroller.handle(), palette).into_any_element(),
    }
}

impl PageFrame {
    pub fn child(mut self, child: impl IntoElement) -> Self {
        self.content = self.content.child(child);
        self
    }

    pub fn finish(self) -> impl IntoElement {
        div()
            .relative()
            .size_full()
            .child(self.content)
            .child(self.wheel)
            .child(self.bar)
    }
}
