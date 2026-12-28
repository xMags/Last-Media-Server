use super::{
    DialogSlot, PasswordDialog,
    dialogs::ConfirmDialog,
    failed_load, page_heading, section_heading,
    text_setting::{Entered, TextSetting},
    this_pc::ThisPc,
    tmdb_dialog::TmdbDialog,
};
use crate::{
    controls::{
        Chosen, Menu, Toggle, button, remove_button, setting, setting_box, setting_value, switch,
    },
    screens::{
        ScreenEvent, Sources,
        personal::{password_row, sign_out_row, theme_row, version_row},
    },
    state::{Remote, save},
    theme::Palette,
};
use gpui_kit::{
    App, ClickEvent, Context, Div, Entity, EventEmitter, FocusHandle, IntoElement, Render,
    Subscription, Task, Window, div, prelude::*, px,
};
use lms_api::{Client, SettingChange, Settings, TmdbKey, WayIn};
use lms_library::COUNTRIES;

const WIDTH: f32 = 760.0;
const WHOLE_WORLD: &str = "The whole world";
const RESCANS: [(u32, &str); 6] = [
    (1, "Every hour"),
    (6, "Every 6 hours"),
    (12, "Every 12 hours"),
    (24, "Every day"),
    (168, "Every week"),
    (0, "Only when I ask"),
];

/// The settings of the server, and those of its owner at this PC.
pub struct SettingsPage {
    sources: Sources,
    server_name: Entity<TextSetting>,
    rescan_menu: Entity<Menu>,
    country_menu: Entity<Menu>,
    this_pc: Option<Entity<ThisPc>>,
    server_version: Option<String>,
    _asking: Task<()>,
    dialog: DialogSlot,
    focus: FocusHandle,
    _subscriptions: Vec<Subscription>,
}

impl EventEmitter<ScreenEvent> for SettingsPage {}

impl SettingsPage {
    pub fn new(sources: Sources, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let settings = sources.owned.settings.clone();
        settings.update(cx, Remote::refresh);
        let server_name = cx.new(|cx| TextSetting::new("", false, window, cx));
        let rescans = RESCANS.map(|(_, name)| name);
        let rescan_menu = cx.new(|cx| Menu::new("Full scan", rescans, 0, cx));
        let countries = COUNTRIES.iter().map(|(_, name)| *name);
        let countries: Vec<_> = std::iter::once(WHOLE_WORLD).chain(countries).collect();
        let country_menu = cx.new(|cx| Menu::new("Music charts from", countries, 0, cx));
        let is_server_here = sources.session.read(cx).is_server_here();
        let this_pc = is_server_here.then(|| {
            let session = sources.session.clone();
            cx.new(|cx| ThisPc::new(session, cx))
        });

        let mut subscriptions = vec![
            cx.observe_in(&settings, window, |this, _, window, cx| {
                this.show_name(window, cx);
                cx.notify();
            }),
            cx.observe(&sources.preferences, |_, _, cx| cx.notify()),
            cx.observe(&sources.updates, |_, _, cx| cx.notify()),
            cx.subscribe_in(
                &server_name,
                window,
                |this, _, Entered(name), window, cx| {
                    this.change(SettingChange::ServerName(name.clone()), window, cx);
                },
            ),
            cx.subscribe_in(
                &rescan_menu,
                window,
                |this, _, Chosen(index), window, cx| {
                    this.change(SettingChange::RescanHours(RESCANS[*index].0), window, cx);
                },
            ),
            cx.subscribe_in(
                &country_menu,
                window,
                |this, _, Chosen(index), window, cx| {
                    // The first choice is the whole world, which has no code.
                    let country = index.checked_sub(1).map(|index| COUNTRIES[index].0);
                    let country = country.unwrap_or_default().to_owned();
                    this.change(SettingChange::MusicCountry(country), window, cx);
                },
            ),
        ];
        subscriptions.extend(this_pc.as_ref().map(|this_pc| {
            cx.subscribe(this_pc, |_, _, event: &ScreenEvent, cx| {
                cx.emit(event.clone())
            })
        }));

        let focus = cx.focus_handle();
        let mut page = Self {
            _asking: Self::ask_for_version(&sources, cx),
            sources,
            server_name,
            rescan_menu,
            country_menu,
            this_pc,
            server_version: None,
            dialog: DialogSlot::new(focus.clone()),
            focus,
            _subscriptions: subscriptions,
        };
        page.show_name(window, cx);
        page
    }

    fn ask_for_version(sources: &Sources, cx: &mut Context<Self>) -> Task<()> {
        let session = sources.session.clone();
        let answer = session.update(cx, |session, cx| session.request(Client::health, cx));
        cx.spawn(async move |this, cx| {
            // Without it the page only lacks one row.
            let Ok(health) = answer.await else {
                return;
            };
            this.update(cx, |this, cx| {
                this.server_version = Some(health.version);
                cx.notify();
            })
            .ok();
        })
    }

    fn show_name(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let settings = self.sources.owned.settings.read(cx).value();
        let Some(name) = settings.map(|settings| settings.server_name.clone()) else {
            return;
        };
        self.server_name
            .update(cx, |field, cx| field.show(name, window, cx));
    }

    fn change(&mut self, change: SettingChange, window: &mut Window, cx: &mut Context<Self>) {
        let settings = self.sources.owned.settings.clone();
        let ask = move |client: &Client| client.change_setting(change);
        save(
            &settings,
            ask,
            window,
            cx,
            |this: &mut Self, result, _, cx| {
                match result {
                    // The name of the server comes with the catalogue.
                    Ok(_) => this
                        .sources
                        .catalogue
                        .update(cx, |catalogue, cx| catalogue.refresh(cx)),
                    Err(error) => cx.emit(ScreenEvent::Say(error.to_string().into())),
                }
            },
        );
    }

    fn change_password(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let session = self.sources.session.clone();
        let dialog = cx.new(|cx| PasswordDialog::new(session, window, cx));
        self.dialog
            .show(dialog, |page| &mut page.dialog, window, cx);
    }

    fn enter_tmdb_key(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let sources = self.sources.clone();
        let dialog = cx.new(|cx| TmdbDialog::new(sources, window, cx));
        self.dialog
            .show(dialog, |page| &mut page.dialog, window, cx);
    }

    fn ask_to_remove_tmdb_key(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let settings = self.sources.owned.settings.clone();
        let title = "Remove the TMDB key?";
        let text = "Search by actor and director, and links to IMDb, stop working in Halo for \
                    everyone.";
        let remove = |client: &Client| client.remove_tmdb_key().map(drop);
        let dialog =
            cx.new(|cx| ConfirmDialog::new(title, text, "Remove key", &settings, remove, cx));
        self.dialog
            .show(dialog, |page| &mut page.dialog, window, cx);
    }

    fn server_rows(&self, settings: &Settings, cx: &mut Context<Self>) -> Vec<Div> {
        let palette = Palette::of(cx);
        let watch = self.setting_switch(
            "Notice new files straight away",
            settings.watch_folders,
            SettingChange::WatchFolders,
            cx,
        );

        let hours = settings.rescan_hours;
        let rescan = RESCANS.iter().position(|(known, _)| *known == hours);
        let country = COUNTRIES
            .iter()
            .position(|(code, _)| *code == settings.music_country)
            .map_or(0, |index| index + 1);
        self.rescan_menu
            .update(cx, |menu, _| menu.show(rescan.unwrap_or(0), palette));
        self.country_menu
            .update(cx, |menu, _| menu.show(country, palette));

        let mut rows = vec![
            setting(
                "Server name",
                "Shown in apps",
                palette,
                self.server_name.clone(),
            ),
            setting("Notice new files straight away", "", palette, watch),
            setting(
                "Full scan",
                "Finds changes on network drives that don't report them.",
                palette,
                self.rescan_menu.clone(),
            ),
            setting("Music charts from", "", palette, self.country_menu.clone()),
            self.tmdb_row(settings.tmdb_key, cx),
            self.proxy_row(settings, cx),
        ];
        let port = settings.port.to_string();
        let facts = [
            ("Media folder", settings.media_root.clone()),
            ("Port", Some(port)),
            ("Version", self.server_version.clone()),
        ];
        for (name, value) in facts {
            let value = value.map(|value| setting_value(value, palette));
            rows.extend(value.map(|value| setting(name, "", palette, value)));
        }
        rows
    }

    fn setting_switch(
        &self,
        name: &'static str,
        is_on: bool,
        change: fn(bool) -> SettingChange,
        cx: &Context<Self>,
    ) -> Toggle {
        let page = cx.weak_entity();
        let turn = move |is_on, window: &mut Window, cx: &mut App| {
            let changed = page.update(cx, |page, cx| page.change(change(is_on), window, cx));
            // The page was closed meanwhile.
            changed.ok();
        };
        let is_saving = self.sources.owned.settings.read(cx).is_saving();
        switch(name, is_on, Palette::of(cx), turn).disabled(is_saving)
    }

    fn proxy_row(&self, settings: &Settings, cx: &Context<Self>) -> Div {
        let name = "Behind a proxy at home";
        // Choosing the owner's own proxy as the way in already says so.
        let is_certain = settings.outside_mode == WayIn::Proxy;
        let is_on = settings.behind_proxy || is_certain;
        let mut control = self.setting_switch(name, is_on, SettingChange::BehindProxy, cx);
        if is_certain {
            control = control.disabled(true);
        }
        let hint = "Lets the server see the address of each visitor instead of the proxy's.";
        setting(name, hint, Palette::of(cx), control)
    }

    fn tmdb_row(&self, key: TmdbKey, cx: &mut Context<Self>) -> Div {
        let palette = Palette::of(cx);
        let enter = cx.listener(|this, _: &ClickEvent, window, cx| {
            this.enter_tmdb_key(window, cx);
        });
        let remove = cx.listener(|this, _: &ClickEvent, window, cx| {
            this.ask_to_remove_tmdb_key(window, cx);
        });
        let has_key = key != TmdbKey::None;
        let label = if has_key { "Replace" } else { "Add key" };
        let about = match key {
            TmdbKey::Refused => "TMDB no longer accepts the saved key.",
            _ => "Optional. Adds search by actor and director.",
        };
        let state = match key {
            TmdbKey::None => None,
            TmdbKey::Working => Some(setting_value("Working", palette)),
            TmdbKey::Refused => Some(setting_value("Refused", palette).text_color(palette.red)),
        };
        let remove = has_key.then(|| remove_button("Remove the key", palette, remove));
        let control = div()
            .flex()
            .items_center()
            .gap(px(8.))
            .children(state.map(|state| state.pr(px(4.))))
            .child(button(label, palette, enter))
            .children(remove);
        setting("TMDB key", about, palette, control)
    }

    fn own_rows(&self, cx: &mut Context<Self>) -> Vec<Div> {
        let palette = Palette::of(cx);
        let change_password = cx.listener(|this, _: &ClickEvent, window, cx| {
            this.change_password(window, cx);
        });
        vec![
            theme_row(&self.sources.preferences, palette, cx),
            password_row(palette, change_password),
            sign_out_row(&self.sources.session, palette, cx),
            version_row(&self.sources.updates, palette, cx),
        ]
    }
}

impl Render for SettingsPage {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let palette = Palette::of(cx);
        let source = self.sources.owned.settings.clone();
        let settings = source.read(cx).value().cloned();
        let server = match settings {
            Some(settings) => Some(setting_box(self.server_rows(&settings, cx), palette)),
            None => failed_load(&source, palette, cx),
        };
        let this_pc = self.this_pc.clone().map(|this_pc| {
            div()
                .child(section_heading("The server on this PC"))
                .child(this_pc)
        });
        div()
            .max_w(px(WIDTH))
            .track_focus(&self.focus)
            .child(page_heading("Settings", None::<Div>).pb(px(8.)))
            .children(server)
            .children(this_pc)
            .child(section_heading("You and this app"))
            .child(setting_box(self.own_rows(cx), palette))
            .children(self.dialog.view())
    }
}
