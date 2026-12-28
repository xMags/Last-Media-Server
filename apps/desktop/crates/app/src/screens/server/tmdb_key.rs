use crate::{
    controls::{
        CONTROL_WIDTH, alert, button, field_box, link, main_button, said, setting_value,
        setting_with_notes,
    },
    icons::Icon,
    state::{Remote, save},
    theme::Palette,
};
use gpui_kit::{
    AnyElement, App, ClickEvent, Context, Div, Entity, EventEmitter, IntoElement, Render,
    SharedString, Subscription, Window,
    base::input::{InputEvent, InputState},
    div,
    prelude::*,
    px,
};
use lms_api::{Client, Settings, TmdbKey};

const NAME: &str = "TMDB key";
const KEY_PAGE: &str = "https://www.themoviedb.org/settings/api";
const REFUSED: &str = "TMDB no longer accepts the saved key.";

/// The owner wants the saved key gone. The page asks whether that is certain.
pub struct AskToRemoveKey;

/// The setting for the owner's TMDB key. The server tries a key before keeping it, and never shows
/// it again, only whether it works.
pub struct TmdbKeySetting {
    settings: Entity<Remote<Settings>>,
    key: Entity<InputState>,
    is_replacing: bool,
    is_saving: bool,
    problem: Option<SharedString>,
    _subscriptions: [Subscription; 2],
}

impl EventEmitter<AskToRemoveKey> for TmdbKeySetting {}

impl TmdbKeySetting {
    pub fn new(
        settings: Entity<Remote<Settings>>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let key = cx.new(|cx| {
            InputState::new(window, cx)
                .masked(true)
                .placeholder("Not set")
        });
        let on_key = cx.subscribe_in(&key, window, |this, _, event, window, cx| match event {
            InputEvent::PressEnter { .. } => this.submit(window, cx),
            InputEvent::Change => cx.notify(),
            _ => {}
        });
        let on_settings = cx.observe(&settings, |_, _, cx| cx.notify());
        Self {
            settings,
            key,
            is_replacing: false,
            is_saving: false,
            problem: None,
            _subscriptions: [on_key, on_settings],
        }
    }

    fn typed(&self, cx: &App) -> String {
        self.key.read(cx).value().trim().to_owned()
    }

    fn submit(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let key = self.typed(cx);
        if self.is_saving || key.is_empty() {
            return;
        }
        self.is_saving = true;
        self.problem = None;
        let settings = self.settings.clone();
        let change = move |client: &Client| client.save_tmdb_key(&key);
        save(
            &settings,
            change,
            window,
            cx,
            |this: &mut Self, result, window, cx| {
                this.is_saving = false;
                match result {
                    Ok(_) => this.close(window, cx),
                    Err(error) => this.problem = Some(error.to_string().into()),
                }
                cx.notify();
            },
        );
        cx.notify();
    }

    /// Forgets what was typed.
    fn close(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.is_replacing = false;
        self.problem = None;
        self.key.update(cx, |key, cx| key.set_value("", window, cx));
        cx.notify();
    }

    fn replace(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.is_replacing = true;
        self.key.update(cx, |key, cx| key.focus(window, cx));
        cx.notify();
    }

    fn saved_key(&self, state: TmdbKey, cx: &mut Context<Self>) -> Div {
        let palette = Palette::of(cx);
        let replace = cx.listener(|this, _: &ClickEvent, window, cx| this.replace(window, cx));
        let remove = cx.listener(|_, _: &ClickEvent, _, cx| cx.emit(AskToRemoveKey));
        let is_working = state == TmdbKey::Working;
        div()
            .flex()
            .items_center()
            .gap(px(8.))
            .children(is_working.then(|| {
                setting_value("Working", palette)
                    .pr(px(4.))
                    .text_color(palette.ink3)
            }))
            .child(button("Replace", palette, replace).spoken("Replace the TMDB key"))
            .child(
                button("Remove", palette, remove)
                    .removing()
                    .spoken("Remove the TMDB key"),
            )
    }

    fn form(&self, window: &mut Window, cx: &mut Context<Self>) -> Div {
        let palette = Palette::of(cx);
        let cancel = cx.listener(|this, _: &ClickEvent, window, cx| this.close(window, cx));
        let submit = cx.listener(|this, _: &ClickEvent, window, cx| this.submit(window, cx));
        let label = if self.is_saving {
            "Checking…"
        } else {
            "Save"
        };
        let cancel = self
            .is_replacing
            .then(|| button("Cancel", palette, cancel).disabled(self.is_saving));
        let save = (!self.typed(cx).is_empty()).then(|| {
            main_button(label, palette, submit)
                .id("save-key")
                .disabled(self.is_saving)
        });
        div()
            .w(px(CONTROL_WIDTH))
            .flex()
            .flex_wrap()
            .justify_end()
            .gap(px(8.))
            .child(field_box(NAME, &self.key, palette, window, cx).w_full())
            .children(cancel)
            .children(save)
    }

    fn notes(&self, state: TmdbKey, is_form: bool, palette: Palette) -> Vec<AnyElement> {
        let mut notes = Vec::new();
        if is_form {
            let open_page = |_: &ClickEvent, _: &mut Window, cx: &mut App| cx.open_url(KEY_PAGE);
            let get_key = link("get-key", "Get a free key", palette, open_page).underline();
            let about = div()
                .flex()
                .flex_wrap()
                .gap_x(px(4.))
                .child(said("Optional. Adds search by actor and director."))
                .child(get_key);
            notes.push(about.into_any_element());
        } else {
            notes.push(said("Search by actor and director"));
        }

        let refused = (state == TmdbKey::Refused && !is_form).then(|| REFUSED.into());
        let problem = self.problem.clone().or(refused);
        notes.extend(problem.map(|problem| alert(problem, palette).into_any_element()));
        notes
    }
}

impl Render for TmdbKeySetting {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let palette = Palette::of(cx);
        let settings = self.settings.read(cx).value();
        let state = settings.map_or(TmdbKey::None, |settings| settings.tmdb_key);
        let is_form = state == TmdbKey::None || self.is_replacing;
        let control = if is_form {
            self.form(window, cx)
        } else {
            self.saved_key(state, cx)
        };
        setting_with_notes(
            Icon::Key,
            NAME,
            self.notes(state, is_form, palette),
            palette,
            control,
        )
    }
}
