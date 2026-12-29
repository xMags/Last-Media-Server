use serde::{Deserialize, Serialize};
use std::{
    fs, io,
    path::{Path, PathBuf},
};

const MAIN_NAME: &str = "LastMediaServer";

/// Where the server of this PC keeps its things, and what its host is known by. A profile has
/// its own server, which only this PC can reach.
#[derive(Clone, Debug)]
pub struct Place {
    folder: PathBuf,
    profile: Option<String>,
}

/// What has to stay the same between two starts, as other devices rely on it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct HostSettings {
    pub port: u16,
}

impl Place {
    pub fn new(app_folder: &Path, profile: Option<&str>) -> Self {
        Self {
            folder: app_folder.join("server"),
            profile: profile.map(str::to_owned),
        }
    }

    pub fn profile(&self) -> Option<&str> {
        self.profile.as_deref()
    }

    /// The server's database, secrets and saved pictures.
    pub fn data_folder(&self) -> PathBuf {
        self.folder.join("data")
    }

    pub fn log_file(&self) -> PathBuf {
        self.folder.join("server.log")
    }

    /// Written by the server, so it lies among its own things.
    pub fn setup_code_file(&self) -> PathBuf {
        self.data_folder().join("setup-code.txt")
    }

    /// What the server may read but not change.
    pub fn shared_folder(&self) -> PathBuf {
        self.folder.join("shared")
    }

    pub fn allowed_file(&self) -> PathBuf {
        self.shared_folder().join("allowed.json")
    }

    /// The name that Windows knows one of the host's shared objects by.
    pub fn object_name(&self, object: &str) -> String {
        let profile = self.profile().unwrap_or("main");
        format!("Local\\{MAIN_NAME}.{profile}.{object}")
    }

    /// The version of the app that last ran the server.
    pub fn version_file(&self) -> PathBuf {
        self.folder.join("version.txt")
    }

    /// The database as it was before that version.
    pub fn backup_folder(&self) -> PathBuf {
        self.folder.join("before-update")
    }

    /// Nothing when no server was ever started here.
    pub fn settings(&self) -> Option<HostSettings> {
        let text = fs::read(self.settings_file()).ok()?;
        serde_json::from_slice(&text).ok()
    }

    pub fn save_settings(&self, settings: HostSettings) -> io::Result<()> {
        fs::create_dir_all(&self.folder)?;
        fs::write(self.settings_file(), serde_json::to_vec_pretty(&settings)?)
    }

    fn settings_file(&self) -> PathBuf {
        self.folder.join("host.json")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn remembers_the_port_of_each_profile() {
        let app = std::env::temp_dir().join(format!("lms-host-{}", std::process::id()));
        let place = Place::new(&app, None);
        assert_eq!(place.settings(), None);

        let settings = HostSettings { port: 4812 };
        place.save_settings(settings).unwrap();
        assert_eq!(place.settings(), Some(settings));
        fs::write(place.settings_file(), "{ damaged").unwrap();
        assert_eq!(place.settings(), None);
        fs::remove_dir_all(app).unwrap();
    }

    #[test]
    fn keeps_profiles_apart() {
        let main = Place::new(Path::new("app"), None);
        let trial = Place::new(Path::new("app"), Some("trial"));
        assert_ne!(main.object_name("Stop"), trial.object_name("Stop"));
    }
}
