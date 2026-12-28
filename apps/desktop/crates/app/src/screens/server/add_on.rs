use super::{
    DialogSlot,
    add_on_dialog::AddOnDialog,
    add_ons::{offers, status},
    dialogs::ConfirmDialog,
    hint, middle_column, section_heading,
    text_setting::{Entered, TextSetting},
};
use crate::{
    controls::{back_link, button, fact, heading, setting, setting_box, switch},
    icons::Icon,
    screens::{ScreenEvent, Sources},
    state::save,
    theme::{Palette, TypeScale},
};
use gpui_kit::{
    App, ClickEvent, Context, Div, Entity, EventEmitter, FocusHandle, IntoElement, Render,
    Stateful, Subscription, Task, Window, div, prelude::*, px,
};
use lms_api::{AddonFacts, Client, Error, Service, ServiceChange, ServiceKind};
use lms_library::{dates, words};

/// What a music add-on can do that comes with rows of its own.
const ROW_ABILITIES: [&str; 4] = ["home", "moods", "podcasts", "stations"];
const TYPES: [(&str, &str); 4] = [
    ("movie", "Films"),
    ("series", "Shows"),
    ("channel", "Channels"),
    ("tv", "Live TV"),
];

/// Everything that can be set about one add-on.
pub struct AddOnPage {
    id: String,
    sources: Sources,
    name: Entity<TextSetting>,
    logo: Entity<TextSetting>,
    /// The add-on's own settings page, once the server said whether it has one.
    configure_address: Option<String>,
    asking: Task<()>,
    dialog: DialogSlot,
    focus: FocusHandle,
    _subscriptions: Vec<Subscription>,
}

impl EventEmitter<ScreenEvent> for AddOnPage {}

impl AddOnPage {
    pub fn new(id: String, sources: Sources, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let name = cx.new(|cx| TextSetting::new("Name", "", false, window, cx));
        let logo = cx.new(|cx| TextSetting::new("Logo", "Address of a picture", true, window, cx));
        let subscriptions = vec![
            cx.observe(&sources.owned.services, |_, _, cx| cx.notify()),
            cx.subscribe_in(&name, window, |this, _, Entered(name), window, cx| {
                this.change(ServiceChange::Name(name.clone()), window, cx);
            }),
            cx.subscribe_in(&logo, window, |this, _, Entered(address), window, cx| {
                this.change(ServiceChange::Logo(address.clone()), window, cx);
            }),
        ];
        let focus = cx.focus_handle();
        let mut page = Self {
            id,
            sources,
            name,
            logo,
            configure_address: None,
            asking: Task::ready(()),
            dialog: DialogSlot::new(focus.clone()),
            focus,
            _subscriptions: subscriptions,
        };
        page.show_texts(window, cx);
        page.ask_for_configuration(cx);
        page
    }

    fn service<'a>(&self, cx: &'a App) -> Option<&'a Service> {
        let services = self.sources.owned.services.read(cx).value()?;
        services.iter().find(|service| service.id == self.id)
    }

    /// Puts what the server has into the fields.
    fn show_texts(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(service) = self.service(cx).cloned() else {
            return;
        };
        let logo = service.logo.filter(|_| service.custom_logo);
        self.name
            .update(cx, |name, cx| name.show(service.name, window, cx));
        self.logo.update(cx, |field, cx| {
            field.show(logo.unwrap_or_default(), window, cx);
        });
    }

    fn ask_for_configuration(&mut self, cx: &mut Context<Self>) {
        let (id, session) = (self.id.clone(), self.sources.session.clone());
        let ask = move |client: &Client| client.service(&id);
        let answer = session.update(cx, |session, cx| session.request(ask, cx));
        self.asking = cx.spawn(async move |this, cx| {
            // Without it the page only lacks one button.
            let Ok(page) = answer.await else {
                return;
            };
            this.update(cx, |this, cx| {
                this.configure_address = page.configure_url;
                cx.notify();
            })
            .ok();
        });
    }

    fn change(&mut self, change: ServiceChange, window: &mut Window, cx: &mut Context<Self>) {
        let id = self.id.clone();
        let ask = move |client: &Client| client.change_service(&id, change).map(drop);
        self.save(ask, window, cx);
    }

    fn save(
        &mut self,
        ask: impl FnOnce(&Client) -> Result<(), Error> + Send + 'static,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let services = self.sources.owned.services.clone();
        save(
            &services,
            ask,
            window,
            cx,
            |this: &mut Self, result, window, cx| {
                if let Err(error) = result {
                    cx.emit(ScreenEvent::Say(error.to_string().into()));
                }
                this.show_texts(window, cx);
            },
        );
    }

    fn check_now(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let id = self.id.clone();
        let ask = move |client: &Client| client.check_service(&id).map(drop);
        self.save(ask, window, cx);
    }

    fn open_address_dialog(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(service) = self.service(cx).cloned() else {
            return;
        };
        let sources = self.sources.clone();
        let dialog = cx.new(|cx| AddOnDialog::changing(service, sources, window, cx));
        self.dialog
            .show(dialog, |page| &mut page.dialog, window, cx);
    }

    fn ask_to_remove(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(service) = self.service(cx) else {
            return;
        };
        let title = format!("Remove {}?", service.name);
        let text = "Apps stop getting its results. You need its address to add it again.";
        let (id, services) = (self.id.clone(), self.sources.owned.services.clone());
        let remove = move |client: &Client| client.remove_service(&id);
        let dialog =
            cx.new(|cx| ConfirmDialog::new(title, text, "Remove add-on", &services, remove, cx));
        self.dialog
            .show(dialog, |page| &mut page.dialog, window, cx);
    }

    /// A row with a switch that sets one thing.
    fn switch_row(
        &self,
        icon: Icon,
        name: &'static str,
        hint: &'static str,
        is_on: bool,
        change: fn(bool) -> ServiceChange,
        cx: &Context<Self>,
    ) -> Stateful<Div> {
        let palette = Palette::of(cx);
        let page = cx.weak_entity();
        let toggle = move |is_on, window: &mut Window, cx: &mut App| {
            let changed = page.update(cx, |page, cx| page.change(change(is_on), window, cx));
            // The page was closed meanwhile.
            changed.ok();
        };
        let is_saving = self.sources.owned.services.read(cx).is_saving();
        let control = switch(name, is_on, palette, toggle).disabled(is_saving);
        setting(icon, name, hint, palette, control)
    }

    fn setting_rows(&self, service: &Service, cx: &mut Context<Self>) -> Vec<Stateful<Div>> {
        let palette = Palette::of(cx);
        let mut rows = vec![self.switch_row(
            Icon::Power,
            "Use this add-on",
            "",
            service.enabled,
            ServiceChange::Enabled,
            cx,
        )];
        if let Some(hint) = rows_hint(service) {
            rows.push(self.switch_row(
                Icon::Home,
                "Show on Home",
                hint,
                !service.hide_catalogs,
                |is_shown| ServiceChange::HideCatalogs(!is_shown),
                cx,
            ));
        }
        if has_media(service) {
            rows.push(self.switch_row(
                Icon::Server,
                "Play through this server",
                "Apps never see its links, which may hold a personal key. Uses this server's \
                 internet connection.",
                service.relayed,
                ServiceChange::Relayed,
                cx,
            ));
        }
        rows.push(setting(Icon::Tag, "Name", "", palette, self.name.clone()));
        let logo_hint = "Empty for the add-on's own";
        rows.push(setting(
            Icon::Picture,
            "Logo",
            logo_hint,
            palette,
            self.logo.clone(),
        ));
        rows.push(self.address_row(service, cx));
        rows
    }

    fn address_row(&self, service: &Service, cx: &mut Context<Self>) -> Stateful<Div> {
        let palette = Palette::of(cx);
        let configure = self.configure_address.clone().map(|address| {
            let open = move |_: &ClickEvent, _: &mut Window, cx: &mut App| cx.open_url(&address);
            button("Configure", palette, open)
        });
        let change = cx.listener(|this, _: &ClickEvent, window, cx| {
            this.open_address_dialog(window, cx);
        });
        let label = if takes_key(service) {
            "Change address or key"
        } else {
            "Change address"
        };
        let control = div()
            .flex()
            .gap(px(8.))
            .children(configure)
            .child(button(label, palette, change));
        setting(
            Icon::Globe,
            "Address",
            service.address.clone(),
            palette,
            control,
        )
    }

    /// What the add-on says about itself, and how it is doing.
    fn facts(&self, service: &Service, palette: Palette) -> Div {
        let last = match &service.last_error {
            Some(error) => error.clone(),
            None => dates::when(service.last_check_at.as_deref()),
        };
        let facts = service.addon.as_ref();
        let key = if service.has_token {
            "Saved, and never shown to apps"
        } else {
            "None"
        };
        let types = facts.map(|facts| facts.types.iter().map(|kind| type_name(kind)));
        let named = [
            (
                "Description",
                facts.and_then(|facts| facts.description.clone()),
            ),
            ("For", types.map(listed)),
            ("Offers", facts.map(|facts| listed(offers(facts)))),
            ("Catalogues", facts.map(catalogue_names)),
            ("Key", takes_key(service).then(|| key.to_owned())),
            ("Last answered", Some(last)),
        ];
        let rows = named.into_iter().filter_map(|(name, text)| {
            let text = text.filter(|text| !text.is_empty())?;
            Some(fact(name, text, palette))
        });
        setting_box(rows, palette)
    }
}

impl Render for AddOnPage {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let palette = Palette::of(cx);
        let back = cx.listener(|_, _: &ClickEvent, _, cx| cx.emit(ScreenEvent::Back));
        let page = middle_column(window)
            .track_focus(&self.focus)
            .child(back_link("Add-ons", palette, back))
            .children(self.dialog.view());
        let Some(service) = self.service(cx).cloned() else {
            return page.child(hint("This add-on was removed.", palette).pt(px(16.)));
        };
        let kind = match service.kind {
            ServiceKind::Addon => "Video add-on",
            ServiceKind::Provider => "Music add-on",
        };
        let facts = service.addon.as_ref();
        let version = facts.and_then(|facts| facts.version.clone());
        let version = version.map(|version| format!("Version {version}"));
        let about = words::joined([Some(kind.to_owned()), version]);
        let check = cx.listener(|this, _: &ClickEvent, window, cx| this.check_now(window, cx));
        let is_saving = self.sources.owned.services.read(cx).is_saving();
        let check = button("Check now", palette, check).disabled(is_saving);
        let remove = cx.listener(|this, _: &ClickEvent, window, cx| {
            this.ask_to_remove(window, cx);
        });
        page.child(
            heading(service.name.clone(), 1)
                .pt(px(12.))
                .text_file_name(),
        )
        .child(
            div()
                .pt(px(2.))
                .pb(px(16.))
                .flex()
                .gap(px(4.))
                .child(status(&service, palette))
                .child(hint(format!("· {about}"), palette)),
        )
        .child(setting_box(self.setting_rows(&service, cx), palette))
        .child(
            div()
                .flex()
                .items_end()
                .justify_between()
                .child(section_heading("About"))
                .child(div().pb(px(14.)).child(check)),
        )
        .child(self.facts(&service, palette))
        .child(
            div()
                .pt(px(24.))
                .flex()
                .child(button("Remove add-on", palette, remove).removing()),
        )
    }
}

/// A music service without a manifest takes its key apart from its address.
fn takes_key(service: &Service) -> bool {
    service.kind == ServiceKind::Provider && service.addon.is_none()
}

/// What it adds to Home, for an add-on that adds something there.
fn rows_hint(service: &Service) -> Option<&'static str> {
    let facts = service.addon.as_ref()?;
    if service.kind == ServiceKind::Addon && !facts.catalogs.is_empty() {
        return Some("Its catalogues, as rows in Halo");
    }
    let mut abilities = facts.abilities.iter();
    let has_rows = abilities.any(|ability| ROW_ABILITIES.contains(&ability.as_str()));
    has_rows.then_some("Its rows, below your own music")
}

fn has_media(service: &Service) -> bool {
    service.addon.as_ref().is_some_and(|facts| {
        let mut resources = facts.resources.iter();
        resources.any(|resource| resource == "stream" || resource == "subtitles")
    })
}

fn type_name(kind: &str) -> &str {
    let known = TYPES.iter().find(|(key, _)| *key == kind);
    known.map_or(kind, |(_, name)| name)
}

fn listed<'a>(names: impl IntoIterator<Item = &'a str>) -> String {
    words::joined(names.into_iter().map(|name| Some(name.to_owned())))
}

/// By what they list, since there is often one of each name for films and for shows.
fn catalogue_names(facts: &AddonFacts) -> String {
    let mut types: Vec<(&str, Vec<&str>)> = Vec::new();
    for catalogue in &facts.catalogs {
        let name = catalogue.name.as_str();
        match types.iter_mut().find(|(kind, _)| *kind == catalogue.kind) {
            Some((_, names)) => names.push(name),
            None => types.push((&catalogue.kind, vec![name])),
        }
    }
    let lines = types
        .into_iter()
        .map(|(kind, names)| format!("{}: {}", type_name(kind), listed(names)));
    lines.collect::<Vec<_>>().join("\n")
}
