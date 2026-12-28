use super::{
    access::{AccessChoice, AccessTick},
    dialogs::DialogEnd,
    hint,
};
use crate::{
    controls::{button, dialog, field, labelled_copy, main_button, said},
    screens::Sources,
    state::save,
    theme::Palette,
};
use gpui_kit::{
    App, ClickEvent, Context, Div, Entity, EventEmitter, FocusHandle, Focusable, IntoElement,
    Render, SharedString, Subscription, Window,
    base::input::{InputEvent, InputState},
    div,
    prelude::*,
};
use lms_api::{Client, Error, Invite, Person};
use lms_library::dates;

/// Makes a link through which a person chooses their password. The server shows it only once.
pub struct InviteDialog {
    sources: Sources,
    /// None for someone new. Someone who was added stays here, so that trying again after a
    /// failure doesn't add them twice.
    person: Option<Person>,
    is_new: bool,
    name: Entity<InputState>,
    access: AccessChoice,
    link: Option<Invite>,
    is_saving: bool,
    problem: Option<SharedString>,
    focus: FocusHandle,
    _name: Subscription,
}

impl EventEmitter<DialogEnd> for InviteDialog {}

impl InviteDialog {
    pub fn new(
        sources: Sources,
        person: Option<Person>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let name = cx.new(|cx| InputState::new(window, cx));
        let on_name = cx.subscribe_in(&name, window, |this, _, event, window, cx| {
            if matches!(event, InputEvent::PressEnter { .. }) {
                this.submit(window, cx);
            }
        });
        Self {
            sources,
            is_new: person.is_none(),
            person,
            name,
            access: AccessChoice::all(),
            link: None,
            is_saving: false,
            problem: None,
            focus: cx.focus_handle(),
            _name: on_name,
        }
    }

    fn submit(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.link.is_some() {
            return cx.emit(DialogEnd::Done);
        }
        if self.is_saving {
            return;
        }
        if let Some(person) = self.person.clone() {
            return self.make_link(person, window, cx);
        }
        let name = self.name.read(cx).value().trim().to_owned();
        if name.is_empty() {
            self.problem = Some("Enter their name.".into());
            return cx.notify();
        }
        let libraries = self.sources.owned.libraries.read(cx).value();
        let access = self.access.access(libraries.map_or(&[], Vec::as_slice));
        let add = move |client: &Client| client.add_person(&name, &access);
        self.save(add, window, cx, |this, person, window, cx| {
            this.person = Some(person.clone());
            this.make_link(person, window, cx);
        });
    }

    fn make_link(&mut self, person: Person, window: &mut Window, cx: &mut Context<Self>) {
        let make = move |client: &Client| client.invite(&person.id);
        self.save(make, window, cx, |this, invite, window, cx| {
            this.link = Some(invite);
            // What had the keyboard is gone.
            this.focus.focus(window, cx);
        });
    }

    fn cancel_earlier_link(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(person) = self.person.clone() else {
            return;
        };
        let cancel = move |client: &Client| client.cancel_invite(&person.id);
        self.save(cancel, window, cx, |_, (), _, cx| cx.emit(DialogEnd::Done));
    }

    fn save<R: Send + 'static>(
        &mut self,
        change: impl FnOnce(&Client) -> Result<R, Error> + Send + 'static,
        window: &mut Window,
        cx: &mut Context<Self>,
        then: impl FnOnce(&mut Self, R, &mut Window, &mut Context<Self>) + 'static,
    ) {
        self.is_saving = true;
        self.problem = None;
        let people = self.sources.owned.people.clone();
        save(
            &people,
            change,
            window,
            cx,
            |this: &mut Self, result, window, cx| {
                this.is_saving = false;
                match result {
                    Ok(answer) => then(this, answer, window, cx),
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

    fn link_parts(&self, invite: &Invite, cx: &App) -> Vec<Div> {
        let palette = Palette::of(cx);
        let settings = self.sources.owned.settings.read(cx).value();
        let outside = settings.map(|settings| settings.outside_url.clone());
        let outside = outside.filter(|address| !address.is_empty());
        let at_home = self.sources.session.read(cx).home_address();
        let link = |address: &str| format!("{address}/invite/{}", invite.token);
        let day = dates::upcoming_day(&invite.expires_at);
        let text = format!("It works once, until {day}, and is shown only now.");

        let mut parts = vec![div().text_color(palette.ink2).child(said(text))];
        match outside {
            Some(outside) => {
                parts.push(labelled_copy("Link", link(&outside), palette));
                let label = "On your home network";
                parts.push(labelled_copy(label, link(&at_home), palette));
            }
            None => {
                parts.push(labelled_copy("Link", link(&at_home), palette));
                parts.push(hint("It opens only on your home network.", palette));
            }
        }
        parts
    }

    fn title(&self) -> SharedString {
        match &self.person {
            Some(person) if self.link.is_some() => format!("Link for {}", person.name).into(),
            Some(person) if self.is_new => format!("Invite {}", person.name).into(),
            Some(person) if person.password_set => {
                format!("Reset the password of {}", person.name).into()
            }
            Some(person) => format!("Invite {}", person.name).into(),
            None => "Invite someone".into(),
        }
    }

    fn explanation(&self) -> &'static str {
        match &self.person {
            Some(person) if person.password_set => {
                "They choose a new password through a link. Their current password works until \
                 then."
            }
            Some(person) if person.invite_expires_at.is_some() => {
                "They open the link once and choose their own password. A new link cancels the \
                 one you made before."
            }
            _ => "They open the link once and choose their own password.",
        }
    }
}

impl Focusable for InviteDialog {
    fn focus_handle(&self, cx: &App) -> FocusHandle {
        if self.is_new {
            self.name.focus_handle(cx)
        } else {
            self.focus.clone()
        }
    }
}

impl Render for InviteDialog {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let palette = Palette::of(cx);
        let close = cx.listener(|this, _: &ClickEvent, _, cx| this.cancel(cx));
        let cancel = cx.listener(|this, _: &ClickEvent, _, cx| this.cancel(cx));
        let enter = cx.listener(|this, _: &ClickEvent, window, cx| this.submit(window, cx));
        let submit = cx.listener(|this, _: &ClickEvent, window, cx| this.submit(window, cx));
        let frame = dialog(self.title(), &self.focus, palette, close, enter);
        if let Some(invite) = &self.link {
            return frame
                .wide()
                .children(self.link_parts(invite, cx))
                .button(main_button("Done", palette, submit))
                .finish(window, cx);
        }

        let is_saving = self.is_saving;
        let earlier = self.person.as_ref();
        let has_earlier = earlier.is_some_and(|person| person.invite_expires_at.is_some());
        let end_earlier = has_earlier.then(|| {
            let end = cx.listener(|this, _: &ClickEvent, window, cx| {
                this.cancel_earlier_link(window, cx);
            });
            button("Cancel the earlier link", palette, end)
                .removing()
                .disabled(is_saving)
        });
        let asks_for_person = self.person.is_none();
        let name = if asks_for_person {
            Some(field("Their name", &self.name, palette, window, cx).into_any_element())
        } else {
            None
        };
        let boxes = asks_for_person.then(|| self.access_boxes(palette, cx));
        let mut frame = frame
            .child(
                div()
                    .text_color(palette.ink2)
                    .child(said(self.explanation())),
            )
            .children(name)
            .children(boxes.flatten())
            .problem(self.problem.clone());
        if let Some(end_earlier) = end_earlier {
            frame = frame.button(end_earlier);
        }
        frame
            .button(button("Cancel", palette, cancel).disabled(is_saving))
            .button(main_button("Create link", palette, submit).disabled(is_saving))
            .finish(window, cx)
    }
}
