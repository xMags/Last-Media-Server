use super::{
    access::{AccessChoice, AccessTick},
    dialogs::DialogEnd,
    people::is_owner,
};
use crate::{
    controls::{button, dialog, field, main_button},
    screens::Sources,
    state::save,
    theme::Palette,
};
use gpui_kit::{
    App, ClickEvent, Context, Div, Entity, EventEmitter, FocusHandle, Focusable, IntoElement,
    Render, SharedString, Subscription, Window,
    base::input::{InputEvent, InputState},
    prelude::*,
};
use lms_api::{Client, Person};

/// Renames a person and changes what they see. The owner always sees everything.
pub struct PersonDialog {
    sources: Sources,
    person: Person,
    name: Entity<InputState>,
    access: AccessChoice,
    is_saving: bool,
    problem: Option<SharedString>,
    focus: FocusHandle,
    _name: Subscription,
}

impl EventEmitter<DialogEnd> for PersonDialog {}

impl PersonDialog {
    pub fn new(
        sources: Sources,
        person: Person,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let name = cx.new(|cx| InputState::new(window, cx).default_value(person.name.clone()));
        let on_name = cx.subscribe_in(&name, window, |this, _, event, window, cx| {
            if matches!(event, InputEvent::PressEnter { .. }) {
                this.submit(window, cx);
            }
        });
        Self {
            sources,
            access: AccessChoice::of(&person),
            person,
            name,
            is_saving: false,
            problem: None,
            focus: cx.focus_handle(),
            _name: on_name,
        }
    }

    fn submit(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.is_saving {
            return;
        }
        let name = self.name.read(cx).value().trim().to_owned();
        if name.is_empty() {
            self.problem = Some("Enter a name.".into());
            return cx.notify();
        }
        self.is_saving = true;
        self.problem = None;
        let libraries = self.sources.owned.libraries.read(cx).value();
        let access = self.access.access(libraries.map_or(&[], Vec::as_slice));
        let person = self.person.clone();
        let change = move |client: &Client| {
            if person.name != name {
                client.rename_person(&person.id, &name)?;
            }
            if !is_owner(&person) {
                client.change_access(&person.id, &access)?;
            }
            Ok(())
        };
        let people = self.sources.owned.people.clone();
        save(
            &people,
            change,
            window,
            cx,
            |this: &mut Self, result, _, cx| {
                this.is_saving = false;
                match result {
                    Ok(()) => cx.emit(DialogEnd::Done),
                    Err(error) => this.problem = Some(error.to_string().into()),
                }
                cx.notify();
            },
        );
        cx.notify();
    }

    fn cancel(&mut self, cx: &mut Context<Self>) {
        if !self.is_saving {
            cx.emit(DialogEnd::Cancelled);
        }
    }

    fn access_boxes(&self, palette: Palette, cx: &mut Context<Self>) -> Option<Div> {
        if is_owner(&self.person) {
            return None;
        }
        let dialog = cx.weak_entity();
        let on_tick = move |tick: AccessTick, is_on, _: &mut Window, cx: &mut App| {
            let ticked = dialog.update(cx, |this, cx| {
                let libraries = this.sources.owned.libraries.read(cx).value();
                let libraries = libraries.map_or(&[][..], Vec::as_slice);
                this.access.tick(tick, is_on, libraries);
                cx.notify();
            });
            // The dialog was closed meanwhile.
            ticked.ok();
        };
        let libraries = self.sources.owned.libraries.read(cx).value()?;
        Some(self.access.boxes(libraries, palette, on_tick))
    }
}

impl Focusable for PersonDialog {
    fn focus_handle(&self, cx: &App) -> FocusHandle {
        self.name.focus_handle(cx)
    }
}

impl Render for PersonDialog {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let palette = Palette::of(cx);
        let close = cx.listener(|this, _: &ClickEvent, _, cx| this.cancel(cx));
        let cancel = cx.listener(|this, _: &ClickEvent, _, cx| this.cancel(cx));
        let enter = cx.listener(|this, _: &ClickEvent, window, cx| this.submit(window, cx));
        let submit = cx.listener(|this, _: &ClickEvent, window, cx| this.submit(window, cx));
        let title = format!("Edit {}", self.person.name);
        dialog(title, &self.focus, palette, close, enter)
            .child(field("Name", &self.name, palette, window, cx))
            .children(self.access_boxes(palette, cx))
            .problem(self.problem.clone())
            .button(button("Cancel", palette, cancel).disabled(self.is_saving))
            .button(main_button("Save", palette, submit).disabled(self.is_saving))
            .finish(window, cx)
    }
}
