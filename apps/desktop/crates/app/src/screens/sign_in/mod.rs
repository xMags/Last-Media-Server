mod this_pc;

use crate::{
    controls::{alert, button, field, heading, link, main_button, said},
    icons::Icon,
    preferences::Preferences,
    state::{Outdated, Session, SessionState, SetupCode},
    theme::{Palette, TypeScale},
};
use gpui_kit::{
    App, ClickEvent, Context, Div, Entity, IntoElement, Render, SharedString, Stateful,
    Subscription, Task, Window,
    base::input::{InputEvent, InputState},
    div,
    prelude::*,
    px, svg,
};
use lms_api::{APP_VERSION, Error, OLDEST_SERVER, ServerAddress};

const FORM_WIDTH: f32 = 360.0;
const LOGO_WIDTH: f32 = 36.0;
const LOGO_HEIGHT: f32 = 42.0;

/// Everything before the library: choosing a server, signing in, setting one up, and what is
/// in the way when none of that works.
pub struct SignInScreen {
    session: Entity<Session>,
    address: Entity<InputState>,
    code: Entity<InputState>,
    name: Entity<InputState>,
    password: Entity<InputState>,
    problem: Option<SharedString>,
    /// "Connect to a server" was chosen over running one on this PC.
    wants_address: bool,
    asking: Option<Task<()>>,
    /// The form whose first field was given the keyboard last.
    focused_form: Option<Form>,
    _subscriptions: Vec<Subscription>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Form {
    Address,
    SignIn,
    SetUp,
    /// As `SetUp`, without a code: the app that runs the server can read it.
    SetUpHere,
}

impl SignInScreen {
    pub fn new(
        session: Entity<Session>,
        preferences: &Entity<Preferences>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let remembered = preferences.read(cx).get().clone();
        let text =
            |value: Option<String>, hint: &'static str, window: &mut Window, cx: &mut App| {
                cx.new(|cx| {
                    InputState::new(window, cx)
                        .placeholder(hint)
                        .default_value(value.unwrap_or_default())
                })
            };
        let address = text(remembered.address, "192.168.1.20:4810", window, cx);
        let code = text(None, "", window, cx);
        let name = text(remembered.name, "", window, cx);
        let password = cx.new(|cx| InputState::new(window, cx).masked(true));

        let mut subscriptions = vec![cx.observe(&session, |this, _, cx| {
            this.problem = None;
            cx.notify();
        })];
        for input in [&address, &code, &name, &password] {
            subscriptions.push(cx.subscribe_in(
                input,
                window,
                |this, _, event: &InputEvent, window, cx| match event {
                    InputEvent::PressEnter { .. } => this.submit(window, cx),
                    InputEvent::Change => this.problem = None,
                    _ => {}
                },
            ));
        }

        Self {
            session,
            address,
            code,
            name,
            password,
            problem: None,
            wants_address: false,
            asking: None,
            focused_form: None,
            _subscriptions: subscriptions,
        }
    }

    fn form(&self, cx: &App) -> Option<Form> {
        let session = self.session.read(cx);
        match session.state() {
            SessionState::NoServer if self.has_choice(cx) => None,
            SessionState::NoServer => Some(Form::Address),
            SessionState::SignedOut {
                client,
                is_new: true,
                ..
            } => {
                let is_here = session.is_on_this_pc(client.address());
                Some(if is_here {
                    Form::SetUpHere
                } else {
                    Form::SetUp
                })
            }
            SessionState::SignedOut { is_new: false, .. } => Some(Form::SignIn),
            _ => None,
        }
    }

    /// Whether to ask first where the server is. A copy of the app without one has no choice.
    fn has_choice(&self, cx: &App) -> bool {
        !self.wants_address && self.session.read(cx).local_server().is_installed()
    }

    fn submit(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let is_asking = self.asking.is_some();
        let Some(form) = self.form(cx).filter(|_| !is_asking) else {
            return;
        };
        let value = |input: &Entity<InputState>| input.read(cx).value().to_string();
        let (code, name) = (value(&self.code), value(&self.name).trim().to_owned());
        let password = value(&self.password);

        let answer = match form {
            Form::Address => match ServerAddress::parse(&value(&self.address)) {
                Ok(address) => self.session.update(cx, |s, cx| s.connect(address, cx)),
                Err(problem) => return self.show_problem(problem.to_string(), cx),
            },
            Form::SignIn if name.is_empty() || password.is_empty() => {
                return self.show_problem("Enter your name and password.", cx);
            }
            Form::SetUp if code.is_empty() || name.is_empty() || password.is_empty() => {
                return self.show_problem("Fill in all three fields.", cx);
            }
            Form::SetUpHere if name.is_empty() || password.is_empty() => {
                return self.show_problem("Choose a name and a password.", cx);
            }
            Form::SignIn => self
                .session
                .update(cx, |s, cx| s.sign_in(name, password, cx)),
            Form::SetUp => {
                let code = SetupCode::Typed(code.trim().to_owned());
                self.session
                    .update(cx, |s, cx| s.set_up(code, name, password, cx))
            }
            Form::SetUpHere => self.session.update(cx, |s, cx| {
                s.set_up(SetupCode::OnThisPc, name, password, cx)
            }),
        };
        self.wait_for(answer, window, cx);
    }

    fn wait_for(
        &mut self,
        answer: Task<Result<(), Error>>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.problem = None;
        self.asking = Some(cx.spawn_in(window, async move |this, cx| {
            let answer = answer.await;
            this.update_in(cx, |this, window, cx| {
                this.asking = None;
                match answer {
                    // Never kept longer than it takes to sign in.
                    Ok(()) => this
                        .password
                        .update(cx, |input, cx| input.set_value("", window, cx)),
                    Err(error) => this.problem = Some(error.to_string().into()),
                }
                cx.notify();
            })
            .ok();
        }));
        cx.notify();
    }

    fn show_problem(&mut self, problem: impl Into<SharedString>, cx: &mut Context<Self>) {
        self.problem = Some(problem.into());
        cx.notify();
    }

    /// Gives the keyboard to the first field that is still empty when another form appears.
    fn focus_form(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let form = self.form(cx);
        if form == self.focused_form {
            return;
        }
        self.focused_form = form;
        let fields: &[&Entity<InputState>] = match form {
            Some(Form::Address) => &[&self.address],
            Some(Form::SignIn | Form::SetUpHere) => &[&self.name, &self.password],
            Some(Form::SetUp) => &[&self.code, &self.name, &self.password],
            None => return,
        };
        let empty = fields
            .iter()
            .find(|field| field.read(cx).value().is_empty());
        if let Some(field) = empty.or(fields.last()) {
            field.update(cx, |field, cx| field.focus(window, cx));
        }
    }

    fn address_form(&self, window: &Window, cx: &mut Context<Self>) -> Div {
        let palette = Palette::of(cx);
        let can_run_here = self.session.read(cx).local_server().is_installed();
        let back = cx.listener(|this, _: &ClickEvent, _, cx| {
            this.wants_address = false;
            this.problem = None;
            cx.notify();
        });
        let back = can_run_here.then(|| button("Back", palette, back));
        page(
            "Connect to your server",
            "The address you open its web page with.",
            palette,
        )
        .child(field("Address", &self.address, palette, window, cx))
        .children(self.problem_line(palette))
        .child(self.submit_row("Continue", back, cx))
    }

    fn sign_in_form(
        &self,
        address: &ServerAddress,
        has_ended: bool,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> Div {
        let palette = Palette::of(cx);
        let title = if has_ended {
            "You were signed out"
        } else {
            "Sign in"
        };
        page(title, self.place_name(address, cx), palette)
            .children(self.unencrypted_note(address, palette, cx))
            .child(field("Name", &self.name, palette, window, cx))
            .child(field("Password", &self.password, palette, window, cx))
            .children(self.problem_line(palette))
            .child(self.submit_row("Sign in", Some(self.other_server(cx)), cx))
    }

    fn set_up_form(&self, address: &ServerAddress, window: &Window, cx: &mut Context<Self>) -> Div {
        let palette = Palette::of(cx);
        let hint = "This server is new. Its log shows a setup code. Choose the name and \
                    password you will sign in with.";
        page("Set up your server", hint, palette)
            .children(self.unencrypted_note(address, palette, cx))
            .child(field("Setup code", &self.code, palette, window, cx))
            .child(field("Your name", &self.name, palette, window, cx))
            .child(field("Password", &self.password, palette, window, cx))
            .children(self.problem_line(palette))
            .child(self.submit_row("Set up", Some(self.other_server(cx)), cx))
    }

    fn set_up_here_form(&self, window: &Window, cx: &mut Context<Self>) -> Div {
        let palette = Palette::of(cx);
        let hint = "Choose the name and password you will sign in with, here and in your players.";
        page("Set up your server", hint, palette)
            .child(field("Your name", &self.name, palette, window, cx))
            .child(field("Password", &self.password, palette, window, cx))
            .children(self.problem_line(palette))
            .child(self.submit_row("Set up", Some(self.other_server(cx)), cx))
    }

    fn unreachable(&self, address: &ServerAddress, problem: &Error, cx: &mut Context<Self>) -> Div {
        let palette = Palette::of(cx);
        let text = if problem.is_connection() {
            "Can't reach the server. Trying again.".to_owned()
        } else {
            problem.to_string()
        };
        page(text, self.place_name(address, cx), palette).child(self.other_server(cx))
    }

    fn outdated(&self, which: &Outdated, cx: &mut Context<Self>) -> Div {
        let palette = Palette::of(cx);
        let (title, text) = match which {
            Outdated::Server { version } => (
                "Update the server to use this app",
                format!("It has version {version}. This app needs {OLDEST_SERVER} or later."),
            ),
            Outdated::App { needed } => (
                "Update this app to use the server",
                format!("This is version {APP_VERSION}. The server needs {needed} or later."),
            ),
        };
        page(title, text, palette).child(self.other_server(cx))
    }

    fn other_server(&self, cx: &mut Context<Self>) -> Div {
        let palette = Palette::of(cx);
        let change = cx.listener(|this, _: &ClickEvent, _, cx| {
            this.wants_address = false;
            this.session
                .update(cx, |session, cx| session.use_another_server(cx));
        });
        div()
            .flex()
            .child(button("Use another server", palette, change))
    }

    fn place_name(&self, address: &ServerAddress, cx: &App) -> String {
        if self.session.read(cx).is_on_this_pc(address) {
            "The server on this PC".to_owned()
        } else {
            address.to_string()
        }
    }

    /// Inside the home network that is fine, but the person should know.
    fn unencrypted_note(&self, address: &ServerAddress, palette: Palette, cx: &App) -> Option<Div> {
        if address.is_encrypted() || self.session.read(cx).is_on_this_pc(address) {
            return None;
        }
        let text = "This connection isn't encrypted. Use it only in a network you trust.";
        Some(
            div()
                .text_small()
                .text_color(palette.ink3)
                .child(said(text)),
        )
    }

    fn submit_row(
        &self,
        label: &'static str,
        other: Option<impl IntoElement>,
        cx: &mut Context<Self>,
    ) -> Div {
        let palette = Palette::of(cx);
        let submit = cx.listener(|this, _: &ClickEvent, window, cx| this.submit(window, cx));
        let submit = main_button(label, palette, submit).disabled(self.asking.is_some());
        div()
            .pt(px(4.))
            .flex()
            .items_center()
            .gap(px(8.))
            .child(submit)
            .children(other)
    }

    fn problem_line(&self, palette: Palette) -> Option<Stateful<Div>> {
        let problem = self.problem.clone()?;
        Some(alert(problem, palette))
    }

    fn sign_in_help(&self, cx: &App) -> Option<impl IntoElement + use<>> {
        let SessionState::SignedOut {
            client,
            is_new: false,
            ..
        } = self.session.read(cx).state()
        else {
            return None;
        };
        let palette = Palette::of(cx);
        let address = client.address().to_string();
        let console = link("console", "Open its web page", palette, move |_, _, cx| {
            cx.open_url(&address);
        });
        Some(
            div()
                .pt(px(8.))
                .flex()
                .text_color(palette.ink3)
                .child(console),
        )
    }
}

impl Render for SignInScreen {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        self.focus_form(window, cx);
        let session = self.session.clone();
        // The form needs the context while it reads the state, so the state's parts are copied.
        let content = match session.read(cx).state() {
            SessionState::Starting | SessionState::SignedIn(_) => div(),
            SessionState::NoServer if self.has_choice(cx) => self.choice(cx),
            SessionState::NoServer => self.address_form(window, cx),
            SessionState::StartingHere => self.starting_here(cx),
            SessionState::FailedHere { taken_port } => {
                let taken_port = *taken_port;
                self.failed_here(taken_port, cx)
            }
            SessionState::StoppedHere => self.stopped_here(cx),
            SessionState::SignedOut {
                client,
                is_new,
                has_ended,
            } => {
                let (address, has_ended) = (client.address().clone(), *has_ended);
                let is_here = session.read(cx).is_on_this_pc(&address);
                if *is_new && is_here {
                    self.set_up_here_form(window, cx)
                } else if *is_new {
                    self.set_up_form(&address, window, cx)
                } else {
                    self.sign_in_form(&address, has_ended, window, cx)
                }
            }
            SessionState::Unreachable { address, problem } => {
                let (address, problem) = (address.clone(), problem.clone());
                self.unreachable(&address, &problem, cx)
            }
            SessionState::Outdated(which) => {
                let which = which.clone();
                self.outdated(&which, cx)
            }
        };
        let help = self.sign_in_help(cx);

        div()
            .id("sign-in")
            .size_full()
            .overflow_y_scroll()
            .flex()
            .flex_col()
            .items_center()
            .pt(window.viewport_size().height * 0.16)
            .pb(px(48.))
            .child(div().w(px(FORM_WIDTH)).child(content).children(help))
    }
}

fn page(title: impl Into<SharedString>, hint: impl Into<SharedString>, palette: Palette) -> Div {
    let logo = svg()
        .path(Icon::Logo.path())
        .w(px(LOGO_WIDTH))
        .h(px(LOGO_HEIGHT))
        .text_color(palette.ink);
    div().flex().flex_col().gap(px(16.)).child(logo).child(
        div()
            .flex()
            .flex_col()
            .gap(px(4.))
            .child(heading(title, 1).text_file_name())
            .child(div().text_color(palette.ink3).child(said(hint))),
    )
}
