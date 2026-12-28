use super::key_stop::key_stop;
use crate::theme::Palette;
use gpui_kit::{
    App, FontWeight, IntoElement, RenderOnce, Role, SharedString, Toggled, Window, div, prelude::*,
    px,
};
use std::rc::Rc;

const PART_RADIUS: f32 = 5.0;

type OnChoose = Rc<dyn Fn(usize, &mut Window, &mut App)>;

/// A few choices side by side, of which one is taken.
#[derive(IntoElement)]
pub struct ChoiceBar {
    /// What is chosen here, for screen readers.
    label: &'static str,
    choices: Vec<SharedString>,
    chosen: usize,
    palette: Palette,
    on_choose: OnChoose,
}

impl ChoiceBar {
    pub fn new(
        label: &'static str,
        choices: impl IntoIterator<Item = impl Into<SharedString>>,
        chosen: usize,
        palette: Palette,
        on_choose: impl Fn(usize, &mut Window, &mut App) + 'static,
    ) -> Self {
        Self {
            label,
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
                let is_chosen = index == chosen;
                let part = div()
                    .id(index)
                    .role(Role::RadioButton)
                    .aria_label(name.clone())
                    .aria_toggled(if is_chosen {
                        Toggled::True
                    } else {
                        Toggled::False
                    })
                    .h(px(28.))
                    .px(px(10.))
                    .flex()
                    .flex_1()
                    .items_center()
                    .justify_center()
                    .rounded(px(PART_RADIUS))
                    .cursor_pointer()
                    .whitespace_nowrap()
                    .map(|part| {
                        if is_chosen {
                            part.bg(palette.ink)
                                .text_color(palette.on_ink)
                                .font_weight(FontWeight::SEMIBOLD)
                        } else {
                            part.text_color(palette.ink2)
                                .hover(|part| part.text_color(palette.ink))
                        }
                    })
                    .on_click(move |_, window, cx| on_choose(index, window, cx))
                    .child(name);
                key_stop(part, PART_RADIUS, palette).flex_1()
            });

        div()
            .id(self.label)
            .role(Role::RadioGroup)
            .aria_label(self.label)
            .flex()
            .gap(px(2.))
            .p(px(2.))
            .rounded(px(7.))
            .bg(palette.up2)
            .children(parts)
    }
}
