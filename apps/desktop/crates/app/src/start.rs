//! How the app was started, and what has to happen before it opens.

use anyhow::{Context as _, Result};
use lms_host::{
    HOST_ARGUMENT, LET_IN_ARGUMENT, LocalServer, PROFILE_ARGUMENT, SIGN_IN_ARGUMENT, StartProblem,
    is_app_open,
};
use lms_updates::{Launch, Progress, ReadyUpdate, Updater};
use std::{
    path::{Path, PathBuf},
    process::ExitCode,
};

const FOLDER_NAME: &str = "Last Media Server";
/// Starts the server of this PC as well, whichever server the app is signed in to.
const SERVE_ARGUMENT: &str = "--with-server";

/// Where the app keeps its files. A profile keeps apart from the usual ones, for trying things.
pub struct Start {
    pub folder: PathBuf,
    pub profile: Option<String>,
    /// Runs the server of this PC in the background instead of opening the window.
    pub is_host: bool,
    /// The version that the setup program has just failed to install.
    pub failed_update: Option<ReadyUpdate>,
    is_sign_in: bool,
    needs_server: bool,
    /// Opens this folder to the server, with the rights of an administrator, and nothing else.
    lets_server_into: Option<PathBuf>,
}

impl Start {
    /// `--profile NAME` is for people, the others only for the app itself.
    pub fn new(launch: Launch) -> Result<Self> {
        let mut start = Self::from_arguments()?;
        if launch == Launch::AfterUpdate {
            // One that was installed doesn't wait any more.
            start.failed_update = Updater::installed().and_then(|updater| updater.ready());
        }
        Ok(start)
    }

    fn from_arguments() -> Result<Self> {
        let mut start = Self {
            folder: local_folder()?.join(FOLDER_NAME),
            profile: None,
            is_host: false,
            failed_update: None,
            is_sign_in: false,
            needs_server: false,
            lets_server_into: None,
        };
        let mut arguments = std::env::args().skip(1);
        while let Some(argument) = arguments.next() {
            match argument.as_str() {
                HOST_ARGUMENT => start.is_host = true,
                SIGN_IN_ARGUMENT => start.is_sign_in = true,
                SERVE_ARGUMENT => start.needs_server = true,
                LET_IN_ARGUMENT => start.lets_server_into = arguments.next().map(PathBuf::from),
                PROFILE_ARGUMENT => start.use_profile(arguments.next())?,
                _ => {}
            }
        }
        Ok(start)
    }

    fn use_profile(&mut self, name: Option<String>) -> Result<()> {
        let name = name
            .filter(|name| is_plain(name))
            .context("--profile needs a name of letters and numbers")?;
        self.folder = self.folder.join("profiles").join(&name);
        self.profile = Some(name);
        Ok(())
    }

    pub fn local_server(&self) -> LocalServer {
        LocalServer::new(&self.folder, self.profile.as_deref())
    }

    /// Whether this was only started to open a folder, and if so, how that went.
    pub fn lets_server_in(&self) -> Option<ExitCode> {
        let folder = self.lets_server_into.as_ref()?;
        Some(match self.local_server().let_in(folder) {
            Ok(()) => ExitCode::SUCCESS,
            Err(_) => ExitCode::FAILURE,
        })
    }

    /// Hands over to the setup program when a new version waits and nothing of the app is in
    /// use. Returns whether it did, and this process has to end then.
    pub fn installs_update(&self) -> bool {
        // One that failed would only fail again, and start the app without end. A host started
        // by the app can't know of that, but the app has just decided about the update itself.
        let is_started_by_app = self.is_host && !self.is_sign_in;
        if is_started_by_app || self.failed_update.is_some() {
            return false;
        }
        let Some(updater) = Updater::installed() else {
            return false;
        };
        let Some(update) = updater.ready() else {
            return false;
        };
        if self.local_server().is_running() || is_app_open(self.profile.as_deref()) {
            return false;
        }

        let progress = match self.is_host {
            true => Progress::Hidden,
            false => Progress::Shown,
        };
        let handed_over = updater.install(&update, progress, &self.arguments());
        if let Err(error) = &handed_over {
            // The version that is here still works, and offers the new one in its window.
            eprintln!("Could not install version {}: {error}", update.version());
        }
        handed_over.is_ok()
    }

    /// Starts the server of this PC when the last run of the app asked for it.
    pub fn serve(&self) {
        if !self.needs_server {
            return;
        }
        match self.local_server().start() {
            Ok(_) => {}
            Err(StartProblem::PortTaken(port)) => {
                eprintln!("Another program has the server's port, {port}");
            }
            Err(StartProblem::Other(error)) => eprintln!("Could not start the server: {error:#}"),
        }
    }

    /// What starts the app the same way again.
    fn arguments(&self) -> Vec<String> {
        let mut arguments = restart_arguments(self.profile.as_deref(), self.needs_server);
        if self.is_host {
            arguments.push(HOST_ARGUMENT.to_owned());
        }
        arguments
    }
}

/// What opens the window again after an update.
pub fn restart_arguments(profile: Option<&str>, needs_server: bool) -> Vec<String> {
    let mut arguments = Vec::new();
    if let Some(profile) = profile {
        arguments.extend([PROFILE_ARGUMENT.to_owned(), profile.to_owned()]);
    }
    if needs_server {
        arguments.push(SERVE_ARGUMENT.to_owned());
    }
    arguments
}

/// What the setup program has the installed version do before it is replaced. The app has
/// usually stopped the server already; this is for one started since.
pub fn before_update() {
    let stopped = installed_server().and_then(|server| server.stop_and_wait());
    if let Err(error) = stopped {
        eprintln!("Could not stop the server: {error:#}");
    }
}

/// Takes back what the app has set in Windows. Libraries and accounts stay on the PC.
pub fn before_uninstall() {
    before_update();
    let Ok(server) = installed_server() else {
        return;
    };
    if let Err(error) = server.start_with_windows(false) {
        eprintln!("Could not take the server out of the sign-in: {error:#}");
    }
    if let Err(error) = server.leave_windows() {
        eprintln!("Could not take back what the server was allowed: {error:#}");
    }
}

/// Goes to a folder that is always there. A program started from the app, such as a player,
/// begins where the app is, and would keep Windows from replacing the app's own folder.
pub fn leave_program_folder() {
    let left = local_folder().and_then(|folder| Ok(std::env::set_current_dir(folder)?));
    if let Err(error) = left {
        eprintln!("Could not leave the program's folder: {error:#}");
    }
}

fn installed_server() -> Result<LocalServer> {
    let folder = local_folder()?.join(FOLDER_NAME);
    Ok(LocalServer::new(Path::new(&folder), None))
}

fn local_folder() -> Result<PathBuf> {
    let folder = std::env::var_os("LOCALAPPDATA").context("LOCALAPPDATA is not set")?;
    Ok(PathBuf::from(folder))
}

fn is_plain(name: &str) -> bool {
    !name.is_empty() && name.chars().all(|letter| letter.is_ascii_alphanumeric())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn starts_the_same_way_again() {
        let mut start = Start {
            folder: PathBuf::from("app"),
            profile: None,
            is_host: true,
            failed_update: None,
            is_sign_in: true,
            needs_server: false,
            lets_server_into: None,
        };
        assert_eq!(start.arguments(), ["--host"]);

        start.use_profile(Some("trial".to_owned())).unwrap();
        assert_eq!(start.arguments(), ["--profile", "trial", "--host"]);
        assert_eq!(
            start.folder,
            Path::new("app").join("profiles").join("trial")
        );
        assert!(start.use_profile(Some("..".to_owned())).is_err());

        assert_eq!(restart_arguments(None, true), ["--with-server"]);
        assert!(restart_arguments(None, false).is_empty());
    }
}
