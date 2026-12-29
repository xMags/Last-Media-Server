use super::{
    DialogSlot, dialogs::ConfirmDialog, failed_load, hint, outside_steps::Steps, page_heading,
    section_heading,
};
use crate::{
    controls::{
        alert, announcement, button, copy_field, key_stop, link, main_button, said, setting_box,
    },
    screens::{ScreenEvent, Sources},
    state::{Remote, save},
    theme::{Palette, TypeScale},
};
use gpui_kit::{
    ClickEvent, Context, Div, Entity, EventEmitter, FocusHandle, IntoElement, Render, Role,
    SharedString, Stateful, Subscription, Toggled, Window,
    base::input::{InputEvent, InputState},
    div,
    prelude::*,
    px,
};
use lms_api::{CheckResult, Client, Error, Outside, OutsideCheck, TunnelState, WayIn};
use lms_library::outside::domain_of;

const WAY_RADIUS: f32 = 8.0;
const WAYS: [(WayIn, &str, &str); 3] = [
    (
        WayIn::Off,
        "Home network only",
        "Apps reach this server only at home.",
    ),
    (
        WayIn::Tunnel,
        "Cloudflare Tunnel",
        "No changes to your router. Needs a domain on Cloudflare, which may limit streaming of \
         large videos.",
    ),
    (
        WayIn::Proxy,
        "My own reverse proxy",
        "Your router forwards ports 80 and 443 to Caddy or Nginx.",
    ),
];

/// How the server is reached from outside the home.
pub struct OutsidePage {
    pub(super) sources: Sources,
    pub(super) address: Entity<InputState>,
    pub(super) steps: Steps,
    is_checking: bool,
    /// How the last check went, or why there was none.
    checked: Option<CheckResult>,
    /// The working address is being replaced.
    is_changing: bool,
    /// The steps are open although the address works.
    has_steps_open: bool,
    dialog: DialogSlot,
    focus: FocusHandle,
    _subscriptions: Vec<Subscription>,
}

impl EventEmitter<ScreenEvent> for OutsidePage {}

impl OutsidePage {
    pub fn new(sources: Sources, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let outside = sources.owned.outside.clone();
        outside.update(cx, Remote::refresh);
        let address = cx.new(|cx| InputState::new(window, cx).placeholder("media.example.com"));
        let subscriptions = vec![
            cx.observe_in(&outside, window, |this, _, window, cx| {
                this.fill_in_address(window, cx);
                cx.notify();
            }),
            cx.subscribe_in(&address, window, |this, _, event, window, cx| match event {
                InputEvent::PressEnter { .. } => this.check(window, cx),
                InputEvent::Change => cx.notify(),
                _ => {}
            }),
        ];
        let focus = cx.focus_handle();
        let mut page = Self {
            steps: Steps::new(window, cx),
            sources,
            address,
            is_checking: false,
            checked: None,
            is_changing: false,
            has_steps_open: false,
            dialog: DialogSlot::new(focus.clone()),
            focus,
            _subscriptions: subscriptions,
        };
        page.fill_in_address(window, cx);
        page
    }

    /// Starts from the address in use, unless something was typed already.
    fn fill_in_address(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(outside) = self.sources.owned.outside.read(cx).value() else {
            return;
        };
        let known = domain_of(&outside.outside_url);
        if !known.is_empty() && self.address.read(cx).value().is_empty() {
            self.address
                .update(cx, |address, cx| address.set_value(known, window, cx));
        }
    }

    pub(super) fn domain(&self, cx: &Context<Self>) -> String {
        domain_of(&self.address.read(cx).value())
    }

    pub(super) fn is_saving(&self, cx: &Context<Self>) -> bool {
        self.sources.owned.outside.read(cx).is_saving()
    }

    /// Changes something and tells the person when it didn't work.
    pub(super) fn save<R: Send + 'static>(
        &mut self,
        change: impl FnOnce(&Client) -> Result<R, Error> + Send + 'static,
        window: &mut Window,
        cx: &mut Context<Self>,
        done: impl FnOnce(&mut Self, R, &mut Window, &mut Context<Self>) + 'static,
    ) {
        let outside = self.sources.owned.outside.clone();
        save(
            &outside,
            change,
            window,
            cx,
            |this: &mut Self, result, window, cx| {
                match result {
                    Ok(value) => done(this, value, window, cx),
                    Err(error) => cx.emit(ScreenEvent::Say(error.to_string().into())),
                }
                cx.notify();
            },
        );
    }

    fn choose(&mut self, way: WayIn, window: &mut Window, cx: &mut Context<Self>) {
        self.checked = None;
        self.is_changing = false;
        self.has_steps_open = false;
        let change = move |client: &Client| client.choose_way_in(way);
        self.save(change, window, cx, |this, outside, window, cx| {
            let domain = domain_of(&outside.outside_url);
            // A domain that is half typed stays when this way in has none yet.
            if !domain.is_empty() {
                this.address
                    .update(cx, |address, cx| address.set_value(domain, window, cx));
            }
        });
    }

    pub(super) fn check(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let domain = self.domain(cx);
        if domain.is_empty() || self.is_saving(cx) {
            return;
        }
        self.is_checking = true;
        self.checked = None;
        let outside = self.sources.owned.outside.clone();
        let check = move |client: &Client| client.check_outside(&domain);
        save(&outside, check, window, cx, Self::take_check);
        cx.notify();
    }

    fn take_check(
        &mut self,
        answer: Result<OutsideCheck, Error>,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.is_checking = false;
        let result = answer.map(|check| check.result);
        let result = result.unwrap_or_else(|error| CheckResult {
            ok: false,
            message: Some(error.to_string()),
        });
        if result.ok {
            self.is_changing = false;
            self.has_steps_open = false;
        }
        self.checked = Some(result);
        cx.notify();
    }

    fn ask_to_forget(&mut self, outside: &Outside, window: &mut Window, cx: &mut Context<Self>) {
        let text = format!(
            "Apps stop being given {} until you check an address again. The rest of \
             the setup is kept.",
            outside.outside_url
        );
        let source = self.sources.owned.outside.clone();
        let forget = |client: &Client| client.forget_outside().map(drop);
        let title = "Forget this address?";
        let dialog =
            cx.new(|cx| ConfirmDialog::new(title, text, "Forget address", &source, forget, cx));
        self.checked = None;
        self.dialog
            .show(dialog, |page| &mut page.dialog, window, cx);
    }

    pub(super) fn ask_to_remove_tunnel(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let source = self.sources.owned.outside.clone();
        let text = "Nobody reaches this server from outside then. The tunnel stays in your \
                    Cloudflare account.";
        let remove = |client: &Client| client.remove_tunnel().map(drop);
        let title = "Remove this tunnel?";
        let dialog =
            cx.new(|cx| ConfirmDialog::new(title, text, "Remove tunnel", &source, remove, cx));
        self.dialog
            .show(dialog, |page| &mut page.dialog, window, cx);
    }

    fn ways(&self, outside: &Outside, cx: &mut Context<Self>) -> Stateful<Div> {
        let palette = Palette::of(cx);
        let rows = WAYS.map(|(way, name, about)| {
            let is_chosen = outside.mode == way;
            let choose = cx.listener(move |this, _: &ClickEvent, window, cx| {
                if !is_chosen {
                    this.choose(way, window, cx);
                }
            });
            let row = way_row(name, about, is_chosen, palette)
                .on_click(choose)
                .children(paused_note(outside, way).map(|note| {
                    div()
                        .flex_none()
                        .text_small()
                        .text_color(palette.ink3)
                        .child(said(note))
                }));
            key_stop(row, WAY_RADIUS, palette).ring_inside()
        });
        setting_box(rows.map(|row| div().child(row)), palette)
            .id("ways")
            .role(Role::RadioGroup)
            .aria_label("Way in")
    }

    /// The address that works, and what to give to the players.
    fn working_address(&self, outside: &Outside, cx: &mut Context<Self>) -> Div {
        let palette = Palette::of(cx);
        let known = outside.clone();
        let forget = cx.listener(move |this, _: &ClickEvent, window, cx| {
            this.ask_to_forget(&known, window, cx);
        });
        let change = cx.listener(|this, _: &ClickEvent, window, cx| {
            this.is_changing = true;
            this.checked = None;
            this.address
                .update(cx, |address, cx| address.focus(window, cx));
            cx.notify();
        });
        let check = cx.listener(|this, _: &ClickEvent, window, cx| this.check(window, cx));
        let is_saving = self.is_saving(cx);
        let url = &outside.outside_url;
        let addresses = [
            ("Address", url.clone()),
            ("For Halo", format!("{url}/halo")),
            ("For Last Music Player", format!("{url}/music")),
        ];
        let addresses = addresses.map(|(name, address)| {
            div()
                .flex()
                .items_center()
                .gap(px(12.))
                .child(
                    div()
                        .w(px(170.))
                        .flex_none()
                        .text_color(palette.ink2)
                        .child(said(name)),
                )
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .child(copy_field(name, address, palette)),
                )
        });
        let label = if self.is_checking {
            "Checking…"
        } else {
            "Check again"
        };
        div().child(section_heading("Your address")).child(
            div()
                .flex()
                .flex_col()
                .gap(px(8.))
                .children(self.tunnel_state(outside, palette))
                .children(addresses)
                .children(self.check_answer(palette))
                .child(
                    div()
                        .pt(px(4.))
                        .flex()
                        .gap(px(8.))
                        .child(
                            button(label, palette, check)
                                .id("check-again")
                                .disabled(is_saving),
                        )
                        .child(button("Change", palette, change).disabled(is_saving))
                        .child(button("Forget", palette, forget).disabled(is_saving)),
                ),
        )
    }

    pub(super) fn check_answer(&self, palette: Palette) -> Option<Stateful<Div>> {
        let checked = self.checked.as_ref()?;
        if checked.ok {
            let text = "Reached the server from outside. Apps use this address.";
            return Some(announcement(text));
        }
        let message = checked.message.clone().unwrap_or_default();
        Some(alert(message, palette))
    }

    /// The last step: proves that the address leads to this server.
    pub(super) fn check_button(&self, cx: &mut Context<Self>) -> Div {
        let palette = Palette::of(cx);
        let check = cx.listener(|this, _: &ClickEvent, window, cx| this.check(window, cx));
        let is_ready = !self.domain(cx).is_empty() && !self.is_saving(cx);
        let label = if self.is_checking {
            "Checking…"
        } else {
            "Check and use"
        };
        div().flex().child(
            main_button(label, palette, check)
                .id("check")
                .disabled(!is_ready),
        )
    }

    pub(super) fn tunnel_state(&self, outside: &Outside, palette: Palette) -> Option<Div> {
        let is_used = outside.mode == WayIn::Tunnel && outside.tunnel.token_set;
        is_used.then(|| tunnel_line(outside, palette))
    }

    fn guide(&self, outside: &Outside, is_working: bool, cx: &mut Context<Self>) -> Div {
        let palette = Palette::of(cx);
        let name = match outside.mode {
            WayIn::Tunnel => "Set up the Cloudflare Tunnel",
            _ => "Set up your reverse proxy",
        };
        if is_working && !self.has_steps_open {
            let open = cx.listener(|this, _: &ClickEvent, _, cx| {
                this.has_steps_open = true;
                cx.notify();
            });
            let show = link("steps", "Show the setup steps", palette, open);
            return div()
                .pt(px(24.))
                .flex()
                .text_color(palette.ink2)
                .child(show);
        }
        let cancel = self.is_changing.then(|| {
            let cancel = cx.listener(|this, _: &ClickEvent, _, cx| {
                this.is_changing = false;
                this.checked = None;
                cx.notify();
            });
            button("Keep the current address", palette, cancel)
        });
        let steps = match outside.mode {
            WayIn::Tunnel => self.tunnel_steps(outside, !is_working, cx),
            _ => self.proxy_steps(outside, !is_working, cx),
        };
        div()
            .child(
                section_heading(name)
                    .flex()
                    .justify_between()
                    .children(cancel),
            )
            .child(steps)
    }
}

impl Render for OutsidePage {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let palette = Palette::of(cx);
        let source = self.sources.owned.outside.clone();
        let outside = source.read(cx).value().cloned();
        let page = div()
            .track_focus(&self.focus)
            .child(page_heading("Outside access", None::<Div>))
            .child(
                hint(
                    "Use this server away from home, at a domain of your own.",
                    palette,
                )
                .pb(px(16.)),
            )
            .children(self.dialog.view());
        let Some(outside) = outside else {
            return page.children(failed_load(&source, palette, cx));
        };
        let page = page.child(self.ways(&outside, cx));
        if outside.mode == WayIn::Off {
            return page;
        }
        let is_working = !outside.outside_url.is_empty() && !self.is_changing;
        page.children(is_working.then(|| self.working_address(&outside, cx)))
            .child(self.guide(&outside, is_working, cx))
    }
}

fn way_row(
    name: &'static str,
    about: &'static str,
    is_chosen: bool,
    palette: Palette,
) -> Stateful<Div> {
    let mark = div()
        .size(px(16.))
        .flex_none()
        .rounded_full()
        .border_color(if is_chosen { palette.ink } else { palette.ink3 })
        .map(|mark| {
            if is_chosen {
                mark.border(px(5.))
            } else {
                mark.border(px(1.5))
            }
        });
    div()
        .id(name)
        .role(Role::RadioButton)
        .aria_label(name)
        .aria_toggled(if is_chosen {
            Toggled::True
        } else {
            Toggled::False
        })
        .aria_description(about)
        .px(px(16.))
        .min_h(px(60.))
        .py(px(10.))
        .flex()
        .items_center()
        .gap(px(14.))
        .rounded(px(WAY_RADIUS))
        .cursor_pointer()
        .hover(|row| row.bg(palette.up))
        .child(mark)
        .child(
            div()
                .flex_1()
                .min_w_0()
                .child(name)
                .child(div().text_small().text_color(palette.ink3).child(about)),
        )
}

/// What a way in that isn't chosen keeps, so that going to another one is no loss.
fn paused_note(outside: &Outside, way: WayIn) -> Option<SharedString> {
    if way == outside.mode {
        return None;
    }
    let (address, has_tunnel) = match way {
        WayIn::Off => return None,
        WayIn::Tunnel => (&outside.saved.tunnel, outside.tunnel.token_set),
        WayIn::Proxy => (&outside.saved.proxy, false),
    };
    match (address.is_empty(), has_tunnel) {
        (false, _) => Some(format!("Paused, {}", domain_of(address)).into()),
        (true, true) => Some("Paused".into()),
        (true, false) => None,
    }
}

fn tunnel_line(outside: &Outside, palette: Palette) -> Div {
    if !outside.tunnel.is_allowed {
        let text = "The tunnel needs your permission. Allow it in the app on the PC the server \
                    runs on.";
        return div().text_color(palette.warn).child(announcement(text));
    }
    let (text, ink) = match outside.tunnel.state {
        TunnelState::Off => ("The tunnel is off", palette.ink3),
        TunnelState::Starting => ("The tunnel is connecting", palette.warn),
        TunnelState::Connected => ("The tunnel is connected", palette.ink2),
        TunnelState::Retrying => ("The tunnel is not connected", palette.red),
        TunnelState::Failed => ("The tunnel can't start", palette.red),
    };
    let error = outside.tunnel.error.clone();
    div()
        .text_color(ink)
        .child(announcement(text))
        .children(error.map(|error| alert(error, palette)))
}
