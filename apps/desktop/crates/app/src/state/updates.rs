use crate::{
    preferences::Preferences,
    start::{Start, restart_arguments},
};
use anyhow::Result;
use gpui_kit::{AppContext as _, Context, Entity, Task};
use lms_host::{LocalServer, StartProblem};
use lms_updates::{Progress, ROUND_PAUSE, ReadyUpdate, Rounds, Updater};

/// How far the new version is, once it is on this PC.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum UpdateStep {
    Offered,
    /// The person wants it later. It installs itself when the app is next started.
    Postponed,
    Installing,
    Failed,
}

/// Owns the new version of the app: gets it in the background and installs it when asked.
pub struct Updates {
    ready: Option<ReadyUpdate>,
    step: UpdateStep,
    updater: Option<Updater>,
    local_server: LocalServer,
    profile: Option<String>,
    preferences: Entity<Preferences>,
    installing: Option<Task<()>>,
    _looking: Task<()>,
}

impl Updates {
    pub fn new(start: &Start, preferences: Entity<Preferences>, cx: &mut Context<Self>) -> Self {
        let updater = Updater::installed();
        let looking = updater
            .clone()
            .map(|updater| Self::keep_looking(updater, cx));
        let step = match start.failed_update {
            Some(_) => UpdateStep::Failed,
            None => UpdateStep::Offered,
        };
        Self {
            ready: start.failed_update.clone(),
            step,
            updater,
            local_server: start.local_server(),
            profile: start.profile.clone(),
            preferences,
            installing: None,
            _looking: looking.unwrap_or_else(|| Task::ready(())),
        }
    }

    /// The version that waits, and how far it is.
    pub fn waiting(&self) -> Option<(&str, UpdateStep)> {
        let ready = self.ready.as_ref()?;
        Some((ready.version(), self.step))
    }

    pub fn postpone(&mut self, cx: &mut Context<Self>) {
        self.step = UpdateStep::Postponed;
        cx.notify();
    }

    /// Stops the server of this PC if it runs, installs the new version and starts both again.
    pub fn install(&mut self, cx: &mut Context<Self>) {
        let (Some(updater), Some(update)) = (self.updater.clone(), self.ready.clone()) else {
            return;
        };
        if self.installing.is_some() {
            return;
        }
        self.step = UpdateStep::Installing;
        cx.notify();

        let (server, profile) = (self.local_server.clone(), self.profile.clone());
        let handed_over = cx.background_spawn(async move {
            hand_over(&updater, &update, &server, profile.as_deref())
        });
        self.installing = Some(cx.spawn(async move |this, cx| {
            let handed_over = handed_over.await;
            this.update(cx, |this, cx| this.finish_install(handed_over, cx))
                // The window was closed meanwhile, and the app ends with it.
                .ok();
        }));
    }

    fn finish_install(&mut self, handed_over: Result<()>, cx: &mut Context<Self>) {
        self.installing = None;
        if let Err(error) = handed_over {
            eprintln!("Could not install the new version: {error:#}");
            self.step = UpdateStep::Failed;
            cx.notify();
            return;
        }
        // The setup program waits for this process to end.
        self.preferences
            .update(cx, |preferences, _| preferences.finish());
        cx.quit();
    }

    fn keep_looking(updater: Updater, cx: &mut Context<Self>) -> Task<()> {
        cx.spawn(async move |this, cx| {
            let mut rounds = Rounds::new(updater);
            loop {
                let round = cx.background_spawn(async move {
                    rounds.fetch_if_due();
                    let ready = rounds.updater().ready();
                    (rounds, ready)
                });
                let (used, ready) = round.await;
                rounds = used;
                if this.update(cx, |this, cx| this.offer(ready, cx)).is_err() {
                    return;
                }
                cx.background_executor().timer(ROUND_PAUSE).await;
            }
        })
    }

    /// Offers a version once, so that one put off doesn't come back every few minutes.
    fn offer(&mut self, ready: Option<ReadyUpdate>, cx: &mut Context<Self>) {
        let version = |update: &Option<ReadyUpdate>| {
            update.as_ref().map(|update| update.version().to_owned())
        };
        if self.installing.is_some() || version(&ready) == version(&self.ready) {
            return;
        }
        self.ready = ready;
        self.step = UpdateStep::Offered;
        cx.notify();
    }
}

/// Everything before this process ends. If it fails the server runs again as before.
fn hand_over(
    updater: &Updater,
    update: &ReadyUpdate,
    server: &LocalServer,
    profile: Option<&str>,
) -> Result<()> {
    let was_running = server.is_running();
    server.stop_and_wait()?;

    let arguments = restart_arguments(profile, was_running);
    let handed_over = updater.install(update, Progress::Shown, &arguments);
    if handed_over.is_err() && was_running {
        start_again(server);
    }
    Ok(handed_over?)
}

fn start_again(server: &LocalServer) {
    if let Err(StartProblem::Other(error)) = server.start() {
        eprintln!("Could not start the server again: {error:#}");
    }
}
