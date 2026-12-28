use crate::{
    controls::{CONTROL_WIDTH, field_box},
    theme::Palette,
};
use gpui_kit::{
    Context, Entity, EventEmitter, IntoElement, Render, SharedString, Subscription, Window,
    base::input::{InputEvent, InputState},
    div,
    prelude::*,
    px,
};

/// A text that was changed, and left or confirmed with Enter.
pub struct Entered(pub String);

/// The field of a setting that is saved on its own.
pub struct TextSetting {
    /// Its name, which the page shows beside it.
    label: &'static str,
    input: Entity<InputState>,
    /// What the server has.
    saved: SharedString,
    /// Whether nothing may be entered, to go back to a usual value.
    can_be_empty: bool,
    _input: Subscription,
}

impl EventEmitter<Entered> for TextSetting {}

impl TextSetting {
    pub fn new(
        label: &'static str,
        hint: impl Into<SharedString>,
        can_be_empty: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let hint = hint.into();
        let input = cx.new(|cx| InputState::new(window, cx).placeholder(hint));
        let on_input = cx.subscribe_in(&input, window, |this, _, event, window, cx| {
            if matches!(event, InputEvent::PressEnter { .. } | InputEvent::Blur) {
                this.enter(window, cx);
            }
        });
        Self {
            label,
            input,
            saved: SharedString::default(),
            can_be_empty,
            _input: on_input,
        }
    }

    /// Shows what the server has, also when it refused what was entered.
    pub fn show(
        &mut self,
        saved: impl Into<SharedString>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.saved = saved.into();
        let saved = self.saved.clone();
        self.input
            .update(cx, |input, cx| input.set_value(saved, window, cx));
    }

    fn enter(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let typed = self.input.read(cx).value().trim().to_owned();
        if typed.is_empty() && !self.can_be_empty {
            let saved = self.saved.clone();
            return self.show(saved, window, cx);
        }
        if typed != self.saved.as_ref() {
            // Leaving the field after Enter must not save it again.
            self.saved = typed.clone().into();
            cx.emit(Entered(typed));
        }
    }
}

impl Render for TextSetting {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let palette = Palette::of(cx);
        div()
            .w(px(CONTROL_WIDTH))
            .child(field_box(self.label, &self.input, palette, window, cx))
    }
}
