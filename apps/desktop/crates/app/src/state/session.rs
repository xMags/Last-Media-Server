use super::sign_in_store::SignInStore;
use crate::preferences::Preferences;
use gpui_kit::{AppContext, Context, Entity, EventEmitter, Task};
use lms_api::{APP_VERSION, Client, Error, Health, Me, OLDEST_SERVER, ServerAddress, SignedIn};
use std::time::Duration;

const RETRY_DELAY: Duration = Duration::from_secs(4);

/// The person who is signed in, and the way to their server.
#[derive(Clone)]
pub struct Account {
    pub client: Client,
    pub me: Me,
}

/// Which side has to be updated before the two fit together.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Outdated {
    Server { version: String },
    App { needed: String },
}

pub enum SessionState {
    /// Looking whether someone is still signed in.
    Starting,
    /// No server is known yet, or another one is wanted.
    NoServer,
    /// The server is there and waits for a name and password. `is_new`: it has no owner yet.
    SignedOut {
        client: Client,
        is_new: bool,
        has_ended: bool,
    },
    /// The known server didn't answer at the start. Tried again until it does.
    Unreachable {
        address: ServerAddress,
        problem: Error,
    },
    Outdated(Outdated),
    SignedIn(Account),
}

/// What other pieces have to react to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SessionEvent {
    SignedIn,
    SignedOut,
    /// The server answers again after it was away.
    Returned,
}

/// Owns the server address and who is signed in.
pub struct Session {
    state: SessionState,
    /// The server stopped answering while someone is signed in.
    is_away: bool,
    pc_name: String,
    preferences: Entity<Preferences>,
    store: SignInStore,
    /// Grows with every change of server or person, so late answers can be told apart.
    generation: u64,
    connecting: Option<Task<()>>,
    waiting: Option<Task<()>>,
}

impl EventEmitter<SessionEvent> for Session {}

impl Session {
    pub fn new(
        preferences: Entity<Preferences>,
        profile: Option<&str>,
        pc_name: String,
        cx: &mut Context<Self>,
    ) -> Self {
        let mut session = Self {
            state: SessionState::Starting,
            is_away: false,
            pc_name,
            preferences,
            store: SignInStore::new(profile),
            generation: 0,
            connecting: None,
            waiting: None,
        };
        session.start(cx);
        session
    }

    pub fn state(&self) -> &SessionState {
        &self.state
    }

    pub fn account(&self) -> Option<&Account> {
        match &self.state {
            SessionState::SignedIn(account) => Some(account),
            _ => None,
        }
    }

    pub fn is_away(&self) -> bool {
        self.is_away
    }

    /// Goes back to the last server, or asks for one.
    fn start(&mut self, cx: &mut Context<Self>) {
        let known = self.preferences.read(cx).get().address.clone();
        match known.and_then(|address| ServerAddress::parse(&address).ok()) {
            Some(address) => self.resume(address, cx),
            None => self.set_state(SessionState::NoServer, cx),
        }
    }

    /// Signs in again with what Windows kept, trying until the server answers.
    fn resume(&mut self, address: ServerAddress, cx: &mut Context<Self>) {
        let client = Client::new(address.clone(), &self.pc_name);
        let token = self.store.read(&address, cx);
        self.connecting = Some(cx.spawn(async move |this, cx| {
            let client = match token.await {
                Some(token) => client.with_token(token),
                None => client,
            };
            loop {
                let asked = client.clone();
                let found = cx.background_spawn(async move { look(&asked) }).await;
                let retry = this.update(cx, |this, cx| this.found(client.clone(), found, cx));
                if !retry.unwrap_or(false) {
                    return;
                }
                cx.background_executor().timer(RETRY_DELAY).await;
            }
        }));
    }

    /// Takes up what a server said. Returns whether to ask it again later.
    fn found(
        &mut self,
        client: Client,
        found: Result<Found, Error>,
        cx: &mut Context<Self>,
    ) -> bool {
        let address = client.address().clone();
        let state = match found {
            Ok(Found::Person(me)) => SessionState::SignedIn(Account { client, me }),
            Ok(Found::Nobody { is_new }) => SessionState::SignedOut {
                client,
                is_new,
                has_ended: false,
            },
            Ok(Found::Outdated(which)) => SessionState::Outdated(which),
            Err(problem) => {
                let is_worth_retrying = problem.is_connection();
                self.set_state(SessionState::Unreachable { address, problem }, cx);
                return is_worth_retrying;
            }
        };
        self.set_state(state, cx);
        false
    }

    /// Asks the server at `address` whether this app can use it.
    pub fn connect(
        &mut self,
        address: ServerAddress,
        cx: &mut Context<Self>,
    ) -> Task<Result<(), Error>> {
        self.connecting = None;
        self.generation += 1;
        let generation = self.generation;
        let client = Client::new(address, &self.pc_name);

        cx.spawn(async move |this, cx| {
            let asked = client.clone();
            let found = cx.background_spawn(async move { look(&asked) }).await?;
            this.update(cx, |this, cx| {
                if this.generation == generation {
                    this.remember_address(client.address(), cx);
                    this.found(client, Ok(found), cx);
                }
            })
            // The window was closed meanwhile.
            .ok();
            Ok(())
        })
    }

    pub fn sign_in(
        &mut self,
        name: String,
        password: String,
        cx: &mut Context<Self>,
    ) -> Task<Result<(), Error>> {
        self.start_account(move |client| client.sign_in(&name, &password), cx)
    }

    /// Makes the person the owner of a server that has none.
    pub fn set_up(
        &mut self,
        code: String,
        name: String,
        password: String,
        cx: &mut Context<Self>,
    ) -> Task<Result<(), Error>> {
        self.start_account(move |client| client.set_up(&code, &name, &password), cx)
    }

    fn start_account(
        &mut self,
        ask: impl FnOnce(&Client) -> Result<SignedIn, Error> + Send + 'static,
        cx: &mut Context<Self>,
    ) -> Task<Result<(), Error>> {
        let SessionState::SignedOut { client, .. } = &self.state else {
            return Task::ready(Ok(()));
        };
        let (client, generation) = (client.clone(), self.generation);

        cx.spawn(async move |this, cx| {
            let asked = client.clone();
            let SignedIn { me, token } = cx.background_spawn(async move { ask(&asked) }).await?;
            this.update(cx, |this, cx| {
                if this.generation != generation {
                    return;
                }
                this.store.write(client.address(), &me.name, &token, cx);
                let name = me.name.clone();
                this.preferences.update(cx, |preferences, cx| {
                    preferences.change(|remembered| remembered.name = Some(name), cx);
                });
                let client = client.with_token(token);
                this.set_state(SessionState::SignedIn(Account { client, me }), cx);
            })
            .ok();
            Ok(())
        })
    }

    /// Signs out here at once; the server is told as soon as it can be.
    pub fn sign_out(&mut self, cx: &mut Context<Self>) {
        let SessionState::SignedIn(account) = &self.state else {
            return;
        };
        let client = account.client.clone();
        self.store.delete(client.address(), cx);
        cx.background_spawn(async move {
            if let Err(error) = client.sign_out() {
                eprintln!("The server was not told about the sign-out: {error}");
            }
        })
        .detach();
        self.end(false, cx);
    }

    /// Gives up the known server to enter another address.
    pub fn use_another_server(&mut self, cx: &mut Context<Self>) {
        self.connecting = None;
        self.set_state(SessionState::NoServer, cx);
    }

    /// Asks the server something for the signed-in person, away from the interface. A sign-in
    /// that ended and a server that went away are dealt with here, for every request alike.
    pub fn request<T: Send + 'static>(
        &self,
        ask: impl FnOnce(&Client) -> Result<T, Error> + Send + 'static,
        cx: &mut Context<Self>,
    ) -> Task<Result<T, Error>> {
        let Some(account) = self.account() else {
            return Task::ready(Err(Error::SignedOut));
        };
        let (client, generation) = (account.client.clone(), self.generation);

        cx.spawn(async move |this, cx| {
            let answer = cx.background_spawn(async move { ask(&client) }).await;
            this.update(cx, |this, cx| {
                if this.generation != generation {
                    return;
                }
                if let Err(error) = &answer {
                    this.report(error, cx);
                }
            })
            .ok();
            answer
        })
    }

    /// Acts on what a failed request says about the sign-in and the server.
    pub(super) fn report(&mut self, error: &Error, cx: &mut Context<Self>) {
        match error {
            Error::SignedOut => self.end(true, cx),
            Error::Unreachable => self.wait_for_return(cx),
            _ => {}
        }
    }

    fn end(&mut self, by_server: bool, cx: &mut Context<Self>) {
        let SessionState::SignedIn(account) = &self.state else {
            return;
        };
        let address = account.client.address().clone();
        self.store.delete(&address, cx);
        let client = Client::new(address, &self.pc_name);
        let state = SessionState::SignedOut {
            client,
            is_new: false,
            has_ended: by_server,
        };
        self.set_state(state, cx);
        cx.emit(SessionEvent::SignedOut);
    }

    fn wait_for_return(&mut self, cx: &mut Context<Self>) {
        let (false, Some(account)) = (self.is_away, self.account()) else {
            return;
        };
        let client = account.client.clone();
        self.is_away = true;
        cx.notify();

        self.waiting = Some(cx.spawn(async move |this, cx| {
            loop {
                cx.background_executor().timer(RETRY_DELAY).await;
                let client = client.clone();
                if cx
                    .background_spawn(async move { client.health() })
                    .await
                    .is_ok()
                {
                    break;
                }
            }
            this.update(cx, |this, cx| {
                this.is_away = false;
                cx.emit(SessionEvent::Returned);
                cx.notify();
            })
            .ok();
        }));
    }

    fn set_state(&mut self, state: SessionState, cx: &mut Context<Self>) {
        self.generation += 1;
        self.is_away = false;
        self.waiting = None;
        let is_signed_in = matches!(state, SessionState::SignedIn(_));
        self.state = state;
        if is_signed_in {
            cx.emit(SessionEvent::SignedIn);
        }
        cx.notify();
    }

    fn remember_address(&self, address: &ServerAddress, cx: &mut Context<Self>) {
        let address = address.to_string();
        self.preferences.update(cx, |preferences, cx| {
            preferences.change(|remembered| remembered.address = Some(address), cx);
        });
    }
}

enum Found {
    Person(Me),
    Nobody { is_new: bool },
    Outdated(Outdated),
}

/// What is at an address: a server that fits, and who is signed in there.
fn look(client: &Client) -> Result<Found, Error> {
    if let Some(outdated) = outdated(&client.health()?) {
        return Ok(Found::Outdated(outdated));
    }
    if !client.is_set_up()? {
        return Ok(Found::Nobody { is_new: true });
    }
    match client.me() {
        Ok(me) => Ok(Found::Person(me)),
        Err(Error::SignedOut) => Ok(Found::Nobody { is_new: false }),
        Err(error) => Err(error),
    }
}

fn outdated(health: &Health) -> Option<Outdated> {
    if version(&health.version) < version(OLDEST_SERVER) {
        return Some(Outdated::Server {
            version: health.version.clone(),
        });
    }
    let needed = health.oldest_desktop_app.as_ref()?;
    (version(APP_VERSION) < version(needed)).then(|| Outdated::App {
        needed: needed.clone(),
    })
}

/// `1.12.3` as numbers, so that 1.12 comes after 1.9.
fn version(text: &str) -> [u32; 3] {
    let mut parts = text
        .split(['.', '-', '+'])
        .map(|part| part.parse().unwrap_or(0));
    std::array::from_fn(|_| parts.next().unwrap_or(0))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn health(version: &str, oldest_app: Option<&str>) -> Health {
        Health {
            ok: true,
            version: version.into(),
            oldest_desktop_app: oldest_app.map(str::to_owned),
        }
    }

    #[test]
    fn says_which_side_is_too_old() {
        assert_eq!(outdated(&health(OLDEST_SERVER, Some(APP_VERSION))), None);
        assert_eq!(outdated(&health("9.0.0", Some("0.1.0"))), None);
        assert_eq!(
            outdated(&health("0.1.0", None)),
            Some(Outdated::Server {
                version: "0.1.0".into()
            })
        );
        assert_eq!(
            outdated(&health("9.0.0", Some("8.0.0"))),
            Some(Outdated::App {
                needed: "8.0.0".into()
            })
        );
    }

    #[test]
    fn compares_versions_as_numbers() {
        assert!(version("0.12.0") > version("0.9.9"));
        assert_eq!(version("1.2.3-beta"), [1, 2, 3]);
        assert_eq!(version("1"), [1, 0, 0]);
    }
}
