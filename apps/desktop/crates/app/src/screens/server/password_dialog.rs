use super::{dialogs::DialogEnd, hint};
use crate::{
    controls::{button, dialog, field, main_button},
    state::Session,
    theme::Palette,
};
use gpui_kit::{
    App, ClickEvent, Context, Entity, EventEmitter, FocusHandle, Focusable, IntoElement, Render,
    SharedString, Subscription, Task, Window,
    base::input::{InputEvent, InputState},
    prelude::*,
};
use lms_api::{Client, Error};

const SHORTEST_PASSWORD: usize = 8;

/// Changes the password of whoever is signed in.
pub struct PasswordDialog {
    session: Entity<Session>,
    current: Entity<InputState>,
    next: Entity<InputState>,
    again: Entity<InputState>,
    saving: Option<Task<()>>,
    problem: Option<SharedString>,
    focus: FocusHandle,
    _inputs: Vec<Subscription>,
}

impl EventEmitter<DialogEnd> for PasswordDialog {}

impl PasswordDialog {
    pub fn new(session: Entity<Session>, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let [current, next, again] =
            std::array::from_fn(|_| cx.new(|cx| InputState::new(window, cx).masked(true)));
        let inputs = [&current, &next, &again].map(|input| {
            cx.subscribe_in(input, window, |this, _, event, _, cx| {
                if matches!(event, InputEvent::PressEnter { .. }) {
                    this.submit(cx);
                }
            })
        });
        Self {
            session,
            current,
            next,
            again,
            saving: None,
            problem: None,
            focus: cx.focus_handle(),
            _inputs: inputs.into(),
        }
    }

    fn submit(&mut self, cx: &mut Context<Self>) {
        if self.saving.is_some() {
            return;
        }
        let value = |input: &Entity<InputState>| input.read(cx).value().to_string();
        let (current, next) = (value(&self.current), value(&self.next));
        if current.is_empty() {
            return self.show_problem("Enter your current password.", cx);
        }
        if next.chars().count() < SHORTEST_PASSWORD {
            return self.show_problem("Choose a password of at least 8 characters.", cx);
        }
        if next != value(&self.again) {
            return self.show_problem("The passwords don't match.", cx);
        }

        self.problem = None;
        let ask = move |client: &Client| client.change_password(&current, &next);
        let answer = self
            .session
            .update(cx, |session, cx| session.request(ask, cx));
        self.saving = Some(cx.spawn(async move |this, cx| {
            let answer = answer.await;
            this.update(cx, |this, cx| this.finish(answer, cx)).ok();
        }));
        cx.notify();
    }

    fn finish(&mut self, answer: Result<(), Error>, cx: &mut Context<Self>) {
        self.saving = None;
        match answer {
            Ok(()) => cx.emit(DialogEnd::Done),
            Err(error) => self.show_problem(error.to_string(), cx),
        }
        cx.notify();
    }

    fn show_problem(&mut self, problem: impl Into<SharedString>, cx: &mut Context<Self>) {
        self.problem = Some(problem.into());
        cx.notify();
    }

    fn cancel(&mut self, cx: &mut Context<Self>) {
        if self.saving.is_none() {
            cx.emit(DialogEnd::Cancelled);
        }
    }
}

impl Focusable for PasswordDialog {
    fn focus_handle(&self, cx: &App) -> FocusHandle {
        self.current.focus_handle(cx)
    }
}

impl Render for PasswordDialog {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let palette = Palette::of(cx);
        let is_saving = self.saving.is_some();
        let close = cx.listener(|this, _: &ClickEvent, _, cx| this.cancel(cx));
        let cancel = cx.listener(|this, _: &ClickEvent, _, cx| this.cancel(cx));
        let enter = cx.listener(|this, _: &ClickEvent, _, cx| this.submit(cx));
        let submit = cx.listener(|this, _: &ClickEvent, _, cx| this.submit(cx));
        let fields = [
            ("Current password", &self.current),
            ("New password", &self.next),
            ("New password again", &self.again),
        ];
        let fields =
            fields.map(|(name, input)| field(name, input, palette, window, cx).into_any_element());
        let advice = "Other browsers and apps signed in with your account are signed out.";
        dialog("Change password", &self.focus, palette, close, enter)
            .child(hint(advice, palette))
            .children(fields)
            .problem(self.problem.clone())
            .button(button("Cancel", palette, cancel).disabled(is_saving))
            .button(main_button("Change password", palette, submit).disabled(is_saving))
            .finish(window, cx)
    }
}
