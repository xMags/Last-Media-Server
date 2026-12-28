//! Finds, downloads and installs new versions of the app.
//!
//! Only a copy made by the setup program can do that. Installing replaces the app's whole
//! folder and ends every program still running in it, so whoever installs a version first has
//! to stop the server of this PC.

mod rounds;

pub use rounds::{ROUND_PAUSE, Rounds};
pub use velopack::Error;

use std::cell::Cell;
use velopack::{UpdateCheck, UpdateManager, VelopackApp, VelopackAsset, sources::AutoSource};

/// Where new versions are published. A build for testing can look into a folder instead.
const SOURCE: &str = match option_env!("LMS_UPDATE_SOURCE") {
    Some(source) => source,
    None => "https://github.com/xMags/last-media-server",
};

/// Why the app was started.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Launch {
    Usual,
    /// By the setup program, after it installed a version or failed to.
    AfterUpdate,
}

/// Does what the setup program starts the app for while it installs or removes a version, and
/// ends the app then. This must come before anything else the app does.
///
/// Windows shows nothing of it, and the setup program waits only 15 seconds.
pub fn answer_setup(before_update: fn(), before_uninstall: fn()) -> Launch {
    let launch = Cell::new(Launch::Usual);
    VelopackApp::build()
        // The server may be running, which only the app itself can find out.
        .set_auto_apply_on_startup(false)
        .on_before_update_fast_callback(|_| before_update())
        .on_before_uninstall_fast_callback(|_| before_uninstall())
        .on_restarted(|_| launch.set(Launch::AfterUpdate))
        .run();
    launch.get()
}

/// A version that is on this PC and only has to be installed.
#[derive(Clone, Debug)]
pub struct ReadyUpdate {
    asset: VelopackAsset,
}

impl ReadyUpdate {
    pub fn version(&self) -> &str {
        &self.asset.Version
    }
}

/// Whether the setup program shows its progress.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Progress {
    Shown,
    Hidden,
}

/// Looks after the version of this copy of the app. Its calls read files or wait for the
/// network, so none of them belongs on the window's own thread.
#[derive(Clone)]
pub struct Updater {
    manager: UpdateManager,
}

impl Updater {
    /// Nothing for a copy that wasn't installed, such as one just built.
    pub fn installed() -> Option<Self> {
        let manager = UpdateManager::new(AutoSource::new(SOURCE), None, None).ok()?;
        Some(Self { manager })
    }

    pub fn ready(&self) -> Option<ReadyUpdate> {
        let asset = self.manager.get_update_pending_restart()?;
        Some(ReadyUpdate { asset })
    }

    /// Downloads the newest version unless this PC has it. Fails while another process of the
    /// app is at it.
    pub fn fetch(&self) -> Result<(), Error> {
        let UpdateCheck::UpdateAvailable(update) = self.manager.check_for_updates()? else {
            return Ok(());
        };
        self.manager.download_updates(&update, None)
    }

    /// Hands over to the setup program. That waits up to a minute for this process to end, and
    /// starts the app with `restart_arguments` afterwards, also when it failed.
    pub fn install(
        &self,
        update: &ReadyUpdate,
        progress: Progress,
        restart_arguments: &[String],
    ) -> Result<(), Error> {
        let is_silent = progress == Progress::Hidden;
        self.manager
            .wait_exit_then_apply_updates(&update.asset, is_silent, true, restart_arguments)
    }
}
