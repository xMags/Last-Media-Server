use super::{dialogs::DialogEnd, hint};
use crate::{
    controls::{button, dialog, field, main_button, said},
    screens::Sources,
    state::save,
    theme::{Palette, TypeScale},
};
use gpui_kit::{
    App, ClickEvent, Context, Entity, EventEmitter, FocusHandle, Focusable, IntoElement, Render,
    SharedString, Subscription, Window,
    base::input::{InputEvent, InputState},
    div,
    prelude::*,
    px,
};
use lms_api::{Client, Service, ServiceChange, ServiceKind};

/// Adds an add-on, or gives one a new address or key. The server tries it before keeping it.
pub struct AddOnDialog {
    sources: Sources,
    service: Option<Service>,
    address: Entity<InputState>,
    key: Entity<InputState>,
    is_saving: bool,
    problem: Option<SharedString>,
    focus: FocusHandle,
    _inputs: [Subscription; 2],
}

impl EventEmitter<DialogEnd> for AddOnDialog {}

impl AddOnDialog {
    pub fn adding(sources: Sources, window: &mut Window, cx: &mut Context<Self>) -> Self {
        Self::new(sources, None, window, cx)
    }

    pub fn changing(
        service: Service,
        sources: Sources,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        Self::new(sources, Some(service), window, cx)
    }

    fn new(
        sources: Sources,
        service: Option<Service>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let address = cx.new(|cx| InputState::new(window, cx).placeholder("https://"));
        let key = cx.new(|cx| InputState::new(window, cx).masked(true));
        let inputs = [&address, &key].map(|input| {
            cx.subscribe_in(input, window, |this, _, event, window, cx| match event {
                InputEvent::PressEnter { .. } => this.submit(window, cx),
                InputEvent::Change => cx.notify(),
                _ => {}
            })
        });
        Self {
            sources,
            service,
            address,
            key,
            is_saving: false,
            problem: None,
            focus: cx.focus_handle(),
            _inputs: inputs,
        }
    }

    fn typed(&self, cx: &App) -> (Option<String>, Option<String>) {
        let typed = |input: &Entity<InputState>| {
            let text = input.read(cx).value().trim().to_owned();
            Some(text).filter(|text| !text.is_empty())
        };
        (typed(&self.address), typed(&self.key))
    }

    /// An add-on's key is part of its address. Only other music services keep one apart.
    fn has_own_key(&self) -> bool {
        let service = self.service.as_ref();
        service.is_none_or(|s| s.kind == ServiceKind::Provider && s.addon.is_none())
    }

    fn submit(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let (address, key) = self.typed(cx);
        if self.is_saving {
            return;
        }
        let known = self.service.as_ref().map(|service| service.id.clone());
        let services = self.sources.owned.services.clone();
        match (known, address, key) {
            (None, Some(address), key) => {
                let change =
                    move |client: &Client| client.add_service(&address, key.as_deref()).map(drop);
                save(&services, change, window, cx, Self::finish);
            }
            (Some(id), address, key) if address.is_some() || key.is_some() => {
                let change = move |client: &Client| {
                    if let Some(address) = address {
                        client.change_service(&id, ServiceChange::Address(address))?;
                    }
                    if let Some(key) = key {
                        client.change_service(&id, ServiceChange::Key(key))?;
                    }
                    Ok(())
                };
                save(&services, change, window, cx, Self::finish);
            }
            _ => return,
        }
        self.is_saving = true;
        self.problem = None;
        cx.notify();
    }

    fn finish(
        &mut self,
        result: Result<(), lms_api::Error>,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.is_saving = false;
        match result {
            Ok(()) => cx.emit(DialogEnd::Done),
            Err(error) => self.problem = Some(error.to_string().into()),
        }
        cx.notify();
    }

    fn cancel(&mut self, cx: &mut Context<Self>) {
        if !self.is_saving {
            cx.emit(DialogEnd::Cancelled);
        }
    }
}

impl Focusable for AddOnDialog {
    fn focus_handle(&self, cx: &App) -> FocusHandle {
        self.address.focus_handle(cx)
    }
}

impl Render for AddOnDialog {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let palette = Palette::of(cx);
        let close = cx.listener(|this, _: &ClickEvent, _, cx| this.cancel(cx));
        let cancel = cx.listener(|this, _: &ClickEvent, _, cx| this.cancel(cx));
        let enter = cx.listener(|this, _: &ClickEvent, window, cx| this.submit(window, cx));
        let submit = cx.listener(|this, _: &ClickEvent, window, cx| this.submit(window, cx));
        let is_new = self.service.is_none();
        let has_own_key = self.has_own_key();
        let (title, advice) = match (is_new, has_own_key) {
            (true, _) => ("Add an add-on", "Paste the address the add-on gives you."),
            (false, true) => (
                "Change address or key",
                "What you leave empty stays as it is.",
            ),
            (false, false) => (
                "Change address",
                "Paste the link the add-on gave you after you changed its settings.",
            ),
        };
        let action = match (self.is_saving, is_new) {
            (true, _) => "Checking…",
            (false, true) => "Add",
            (false, false) => "Save",
        };
        let (address, key) = self.typed(cx);
        let is_ready = address.is_some() || (!is_new && key.is_some());
        let address_name = if is_new { "Address" } else { "New address" };
        let address = field(address_name, &self.address, palette, window, cx).into_any_element();
        let key_name = if is_new { "Key" } else { "New key" };
        let key = has_own_key.then(|| {
            let about = is_new.then(|| {
                hint("Only for a music service that gave you one.", palette)
                    .pt(px(6.))
                    .text_small()
            });
            div()
                .child(field(key_name, &self.key, palette, window, cx))
                .children(about)
        });

        dialog(title, &self.focus, palette, close, enter)
            .child(div().text_color(palette.ink2).child(said(advice)))
            .child(address)
            .children(key)
            .problem(self.problem.clone())
            .button(button("Cancel", palette, cancel).disabled(self.is_saving))
            .button(
                main_button(action, palette, submit)
                    .id("submit")
                    .disabled(self.is_saving || !is_ready),
            )
            .finish(window, cx)
    }
}
