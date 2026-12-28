use crate::place::Place;
use anyhow::{Context, Result};
use std::{
    fs, io,
    path::{Path, PathBuf},
};

const VERSION: &str = env!("CARGO_PKG_VERSION");
/// The database, and beside it what SQLite hasn't written into it yet.
const DATABASE_FILES: [&str; 3] = ["lms.db", "lms.db-wal", "lms.db-shm"];

/// Copies the database before a new version of the server opens it for the first time, as the
/// new one may change it in a way the old one can't read. Only the newest copy is kept.
///
/// The server must not be running.
pub fn copy_before_new_version(place: &Place) -> Result<()> {
    copy_for_version(place, VERSION)
}

fn copy_for_version(place: &Place, version: &str) -> Result<()> {
    let last = fs::read_to_string(place.version_file()).ok();
    if last.as_deref() == Some(version) {
        return Ok(());
    }
    if place.data_folder().join(DATABASE_FILES[0]).is_file() {
        replace_copy(&place.data_folder(), &place.backup_folder())
            .context("copying the database before the new version")?;
    }
    fs::write(place.version_file(), version).context("remembering the server's version")
}

/// The last copy goes only when the new one is complete.
fn replace_copy(data: &Path, backup: &Path) -> io::Result<()> {
    let unfinished = backup.with_extension("new");
    remove_folder(&unfinished)?;
    fs::create_dir_all(&unfinished)?;
    for file in existing_files(data) {
        fs::copy(data.join(file), unfinished.join(file))?;
    }
    remove_folder(backup)?;
    fs::rename(unfinished, backup)
}

fn existing_files(data: &Path) -> impl Iterator<Item = &'static str> {
    let data = PathBuf::from(data);
    DATABASE_FILES
        .into_iter()
        .filter(move |file| data.join(file).is_file())
}

fn remove_folder(folder: &Path) -> io::Result<()> {
    match fs::remove_dir_all(folder) {
        Err(error) if error.kind() != io::ErrorKind::NotFound => Err(error),
        _ => Ok(()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Trial {
        folder: PathBuf,
        place: Place,
    }

    impl Trial {
        fn new(name: &str) -> Self {
            let folder = std::env::temp_dir().join(format!("lms-{name}-{}", std::process::id()));
            let place = Place::new(&folder, None);
            fs::create_dir_all(place.data_folder()).unwrap();
            Self { folder, place }
        }

        fn write(&self, file: &str, text: &str) {
            fs::write(self.place.data_folder().join(file), text).unwrap();
        }

        fn copied(&self, file: &str) -> Option<String> {
            fs::read_to_string(self.place.backup_folder().join(file)).ok()
        }
    }

    impl Drop for Trial {
        fn drop(&mut self) {
            // Only leaves something in the folder for temporary files.
            let _ = fs::remove_dir_all(&self.folder);
        }
    }

    #[test]
    fn copies_the_database_once_for_each_version() {
        let trial = Trial::new("backup");
        trial.write("lms.db", "first");
        trial.write("lms.db-wal", "waiting");
        copy_for_version(&trial.place, "1.0.0").unwrap();
        assert_eq!(trial.copied("lms.db").as_deref(), Some("first"));
        assert_eq!(trial.copied("lms.db-wal").as_deref(), Some("waiting"));

        trial.write("lms.db", "second");
        copy_for_version(&trial.place, "1.0.0").unwrap();
        assert_eq!(trial.copied("lms.db").as_deref(), Some("first"));

        fs::remove_file(trial.place.data_folder().join("lms.db-wal")).unwrap();
        copy_for_version(&trial.place, "1.1.0").unwrap();
        assert_eq!(trial.copied("lms.db").as_deref(), Some("second"));
        assert_eq!(trial.copied("lms.db-wal"), None);
    }

    #[test]
    fn a_new_server_has_nothing_to_copy() {
        let trial = Trial::new("no-backup");
        copy_for_version(&trial.place, "1.0.0").unwrap();
        assert!(!trial.place.backup_folder().exists());
    }
}
