use crate::{
    app_container::AppContainer,
    contained::{Contained, Launch},
    door::PIPE_NAME,
    place::{HostSettings, Place},
};
use anyhow::{Context, Result};
use std::{
    env,
    ffi::OsString,
    fs::{self, File, OpenOptions},
    io,
    path::{Path, PathBuf},
};

/// The folder beside the app that holds the server, made by `scripts/bundle-server.mjs`.
const BUNDLE_FOLDER: &str = "server";
const LINKS_LEFT_ALONE: [&str; 2] = ["--preserve-symlinks-main", "--preserve-symlinks"];
const LOCAL_FOLDER: &str = "LOCALAPPDATA";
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

    pub fn folder(&self) -> &Path {
        &self.folder
    }

    pub fn tunnel_program(&self) -> PathBuf {
        self.tools().join("cloudflared.exe")
    }

    /// Makes the server ready in its box, where it waits to be let loose. It stops by itself
    /// when its input is closed.
    pub fn prepare(
        &self,
        container: &AppContainer,
        place: &Place,
        settings: HostSettings,
    ) -> Result<Contained> {
        let launch = Launch {
            program: self.folder.join("node.exe"),
            arguments: self.arguments(),
            folder: &self.folder,
            environment: self.environment(place, settings)?,
            log: open_log(&place.log_file()).context("opening the server's log")?,
        };
        Contained::prepare(container, &launch)
    }

    fn arguments(&self) -> Vec<OsString> {
        // Node otherwise looks at every folder above its files, which the box refuses.
        let mut arguments = LINKS_LEFT_ALONE.map(OsString::from).to_vec();
        arguments.push(self.folder.join("dist").join("index.js").into());
        arguments
    }

    /// The rest of the host's own stays outside of the box, as it may hold secrets.
    fn environment(
        &self,
        place: &Place,
        settings: HostSettings,
    ) -> Result<Vec<(&'static str, OsString)>> {
        let windows = env::var_os("SystemRoot").context("SystemRoot is not set")?;
        let local_folder = env::var_os(LOCAL_FOLDER).context("LOCALAPPDATA is not set")?;
        let search = [self.tools(), Path::new(&windows).join("System32")];
        Ok(vec![
            ("LMS_ALLOWED_FILE", place.allowed_file().into()),
            ("LMS_CONFIG_DIR", place.data_folder().into()),
            ("LMS_DOOR", format!(r"\\.\pipe\LOCAL\{PIPE_NAME}").into()),
            ("LMS_PORT", settings.port.to_string().into()),
            ("LMS_SETUP_CODE_FILE", place.setup_code_file().into()),
            ("LMS_STOP_WITH_STDIN", "1".into()),
            ("NODE_ENV", "production".into()),
            // Windows puts the box's own folder in its place, and fails without one.
            (LOCAL_FOLDER, local_folder),
            ("PATH", env::join_paths(search)?),
            ("SystemRoot", windows),
        ])
    }

    fn tools(&self) -> PathBuf {
        self.folder.join("tools")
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
