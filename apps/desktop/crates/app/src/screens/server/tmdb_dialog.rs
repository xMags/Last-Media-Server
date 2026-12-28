use super::{dialogs::DialogEnd, hint};
use crate::{
    controls::{button, dialog, field, link, main_button},
    screens::Sources,
    state::save,
    theme::Palette,
};
use gpui_kit::{
    App, ClickEvent, Context, Entity, EventEmitter, FocusHandle, Focusable, IntoElement, Render,
    SharedString, Subscription, Window,
    base::input::{InputEvent, InputState},
    div,
    prelude::*,
};
use lms_api::Client;

const KEY_PAGE: &str = "https://www.themoviedb.org/settings/api";

/// Takes the owner's TMDB key. The server tries it before keeping it.
pub struct TmdbDialog {
    sources: Sources,
    key: Entity<InputState>,
    is_saving: bool,
    problem: Option<SharedString>,
    focus: FocusHandle,
    _key: Subscription,
}

impl EventEmitter<DialogEnd> for TmdbDialog {}

impl TmdbDialog {
    pub fn new(sources: Sources, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let key = cx.new(|cx| InputState::new(window, cx).masked(true));
        let on_key = cx.subscribe_in(&key, window, |this, _, event, window, cx| match event {
            InputEvent::PressEnter { .. } => this.submit(window, cx),
            InputEvent::Change => cx.notify(),
            _ => {}
        });
        Self {
            sources,
            key,
            is_saving: false,
            problem: None,
            focus: cx.focus_handle(),
            _key: on_key,
        }
    }

    fn submit(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let key = self.key.read(cx).value().trim().to_owned();
        if self.is_saving || key.is_empty() {
            return;
        }
        self.is_saving = true;
        self.problem = None;
        let settings = self.sources.owned.settings.clone();
        let change = move |client: &Client| client.save_tmdb_key(&key);
        save(
            &settings,
            change,
            window,
            cx,
            |this: &mut Self, result, _, cx| {
                this.is_saving = false;
                match result {
                    Ok(_) => cx.emit(DialogEnd::Done),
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
}

impl Focusable for TmdbDialog {
    fn focus_handle(&self, cx: &App) -> FocusHandle {
        self.key.focus_handle(cx)
    }
}

impl Render for TmdbDialog {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let palette = Palette::of(cx);
        let close = cx.listener(|this, _: &ClickEvent, _, cx| this.cancel(cx));
        let cancel = cx.listener(|this, _: &ClickEvent, _, cx| this.cancel(cx));
        let enter = cx.listener(|this, _: &ClickEvent, window, cx| this.submit(window, cx));
        let submit = cx.listener(|this, _: &ClickEvent, window, cx| this.submit(window, cx));
        let open_page = |_: &ClickEvent, _: &mut Window, cx: &mut App| cx.open_url(KEY_PAGE);
        let get_key = link("get-key", "Get a free key", palette, open_page);
        let is_empty = self.key.read(cx).value().trim().is_empty();
        let label = if self.is_saving {
            "Checking…"
        } else {
            "Save"
        };
        let key = field("Key", &self.key, palette, window, cx).into_any_element();
        let about = "Adds search by actor and director in Halo, and links to IMDb.";
        dialog("TMDB key", &self.focus, palette, close, enter)
            .child(hint(about, palette))
            .child(key)
            .child(div().flex().text_color(palette.ink2).child(get_key))
            .problem(self.problem.clone())
            .button(button("Cancel", palette, cancel).disabled(self.is_saving))
            .button(
                main_button(label, palette, submit)
                    .id("save")
                    .disabled(self.is_saving || is_empty),
            )
            .finish(window, cx)
    }
}
