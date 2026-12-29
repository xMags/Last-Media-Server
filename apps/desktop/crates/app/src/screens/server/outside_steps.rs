//! The steps for each way in, one after the other.

use super::{hint, outside::OutsidePage};
use crate::{
    controls::{
        ChoiceBar, KeyStop, button, copy_field, fact, field_box, heading, key_stop, labelled_copy,
        link, main_button, remove_button, said, setting_box,
    },
    icons::Icon,
    theme::Palette,
};
use gpui_kit::{
    AnyElement, App, ClickEvent, Context, Div, Entity, FontWeight, IntoElement, Role, SharedString,
    Subscription, Transformation, Window,
    base::input::{InputEvent, InputState},
    div, percentage,
    prelude::*,
    px, svg,
};
use lms_api::{Client, Outside, TunnelState};
use lms_library::outside::{caddy_file, certbot_command, nginx_site, record_name};
use std::collections::HashSet;

const CLOUDFLARE_DASHBOARD: &str = "https://dash.cloudflare.com/";
const CHECK_EXPLAINED: &str = "The server calls itself through the internet at your address.";
const HELP_RADIUS: f32 = 3.0;
const TUNNEL_ID_SHOWN: usize = 8;

/// Where the owner's proxy runs, which decides how it reaches the server.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum ProxyPlace {
    Docker,
    SameComputer,
    OtherComputer,
}

impl ProxyPlace {
    const ALL: [(Self, &str); 3] = [
        (Self::Docker, "This computer, in Docker"),
        (Self::SameComputer, "This computer"),
        (Self::OtherComputer, "Another computer"),
    ];
}

/// What was entered and chosen in the steps.
pub struct Steps {
    token: Entity<InputState>,
    is_replacing_token: bool,
    proxy_place: usize,
    is_nginx: bool,
    /// The steps whose further help is shown.
    open_help: HashSet<usize>,
    _token: Subscription,
}

impl Steps {
    pub fn new(window: &mut Window, cx: &mut Context<OutsidePage>) -> Self {
        let token = cx.new(|cx| {
            InputState::new(window, cx)
                .masked(true)
                .placeholder("cloudflared service install eyJhIjoi…")
        });
        let on_token = cx.subscribe_in(&token, window, |page, _, event, window, cx| match event {
            InputEvent::PressEnter { .. } => page.save_token(window, cx),
            InputEvent::Change => cx.notify(),
            _ => {}
        });
        Self {
            token,
            is_replacing_token: false,
            proxy_place: 0,
            is_nginx: false,
            open_help: HashSet::new(),
            _token: on_token,
        }
    }
}

impl OutsidePage {
    fn save_token(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let pasted = self.steps.token.read(cx).value().trim().to_owned();
        if pasted.is_empty() || self.is_saving(cx) {
            return;
        }
        let change = move |client: &Client| client.save_tunnel(&pasted);
        self.save(change, window, cx, |this, outside, window, cx| {
            if let Some(id) = outside.tunnel.tunnel_id {
                this.sources
                    .permissions
                    .update(cx, |permissions, cx| permissions.allow_tunnel(id, cx));
            }
            this.steps.is_replacing_token = false;
            this.steps
                .token
                .update(cx, |token, cx| token.set_value("", window, cx));
        });
    }

    pub(super) fn tunnel_steps(
        &self,
        outside: &Outside,
        has_check: bool,
        cx: &mut Context<Self>,
    ) -> Div {
        let palette = Palette::of(cx);
        let target = format!("localhost:{}", outside.port);
        let dashboard = link(
            "dashboard",
            "Open the Cloudflare dashboard",
            palette,
            |_: &ClickEvent, _: &mut Window, cx: &mut App| cx.open_url(CLOUDFLARE_DASHBOARD),
        );
        let route_help = [
            format!("If the form has a separate Type, choose HTTP and enter {target} as the URL."),
            "Use one name in front of your domain. A longer one, such as media.home.example.com, \
             needs a paid certificate."
                .into(),
            "Don't put a Cloudflare Access login in front of it. Apps sign in to this server \
             themselves."
                .into(),
        ];
        let mut steps = vec![
            step(1, "Create a tunnel")
                .child(text(
                    "In the Cloudflare dashboard, go to Networking, then Tunnels, and create a \
                     Cloudflared tunnel. Every server needs a tunnel of its own.",
                    palette,
                ))
                .child(div().flex().child(dashboard)),
            step(2, "Paste its install command")
                .child(text(
                    "Any of the commands Cloudflare shows. This server takes the token from it \
                     and runs the tunnel itself.",
                    palette,
                ))
                .child(self.token_part(outside, cx))
                .children(self.tunnel_state(outside, palette)),
            step(3, "Add a route")
                .child(text(
                    "Open the tunnel, choose Add route, then Published application, and fill it \
                     in:",
                    palette,
                ))
                .child(values(
                    [
                        ("Subdomain", "media, or any other name"),
                        ("Domain", "Your domain"),
                    ],
                    palette,
                ))
                .child(labelled_copy(
                    "Service URL",
                    format!("http://{target}"),
                    palette,
                ))
                .child(self.more_help(3, &route_help, cx)),
        ];
        if has_check {
            steps.push(self.tunnel_check(outside, cx));
        }
        step_list(steps)
    }

    fn tunnel_check(&self, outside: &Outside, cx: &mut Context<Self>) -> Div {
        let palette = Palette::of(cx);
        let is_connected = outside.tunnel.state == TunnelState::Connected;
        let about = if is_connected {
            CHECK_EXPLAINED
        } else {
            "Wait until the tunnel is connected, then check your address."
        };
        step(4, "Check your address")
            .child(text(about, palette))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(8.))
                    .child(div().flex_1().min_w_0().child(self.address_field(cx)))
                    .child(self.check_button(cx)),
            )
            .children(self.check_answer(palette))
    }

    fn address_field(&self, cx: &mut Context<Self>) -> AnyElement {
        let palette = Palette::of(cx);
        FieldBox {
            label: "Your domain",
            input: self.address.clone(),
            palette,
        }
        .into_any_element()
    }

    /// The field for the token, or that there is one, which the server never shows again.
    fn token_part(&self, outside: &Outside, cx: &mut Context<Self>) -> Div {
        let palette = Palette::of(cx);
        let is_saving = self.is_saving(cx);
        if outside.tunnel.token_set && !self.steps.is_replacing_token {
            let id = outside.tunnel.tunnel_id.as_deref().unwrap_or_default();
            let id: String = id.chars().take(TUNNEL_ID_SHOWN).collect();
            let replace = cx.listener(|this, _: &ClickEvent, _, cx| {
                this.steps.is_replacing_token = true;
                cx.notify();
            });
            let remove = cx.listener(|this, _: &ClickEvent, window, cx| {
                this.ask_to_remove_tunnel(window, cx);
            });
            return div()
                .flex()
                .items_center()
                .gap(px(8.))
                .child(div().flex_1().child(said(format!("Tunnel {id}"))))
                .child(button("Replace", palette, replace))
                .child(remove_button("Remove the tunnel", palette, remove));
        }

        let save = cx.listener(|this, _: &ClickEvent, window, cx| this.save_token(window, cx));
        let cancel = outside.tunnel.token_set.then(|| {
            let cancel = cx.listener(|this, _: &ClickEvent, _, cx| {
                this.steps.is_replacing_token = false;
                cx.notify();
            });
            button("Cancel", palette, cancel)
        });
        let is_empty = self.steps.token.read(cx).value().trim().is_empty();
        let field = FieldBox {
            label: "Install command of the tunnel",
            input: self.steps.token.clone(),
            palette,
        };
        div()
            .flex()
            .items_center()
            .gap(px(8.))
            .child(div().flex_1().min_w_0().child(field))
            .children(cancel)
            .child(main_button("Save and connect", palette, save).disabled(is_empty || is_saving))
    }

    pub(super) fn proxy_steps(
        &self,
        outside: &Outside,
        has_check: bool,
        cx: &mut Context<Self>,
    ) -> Div {
        let palette = Palette::of(cx);
        let domain = self.domain(cx);
        let port = outside.port;
        let record_help = [
            "To see your public IP address, search \"what is my IP\" on a device at home.".into(),
            "If that address changes now and then, the record needs a dynamic DNS updater. A \
             Cloudflare Tunnel avoids this."
                .into(),
        ];
        let port_help = [
            "Port 80 lets the proxy get its HTTPS certificate. Apps use 443.".into(),
            "The server believes what your proxy says about the address of each visitor. Reached \
             directly from the internet, it couldn't tell a visitor from the proxy."
                .into(),
            "If the internet address your router shows differs from your public IP address, your \
             provider shares it between homes, and ports can't be opened. Use a Cloudflare \
             Tunnel then."
                .into(),
        ];
        let mut steps = vec![
            step(1, "Your domain").child(self.address_field(cx)),
            step(2, "Point it at your home")
                .child(text(
                    "Add this record where the DNS of your domain is managed:",
                    palette,
                ))
                .child(values(
                    [
                        ("Type", "A"),
                        ("Name", record_name(&domain)),
                        ("Value", "The public IP address of your home"),
                        ("Proxy", "DNS only, if it's on Cloudflare"),
                    ],
                    palette,
                ))
                .child(self.more_help(2, &record_help, cx)),
            step(3, "Open ports 80 and 443")
                .child(text(
                    format!(
                        "In the Port forwarding settings of your router, send TCP ports 80 and \
                         443 to the computer that runs your proxy. Don't forward port {port}: \
                         the server should only be reached through the proxy."
                    ),
                    palette,
                ))
                .child(self.more_help(3, &port_help, cx)),
            self.proxy_configuration(&domain, cx),
        ];
        if has_check {
            steps.push(self.proxy_check(&domain, palette, cx));
        }
        step_list(steps)
    }

    fn proxy_check(&self, domain: &str, palette: Palette, cx: &mut Context<Self>) -> Div {
        let checked = if domain.is_empty() {
            "Enter your domain in the first step".to_owned()
        } else {
            domain.to_owned()
        };
        step(5, "Check your address")
            .child(text(CHECK_EXPLAINED, palette))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(8.))
                    .child(text(checked, palette).flex_1().min_w_0())
                    .child(self.check_button(cx)),
            )
            .children(self.check_answer(palette))
    }

    /// What helps only when something goes wrong, folded away until then.
    fn more_help(&self, step: usize, lines: &[String], cx: &mut Context<Self>) -> Div {
        let palette = Palette::of(cx);
        let is_open = self.steps.open_help.contains(&step);
        let toggle = cx.listener(move |page, _: &ClickEvent, _, cx| {
            let open_help = &mut page.steps.open_help;
            if !open_help.remove(&step) {
                open_help.insert(step);
            }
            cx.notify();
        });
        let shown = if is_open { lines } else { &[] };
        let lines = shown.iter().map(|line| hint(line.clone(), palette));
        div()
            .flex()
            .flex_col()
            .items_start()
            .gap(px(8.))
            .child(help_toggle(step, is_open, palette, toggle))
            .children(lines)
    }

    fn proxy_configuration(&self, domain: &str, cx: &mut Context<Self>) -> Div {
        let palette = Palette::of(cx);
        let page = cx.weak_entity();
        let choose_place = move |index, _: &mut Window, cx: &mut App| {
            let chosen = page.update(cx, |page, cx| {
                page.steps.proxy_place = index;
                cx.notify();
            });
            // The page was closed meanwhile.
            chosen.ok();
        };
        let page = cx.weak_entity();
        let choose_proxy = move |index, _: &mut Window, cx: &mut App| {
            let chosen = page.update(cx, |page, cx| {
                page.steps.is_nginx = index == 1;
                cx.notify();
            });
            // The page was closed meanwhile.
            chosen.ok();
        };
        let places = ProxyPlace::ALL.map(|(_, name)| name);
        let (place, _) = ProxyPlace::ALL[self.steps.proxy_place];
        let target = self.proxy_target(place, cx);
        let is_nginx = self.steps.is_nginx;
        let (configuration, advice) = if is_nginx {
            let certbot = certbot_command(domain);
            (
                nginx_site(domain, &target),
                format!("Add it as a site and reload Nginx. For HTTPS, run {certbot}"),
            )
        } else {
            (
                caddy_file(domain, &target),
                "Add it to your Caddyfile and reload Caddy. It gets the HTTPS certificate by \
                 itself."
                    .to_owned(),
            )
        };
        let help = configuration_help(place, is_nginx);
        let place_bar = ChoiceBar::new(
            "Where your proxy runs",
            places,
            self.steps.proxy_place,
            palette,
            choose_place,
        );
        let proxies = ["Caddy", "Nginx"];
        let proxy_bar = ChoiceBar::new(
            "Your proxy",
            proxies,
            usize::from(is_nginx),
            palette,
            choose_proxy,
        );
        step(4, "Add it to your proxy")
            .child(text("Where your proxy runs, and which one it is:", palette))
            .child(place_bar)
            .child(div().w(px(200.)).child(proxy_bar))
            .child(copy_field("Configuration", configuration, palette))
            .child(text(advice, palette))
            .child(self.more_help(4, &help, cx))
    }

    /// Where the proxy sends requests so that they arrive at the server.
    fn proxy_target(&self, place: ProxyPlace, cx: &App) -> String {
        let at_home = self.sources.session.read(cx).home_address();
        let host_and_port = at_home.split("://").last().unwrap_or_default();
        let known_port = host_and_port.rsplit_once(':').map(|(_, port)| port);
        let outside = self.sources.owned.outside.read(cx).value();
        // At a domain there is no port to see.
        let listening = outside.map(|outside| outside.port.to_string());
        let port = known_port.map(str::to_owned).or(listening);
        let port = port.unwrap_or_default();
        match place {
            ProxyPlace::Docker => format!("host.docker.internal:{port}"),
            ProxyPlace::SameComputer => format!("localhost:{port}"),
            ProxyPlace::OtherComputer if known_port.is_some() => host_and_port.to_owned(),
            ProxyPlace::OtherComputer => format!("<this computer's address>:{port}"),
        }
    }
}

/// A field that finds out by itself, once it is drawn, whether the keyboard is in it.
#[derive(IntoElement)]
struct FieldBox {
    label: &'static str,
    input: Entity<InputState>,
    palette: Palette,
}

impl RenderOnce for FieldBox {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        field_box(self.label, &self.input, self.palette, window, cx)
    }
}

fn step(number: usize, name: &'static str) -> Div {
    div()
        .flex()
        .flex_col()
        .gap(px(8.))
        .child(heading(format!("{number}. {name}"), 3).font_weight(FontWeight::SEMIBOLD))
}

/// The line that unfolds what helps with a step. Its arrow points down while that is open.
fn help_toggle(
    step: usize,
    is_open: bool,
    palette: Palette,
    on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> KeyStop {
    let name = "If something doesn't match";
    let turn = if is_open { 0.0 } else { 0.75 };
    let arrow = svg()
        .path(Icon::Down.path())
        .size(px(12.))
        .flex_none()
        .text_color(palette.ink2)
        .with_transformation(Transformation::rotate(percentage(turn)));
    let toggle = div()
        .id(("help", step))
        .role(Role::Button)
        .aria_label(name)
        .aria_expanded(is_open)
        .flex()
        .items_center()
        .gap(px(6.))
        .rounded(px(HELP_RADIUS))
        .cursor_pointer()
        .text_color(palette.ink2)
        .hover(|toggle| toggle.text_color(palette.ink))
        .on_click(on_click)
        .child(arrow)
        .child(name);
    key_stop(toggle, HELP_RADIUS, palette)
}

fn text(words: impl Into<SharedString>, palette: Palette) -> Div {
    div().text_color(palette.ink2).child(said(words))
}

fn step_list(steps: Vec<Div>) -> Div {
    div()
        .pt(px(4.))
        .flex()
        .flex_col()
        .gap(px(24.))
        .children(steps)
}

fn configuration_help(place: ProxyPlace, is_nginx: bool) -> Vec<String> {
    let caddy = "Caddy in Docker reloads with docker exec <container> caddy reload --config \
                 /etc/caddy/Caddyfile";
    let docker = "If the proxy can't find host.docker.internal, which is usual on Linux, add \
                  extra_hosts: [\"host.docker.internal:host-gateway\"] to its compose service \
                  and create it again.";
    let dns = "A new DNS record can take a few minutes to be seen everywhere.";
    let mut help = Vec::new();
    if !is_nginx {
        help.push(caddy.to_owned());
    }
    if place == ProxyPlace::Docker {
        help.push(docker.to_owned());
    }
    help.push(dns.to_owned());
    help
}

/// What to enter in someone else's form, name by name.
fn values<const N: usize>(values: [(&'static str, &str); N], palette: Palette) -> Div {
    let rows = values.map(|(name, value)| fact(name, value.to_owned(), palette));
    setting_box(rows, palette)
}
