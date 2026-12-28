use crate::{
    HOST_ARGUMENT, PROFILE_ARGUMENT,
    backup::copy_before_new_version,
    place::{HostSettings, Place},
    port::{PROFILE_PORT, USUAL_PORT, free_port, is_taken},
    program::Program,
    signal::{RunningMark, StopSignal},
    startup,
    supervisor::supervise,
    tray::Tray,
};
use anyhow::{Context, Result, ensure};
use lms_updates::{ROUND_PAUSE, Rounds, Updater};
use std::{
    env,
    fs::{self, OpenOptions},
    io::Write,
    os::windows::process::CommandExt,
    path::{Path, PathBuf},
    process::{Command, Stdio},
    thread,
    time::{Duration, Instant},
};
use windows::Win32::System::Threading::DETACHED_PROCESS;

/// The host gives the server 8 seconds to end.
const LONGEST_STOP: Duration = Duration::from_secs(12);
const STOP_CHECK_DELAY: Duration = Duration::from_millis(50);

/// Why the server couldn't be started.
#[derive(Debug)]
pub enum StartProblem {
    /// Another program answers at the server's port.
    PortTaken(u16),
    Other(anyhow::Error),
}

impl From<anyhow::Error> for StartProblem {
    fn from(error: anyhow::Error) -> Self {
        Self::Other(error)
    }
}

/// The server this PC can run by itself.
#[derive(Clone, Debug)]
pub struct LocalServer {
    place: Place,
}

impl LocalServer {
    /// `app_folder` is where the app keeps its files, `profile` the one it was started with.
    pub fn new(app_folder: &Path, profile: Option<&str>) -> Self {
        Self {
            place: Place::new(app_folder, profile),
        }
    }

    /// Whether this copy of the app came with the server.
    pub fn is_installed(&self) -> bool {
        Program::installed().is_some()
    }

    /// The port of the server, once it was started here for the first time.
    pub fn port(&self) -> Option<u16> {
        self.place.settings().map(|settings| settings.port)
    }

    /// Starts the server unless it is running, and returns its port. The first time it also
    /// makes Windows start it at every sign-in. Asks around for a free port, so this must not
    /// run on the window's own thread.
    pub fn start(&self) -> Result<u16, StartProblem> {
        let settings = match self.place.settings() {
            Some(settings) => settings,
            None => self.start_first_time()?,
        };
        if RunningMark::exists(&self.place) {
            return Ok(settings.port);
        }
        // Other apps were given this port, so the server keeps it instead of taking another.
        if is_taken(settings.port) {
            return Err(StartProblem::PortTaken(settings.port));
        }
        self.start_host()?;
        Ok(settings.port)
    }

    pub fn stop(&self) {
        StopSignal::give_to(&self.place);
    }

    /// Stops the server and waits until nothing of it runs any more, which must be so before
    /// its files are replaced.
    pub fn stop_and_wait(&self) -> Result<()> {
        self.stop();
        let asked = Instant::now();
        while self.is_running() {
            ensure!(asked.elapsed() < LONGEST_STOP, "the server didn't stop");
            thread::sleep(STOP_CHECK_DELAY);
        }
        Ok(())
    }

    pub fn is_running(&self) -> bool {
        RunningMark::exists(&self.place)
    }

    /// The code a new server asks for. Being able to read it proves that this is the person
    /// whose PC runs the server.
    pub fn setup_code(&self) -> Option<String> {
        let code = fs::read_to_string(self.place.setup_code_file()).ok()?;
        Some(code.trim().to_owned()).filter(|code| !code.is_empty())
    }

    pub fn log_file(&self) -> PathBuf {
        self.place.log_file()
    }

    pub fn starts_with_windows(&self) -> bool {
        self.can_start_with_windows() && startup::is_on()
    }

    pub fn start_with_windows(&self, is_wanted: bool) -> Result<()> {
        if !self.can_start_with_windows() {
            return Ok(());
        }
        if is_wanted {
            startup::turn_on()
        } else {
            startup::turn_off()
        }
    }

    /// Is the host itself: runs the server until someone stops it.
    pub fn host(&self) -> Result<()> {
        let ended = self.run_host();
        if let Err(problem) = &ended {
            // The host has no window to say it in.
            self.note(problem);
        }
        ended
    }

    fn run_host(&self) -> Result<()> {
        let Some(_mark) = RunningMark::take(&self.place)? else {
            return Ok(());
        };
        let program = Program::installed().context("the server isn't beside the app")?;
        let settings = self
            .place
            .settings()
            .context("no server was started here")?;
        if let Err(problem) = copy_before_new_version(&self.place) {
            // Everyone would be without the server, for a copy that is hardly ever needed.
            self.note(&problem);
        }
        keep_looking_for_updates();
        let stop = StopSignal::create(&self.place)?;
        let tray = Tray::new(self.place.profile())?;
        let closer = tray.closer();

        thread::scope(|threads| {
            let server = threads.spawn(|| {
                let ended = supervise(&program, &self.place, settings, &stop);
                closer.close();
                ended
            });
            tray.run();
            // Signing out of Windows closes the tray first.
            stop.give();
            server.join().expect("the thread of the server panicked")
        })
    }

    fn start_first_time(&self) -> Result<HostSettings> {
        let usual = match self.place.profile() {
            Some(_) => PROFILE_PORT,
            None => USUAL_PORT,
        };
        let port = free_port(usual).context("no free port for the server")?;
        let settings = HostSettings { port };
        self.place
            .save_settings(settings)
            .context("saving the server's port")?;
        self.start_with_windows(true)?;
        Ok(settings)
    }

    fn note(&self, problem: &anyhow::Error) {
        let log = OpenOptions::new().append(true).open(self.log_file());
        if let Ok(mut log) = log {
            // Nothing is left to try when even this fails.
            let _ = writeln!(log, "Problem on this PC: {problem:#}");
        }
    }

    /// The host lives on when this process ends.
    fn start_host(&self) -> Result<()> {
        let app = env::current_exe().context("finding the app's own file")?;
        let mut command = Command::new(app);
        command.arg(HOST_ARGUMENT);
        if let Some(profile) = self.place.profile() {
            command.args([PROFILE_ARGUMENT, profile]);
        }
        command
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .creation_flags(DETACHED_PROCESS.0)
            .spawn()
            .context("starting the host")?;
        Ok(())
    }

    /// A profile is for trying things and must not leave anything in Windows.
    fn can_start_with_windows(&self) -> bool {
        self.place.profile().is_none()
    }
}

/// Most people open the window only now and then, so the host looks as well. The download ends
/// with the host, and what is unfinished then starts anew the next time.
fn keep_looking_for_updates() {
    let Some(updater) = Updater::installed() else {
        return;
    };
    let mut rounds = Rounds::new(updater);
    thread::spawn(move || {
        loop {
            rounds.fetch_if_due();
            thread::sleep(ROUND_PAUSE);
        }
    });
}
