use crate::theme::Palette;
use gpui_kit::{
    App, ElementId, FontWeight, IntoElement, RenderOnce, SharedString, Window, div, prelude::*, px,
};
use std::rc::Rc;

type OnChoose = Rc<dyn Fn(usize, &mut Window, &mut App)>;

/// A few choices side by side, of which one is taken.
#[derive(IntoElement)]
pub struct ChoiceBar {
    id: ElementId,
    choices: Vec<SharedString>,
    chosen: usize,
    palette: Palette,
    on_choose: OnChoose,
}

impl ChoiceBar {
    pub fn new(
        id: impl Into<ElementId>,
        choices: impl IntoIterator<Item = impl Into<SharedString>>,
        chosen: usize,
        palette: Palette,
        on_choose: impl Fn(usize, &mut Window, &mut App) + 'static,
    ) -> Self {
        Self {
            id: id.into(),
            choices: choices.into_iter().map(Into::into).collect(),
            chosen,
            palette,
            on_choose: Rc::new(on_choose),
        }
    }
}

impl RenderOnce for ChoiceBar {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            chosen,
            palette,
            on_choose,
            ..
        } = self;
        let parts = self
            .choices
            .into_iter()
            .enumerate()
            .map(move |(index, name)| {
                let on_choose = on_choose.clone();
                div()
                    .id(index)
                    .aria_label(name.clone())
                    .tab_index(0)
                    .h(px(28.))
                    .px(px(10.))
                    .flex()
                    .flex_1()
                    .items_center()
                    .justify_center()
                    .rounded(px(5.))
                    .cursor_pointer()
                    .whitespace_nowrap()
                    .border_2()
                    .border_color(gpui_kit::transparent_black())
                    .focus_visible(|part| part.border_color(palette.ink3))
                    .map(|part| {
                        if index == chosen {
                            part.bg(palette.ink)
                                .text_color(palette.on_ink)
                                .font_weight(FontWeight::SEMIBOLD)
                        } else {
                            part.text_color(palette.ink2)
                                .hover(|part| part.text_color(palette.ink))
                        }
                    })
                    .on_click(move |_, window, cx| on_choose(index, window, cx))
                    .child(name)
            });

        div()
            .id(self.id)
            .flex()
            .gap(px(2.))
            .p(px(2.))
            .rounded(px(7.))
            .bg(palette.up2)
            .children(parts)
    }
}
