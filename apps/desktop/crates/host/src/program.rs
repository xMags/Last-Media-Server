use crate::place::{HostSettings, Place};
use anyhow::{Context, Result};
use std::{
    env,
    ffi::OsString,
    fs::{self, File, OpenOptions},
    io,
    os::windows::process::CommandExt,
    path::{Path, PathBuf},
    process::{Child, Command, Stdio},
};
use windows::Win32::System::Threading::CREATE_NO_WINDOW;

/// The folder beside the app that holds the server, made by `scripts/bundle-server.mjs`.
const BUNDLE_FOLDER: &str = "server";
/// A log that has grown beyond this is put aside at the next start.
const LONGEST_LOG: u64 = 5 * 1024 * 1024;

/// The server's program, as it was installed with the app.
pub struct Program {
    folder: PathBuf,
}

impl Program {
    /// Nothing when this copy of the app came without the server.
    pub fn installed() -> Option<Self> {
        let folder = env::current_exe().ok()?.parent()?.join(BUNDLE_FOLDER);
        folder.join("node.exe").is_file().then_some(Self { folder })
    }

    /// Starts the server. It stops by itself when its input is closed.
    pub fn start(&self, place: &Place, settings: HostSettings) -> Result<Child> {
        let data = place.data_folder();
        fs::create_dir_all(&data).with_context(|| format!("creating {}", data.display()))?;
        let log = open_log(&place.log_file()).context("opening the server's log")?;
        let errors = log.try_clone().context("opening the server's log")?;

        // A profile is for trying things, so other devices can't reach its server.
        let listens_on = match place.profile() {
            Some(_) => "127.0.0.1",
            None => "0.0.0.0",
        };
        Command::new(self.folder.join("node.exe"))
            .arg(self.folder.join("dist").join("index.js"))
            .current_dir(&self.folder)
            .env_remove("LMS_MEDIA_ROOT")
            .env_remove("NODE_OPTIONS")
            .env("NODE_ENV", "production")
            .env("PATH", self.search_path())
            .env("LMS_CONFIG_DIR", data)
            .env("LMS_HOST", listens_on)
            .env("LMS_PORT", settings.port.to_string())
            .env("LMS_SETUP_CODE_FILE", place.setup_code_file())
            .env("LMS_STOP_WITH_STDIN", "1")
            .stdin(Stdio::piped())
            .stdout(log)
            .stderr(errors)
            .creation_flags(CREATE_NO_WINDOW.0)
            .spawn()
            .context("starting the server")
    }

    /// The bundled tools come before any the PC has.
    fn search_path(&self) -> OsString {
        let usual = env::var_os("PATH").unwrap_or_default();
        let folders = std::iter::once(self.folder.join("tools")).chain(env::split_paths(&usual));
        env::join_paths(folders).unwrap_or(usual)
    }
}

/// Goes on in the log of the last start, so that the reason for a restart isn't lost.
fn open_log(file: &Path) -> io::Result<File> {
    if fs::metadata(file).is_ok_and(|log| log.len() > LONGEST_LOG) {
        fs::rename(file, file.with_extension("old.log"))?;
    }
    OpenOptions::new().create(true).append(true).open(file)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn puts_a_long_log_aside() {
        let folder = env::temp_dir().join(format!("lms-log-{}", std::process::id()));
        fs::create_dir_all(&folder).unwrap();
        let file = folder.join("server.log");

        fs::write(&file, "short").unwrap();
        open_log(&file).unwrap();
        assert_eq!(fs::read(&file).unwrap(), b"short");

        File::create(&file)
            .unwrap()
            .set_len(LONGEST_LOG + 1)
            .unwrap();
        open_log(&file).unwrap();
        assert_eq!(fs::metadata(&file).unwrap().len(), 0);
        assert!(folder.join("server.old.log").is_file());
        fs::remove_dir_all(folder).unwrap();
    }
}
