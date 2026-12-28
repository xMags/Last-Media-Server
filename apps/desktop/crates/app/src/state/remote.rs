use super::session::{Session, SessionEvent};
use gpui_kit::{Context, Entity, Subscription, Task, Window};
use lms_api::{Client, Error};
use std::time::Duration;

type Ask<T> = fn(&Client) -> Result<T, Error>;
type Pause<T> = fn(&T) -> Option<Duration>;

/// One thing the server knows and only its owner changes, such as the list of libraries. It is
/// asked for again after every change, so that what is shown is what the server has.
pub struct Remote<T> {
    session: Entity<Session>,
    ask: Ask<T>,
    /// How long to wait before asking again by itself, while something is going on.
    pause: Pause<T>,
    value: Option<T>,
    problem: Option<Error>,
    /// Grows with every change, so that an answer from before it is not taken up.
    changes: u64,
    loading: Option<Task<()>>,
    saving: Option<Task<()>>,
    _session: Subscription,
}

impl<T: PartialEq + Send + 'static> Remote<T> {
    pub fn new(session: Entity<Session>, ask: Ask<T>, cx: &mut Context<Self>) -> Self {
        let on_session = cx.subscribe(&session, |this, _, event, cx| match event {
            SessionEvent::SignedOut => this.clear(cx),
            SessionEvent::Returned if this.value.is_some() => this.refresh(cx),
            _ => {}
        });
        Self {
            session,
            ask,
            pause: |_| None,
            value: None,
            problem: None,
            changes: 0,
            loading: None,
            saving: None,
            _session: on_session,
        }
    }

    pub fn asking_again_after(mut self, pause: Pause<T>) -> Self {
        self.pause = pause;
        self
    }

    pub fn value(&self) -> Option<&T> {
        self.value.as_ref()
    }

    /// Why there is nothing to show, while there is nothing.
    pub fn problem(&self) -> Option<&Error> {
        self.problem.as_ref().filter(|_| self.value.is_none())
    }

    pub fn is_saving(&self) -> bool {
        self.saving.is_some()
    }

    pub fn refresh(&mut self, cx: &mut Context<Self>) {
        self.refresh_after(None, cx);
    }

    /// Stops asking again by itself.
    pub fn rest(&mut self) {
        self.loading = None;
    }

    fn refresh_after(&mut self, pause: Option<Duration>, cx: &mut Context<Self>) {
        let (session, ask, changes) = (self.session.clone(), self.ask, self.changes);
        // Starting again drops the older request, so its answer can't replace a newer one.
        self.loading = Some(cx.spawn(async move |this, cx| {
            if let Some(pause) = pause {
                cx.background_executor().timer(pause).await;
            }
            let answer = session.update(cx, |session, cx| session.request(ask, cx));
            let answer = answer.await;
            this.update(cx, |this, cx| {
                if this.changes == changes {
                    this.take(answer, cx);
                }
            })
            .ok();
        }));
    }

    fn take(&mut self, answer: Result<T, Error>, cx: &mut Context<Self>) {
        self.loading = None;
        match answer {
            Ok(value) => {
                let pause = (self.pause)(&value);
                self.value = Some(value);
                self.problem = None;
                if pause.is_some() {
                    self.refresh_after(pause, cx);
                }
            }
            Err(problem) => self.problem = Some(problem),
        }
        cx.notify();
    }

    fn clear(&mut self, cx: &mut Context<Self>) {
        self.changes += 1;
        self.value = None;
        self.problem = None;
        self.loading = None;
        self.saving = None;
        cx.notify();
    }
}

/// Changes something on the server for the page of `cx`, then calls `done` there. One change of
/// a [`Remote`] at a time: another one is not even begun. The change goes on when the page is
/// closed meanwhile.
pub fn save<T, R, P>(
    remote: &Entity<Remote<T>>,
    change: impl FnOnce(&Client) -> Result<R, Error> + Send + 'static,
    window: &mut Window,
    cx: &mut Context<P>,
    done: impl FnOnce(&mut P, Result<R, Error>, &mut Window, &mut Context<P>) + 'static,
) where
    T: PartialEq + Send + 'static,
    R: Send + 'static,
    P: 'static,
{
    if remote.read(cx).is_saving() {
        return;
    }
    let answer = remote.update(cx, |remote, cx| {
        remote.changes += 1;
        remote.loading = None;
        let ask = remote.ask;
        remote.session.update(cx, |session, cx| {
            let change_and_ask = move |client: &Client| {
                let result = change(client);
                Ok((result, ask(client)))
            };
            session.request(change_and_ask, cx)
        })
    });

    let owner = remote.clone();
    let task = cx.spawn_in(window, async move |page, cx| {
        let (result, value) = match answer.await {
            Ok(answers) => answers,
            Err(error) => (Err(error.clone()), Err(error)),
        };
        let reported = result.as_ref().err().cloned();
        owner.update(cx, |remote, cx| {
            remote.saving = None;
            if let Some(error) = reported {
                remote
                    .session
                    .update(cx, |session, cx| session.report(&error, cx));
            }
            remote.take(value, cx);
        });
        page.update_in(cx, |page, window, cx| done(page, result, window, cx))
            // The page was closed meanwhile. The change is made all the same.
            .ok();
    });
    remote.update(cx, |remote, cx| {
        remote.saving = Some(task);
        cx.notify();
    });
}
