use super::{connected_apps::app_name, dialogs::DialogEnd, hint};
use crate::{
    controls::{
        ChoiceBar, Chosen, Menu, button, checkbox, dialog, field, labelled_copy, link, main_button,
    },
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
    px,
};
use lms_api::{Client, ConnectedApp, Error, KeyApp, NewKey, Role};

const APPS: [(KeyApp, &str); 3] = [
    (KeyApp::Halo, "Halo"),
    (KeyApp::Lmp, "Last Music"),
    (KeyApp::Subsonic, "Subsonic"),
];

/// How to connect each kind of app: by signing in, or with a key made here.
pub struct ConnectDialog {
    sources: Sources,
    /// The owner makes keys for anyone, others only for themselves.
    people: Option<PersonChoice>,
    app: usize,
    /// Asked for a key where the app could also sign in.
    prefers_key: bool,
    is_for_any_app: bool,
    label: Entity<InputState>,
    key: Option<NewKey>,
    is_saving: bool,
    problem: Option<SharedString>,
    focus: FocusHandle,
    _label: Subscription,
}

struct PersonChoice {
    /// Ids and names, in the order of the menu.
    people: Vec<(String, String)>,
    chosen: usize,
    menu: Entity<Menu>,
    _menu: Subscription,
}

impl EventEmitter<DialogEnd> for ConnectDialog {}

impl ConnectDialog {
    pub fn new(
        sources: Sources,
        is_for_anyone: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let label = cx.new(|cx| InputState::new(window, cx).placeholder(app_name(APPS[0].0)));
        let on_label = cx.subscribe_in(&label, window, |this, _, event, window, cx| {
            if matches!(event, InputEvent::PressEnter { .. }) {
                this.make_key(window, cx);
            }
        });
        let people = is_for_anyone.then(|| Self::person_choice(&sources, cx));
        Self {
            sources,
            people: people.flatten(),
            app: 0,
            prefers_key: false,
            is_for_any_app: false,
            label,
            key: None,
            is_saving: false,
            problem: None,
            focus: cx.focus_handle(),
            _label: on_label,
        }
    }

    fn person_choice(sources: &Sources, cx: &mut Context<Self>) -> Option<PersonChoice> {
        let people = sources.owned.people.read(cx).value()?;
        let people: Vec<_> = people
            .iter()
            .map(|person| (person.id.clone(), person.name.clone()))
            .collect();
        let names: Vec<_> = people.iter().map(|(_, name)| name.clone()).collect();
        if names.is_empty() {
            return None;
        }
        let menu = cx.new(|cx| Menu::new("For", names, 0, cx));
        let on_menu = cx.subscribe(&menu, |this, _, Chosen(index), cx| {
            if let Some(people) = &mut this.people {
                people.chosen = *index;
            }
            cx.notify();
        });
        Some(PersonChoice {
            people,
            chosen: 0,
            menu,
            _menu: on_menu,
        })
    }

    fn app(&self) -> KeyApp {
        APPS[self.app].0
    }

    /// Subsonic apps can only sign in with a key.
    fn asks_for_key(&self) -> bool {
        self.prefers_key || self.app() == KeyApp::Subsonic
    }

    /// Why no more keys can be made, for someone who has as many as a member may.
    fn limit(&self, cx: &App) -> Option<String> {
        if self.people.is_some() {
            return None;
        }
        let account = self.sources.owned.my_account.read(cx).value()?;
        // An app that signed in with a password isn't a key.
        let is_key = |app: &&ConnectedApp| app.app != KeyApp::Desktop;
        let made = account.keys.iter().filter(is_key).count();
        if account.role == Role::Owner || made < account.key_limit {
            return None;
        }
        Some(format!(
            "You've reached {} keys. Disconnect an app you no longer use to make another.",
            account.key_limit
        ))
    }

    fn make_key(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let can_make = self.asks_for_key() && self.limit(cx).is_none();
        if self.is_saving || self.key.is_some() || !can_make {
            return;
        }
        let app = self.app();
        let label = self.label.read(cx).value().trim().to_owned();
        let label = if label.is_empty() {
            app_name(app).to_owned()
        } else {
            label
        };
        let app = if self.is_for_any_app {
            KeyApp::Any
        } else {
            app
        };
        self.is_saving = true;
        self.problem = None;
        let owned = self.sources.owned.clone();
        match &self.people {
            Some(choice) => {
                let person = choice.people[choice.chosen].0.clone();
                let make = move |client: &Client| client.make_key(&person, &label, app);
                save(&owned.apps, make, window, cx, Self::take_key);
            }
            None => {
                let make = move |client: &Client| client.make_my_key(&label, app);
                save(&owned.my_account, make, window, cx, Self::take_key);
            }
        }
        cx.notify();
    }

    fn take_key(
        &mut self,
        result: Result<NewKey, Error>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.is_saving = false;
        match result {
            Ok(key) => {
                self.key = Some(key);
                // The field that had the keyboard is gone.
                self.focus.focus(window, cx);
            }
            Err(error) => self.problem = Some(error.to_string().into()),
        }
        cx.notify();
    }

    /// The person the key is for, whose name some apps ask for.
    fn person_name(&self, cx: &App) -> String {
        if let Some(choice) = &self.people {
            return choice.people[choice.chosen].1.clone();
        }
        let account = self.sources.session.read(cx).account();
        account
            .map(|account| account.me.name.clone())
            .unwrap_or_default()
    }

    /// The checked address from outside, when there is one.
    fn outside_address(&self, cx: &App) -> Option<String> {
        let owned = &self.sources.owned;
        let settings = owned.settings.read(cx).value();
        let account = owned.my_account.read(cx).value();
        settings
            .map(|settings| settings.outside_url.clone())
            .or_else(|| account.map(|account| account.outside_url.clone()))
            .filter(|address| !address.is_empty())
    }

    fn app_choice(&self, palette: Palette, cx: &Context<Self>) -> ChoiceBar {
        let dialog = cx.weak_entity();
        let choose = move |index: usize, window: &mut Window, cx: &mut App| {
            let chosen = dialog.update(cx, |this, cx| {
                this.app = index;
                this.problem = None;
                let name = app_name(this.app());
                this.label
                    .update(cx, |label, cx| label.set_placeholder(name, window, cx));
                cx.notify();
            });
            // The dialog was closed meanwhile.
            chosen.ok();
        };
        let names = APPS.map(|(_, name)| name);
        ChoiceBar::new("app", names, self.app, palette, choose)
    }

    /// The addresses to enter in the app, each from outside and at home.
    fn addresses(&self, path: &str, cx: &App) -> Vec<Div> {
        let palette = Palette::of(cx);
        let at_home = self.sources.session.read(cx).home_address();
        let outside = self.outside_address(cx);
        match outside.filter(|outside| *outside != at_home) {
            Some(outside) => vec![
                labelled_copy("From anywhere", format!("{outside}{path}"), palette),
                labelled_copy("At home", format!("{at_home}{path}"), palette),
            ],
            None => vec![labelled_copy(
                "Address",
                format!("{at_home}{path}"),
                palette,
            )],
        }
    }

    /// What to do in the app itself, and what to enter there.
    fn steps(&self, cx: &App) -> Vec<Div> {
        let palette = Palette::of(cx);
        let (steps, path) = match self.app() {
            KeyApp::Halo => (
                "In Halo, choose Use your own server, enter this address and sign in with your \
                 name and password.",
                "/halo",
            ),
            KeyApp::Lmp => (
                "In Last Music Player, choose Sign in with your own server, enter this address \
                 and sign in.",
                "/music",
            ),
            _ => (
                "Add a server with this address and your name. The app gets its own key as the \
                 password.",
                "",
            ),
        };
        let mut parts = vec![div().text_color(palette.ink2).child(steps)];
        parts.extend(self.addresses(path, cx));
        parts
    }

    /// The key and everything to enter in the app with it.
    fn key_parts(&self, key: &str, cx: &App) -> Vec<Div> {
        let palette = Palette::of(cx);
        let at_home = self.sources.session.read(cx).home_address();
        let outside = self.outside_address(cx);
        let server = outside.clone().unwrap_or_else(|| at_home.clone());
        let copy = |label, text| labelled_copy(label, text, palette);
        let advice = "Copy it now. The server keeps only a fingerprint, so it can't show the key \
                      again.";
        let mut parts = vec![
            div().text_color(palette.ink2).child(advice),
            copy("Key", key.to_owned()),
        ];
        match self.app() {
            KeyApp::Halo => {
                let addon = |server: &str| format!("{server}/addon/{key}/manifest.json");
                parts.push(copy("Add-on address", addon(&server)));
                parts.push(hint("Paste it into Halo's add-ons.", palette));
                if outside.is_some() {
                    parts.push(copy("Add-on address at home", addon(&at_home)));
                }
            }
            KeyApp::Lmp => {
                parts.push(copy("Provider URL", server.clone()));
                parts.push(hint(
                    "In the Player's settings, choose API key, and enter this address and the \
                     key.",
                    palette,
                ));
                parts.push(copy("Playback addon", format!("{server}/player")));
                parts.push(hint(
                    "Or enter this address and the key on the Player's Addons page, to play \
                     songs you find from this server.",
                    palette,
                ));
            }
            _ => {
                parts.push(copy("Server", server));
                parts.push(copy("Username", self.person_name(cx)));
                parts.push(hint("The key is the password.", palette));
            }
        }
        parts
    }

    /// Whose key it is, what it is called, and whether it opens other apps too.
    fn key_form(&self, window: &Window, cx: &mut Context<Self>) -> Vec<Div> {
        let palette = Palette::of(cx);
        let several = self
            .people
            .as_ref()
            .filter(|choice| choice.people.len() > 1);
        let person = several.map(|choice| {
            choice
                .menu
                .update(cx, |menu, _| menu.show(choice.chosen, palette));
            div()
                .flex()
                .items_center()
                .gap(px(8.))
                .child(div().text_color(palette.ink2).child("For"))
                .child(choice.menu.clone())
        });
        let name = div()
            .child(field("Device", &self.label, palette, window, cx))
            .child(
                hint(
                    "So you can tell your apps apart, for example Living room TV.",
                    palette,
                )
                .pt(px(6.)),
            );
        let dialog = cx.weak_entity();
        let toggle = move |is_on, _: &mut Window, cx: &mut App| {
            let changed = dialog.update(cx, |this, cx| {
                this.is_for_any_app = is_on;
                cx.notify();
            });
            // The dialog was closed meanwhile.
            changed.ok();
        };
        let label = "This key also works in other apps";
        let for_any = checkbox(label, self.is_for_any_app, palette, toggle).with_label();
        let mut parts = Vec::from_iter(person);
        parts.push(name);
        parts.push(div().pl(px(5.)).flex().child(for_any));
        parts
    }

    fn cancel(&mut self, cx: &mut Context<Self>) {
        if !self.is_saving {
            cx.emit(DialogEnd::Cancelled);
        }
    }
}

impl Focusable for ConnectDialog {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus.clone()
    }
}

impl Render for ConnectDialog {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let palette = Palette::of(cx);
        let close = cx.listener(|this, _: &ClickEvent, _, cx| this.cancel(cx));
        let done = cx.listener(|this, _: &ClickEvent, _, cx| this.cancel(cx));
        if let Some(NewKey { key }) = &self.key {
            let parts = self.key_parts(key, cx);
            let enter = cx.listener(|this, _: &ClickEvent, _, cx| this.cancel(cx));
            return dialog("Your new key", &self.focus, palette, close, enter)
                .wide()
                .children(parts)
                .button(main_button("Done", palette, done))
                .finish(window, cx);
        }

        let enter = cx.listener(|this, _: &ClickEvent, window, cx| {
            if this.asks_for_key() {
                this.make_key(window, cx);
            } else {
                this.cancel(cx);
            }
        });
        let frame = dialog("Connect an app", &self.focus, palette, close, enter)
            .wide()
            .child(self.app_choice(palette, cx))
            .children(self.steps(cx));
        if !self.asks_for_key() {
            let prefer = cx.listener(|this, _: &ClickEvent, window, cx| {
                this.prefers_key = true;
                this.label.update(cx, |label, cx| label.focus(window, cx));
                cx.notify();
            });
            let prefer = link("key", "Use a key instead of signing in", palette, prefer);
            return frame
                .child(div().flex().text_color(palette.ink2).child(prefer))
                .button(main_button("Done", palette, done))
                .finish(window, cx);
        }
        if let Some(limit) = self.limit(cx) {
            return frame
                .child(div().child(limit))
                .button(main_button("Done", palette, done))
                .finish(window, cx);
        }

        let make = cx.listener(|this, _: &ClickEvent, window, cx| this.make_key(window, cx));
        let form = self.key_form(window, cx);
        frame
            .children(form)
            .problem(self.problem.clone())
            .button(button("Cancel", palette, done).disabled(self.is_saving))
            .button(main_button("Create key", palette, make).disabled(self.is_saving))
            .finish(window, cx)
    }
}
