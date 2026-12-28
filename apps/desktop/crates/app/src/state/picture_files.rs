use std::{
    fs,
    hash::{DefaultHasher, Hash, Hasher},
    io,
    path::{Path, PathBuf},
    time::{Duration, SystemTime},
};

const LARGEST_TOTAL: u64 = 1024 * 1024 * 1024;
/// A picture replaced in place on the server keeps its address, so copies don't last for ever.
const LONGEST_KEPT: Duration = Duration::from_secs(30 * 24 * 60 * 60);

/// Copies of downloaded pictures on disk. Safe to use from several threads: every file is
/// written under another name first and then put in its place.
#[derive(Clone)]
pub struct PictureFiles {
    folder: PathBuf,
}

impl PictureFiles {
    pub fn new(folder: PathBuf) -> Self {
        Self { folder }
    }

    /// The copy of `address`, unless it is too old.
    pub fn read(&self, address: &str) -> Option<Vec<u8>> {
        let file = self.file(address);
        let age = fs::metadata(&file)
            .ok()?
            .modified()
            .ok()?
            .elapsed()
            .unwrap_or_default();
        if age > LONGEST_KEPT {
            return None;
        }
        fs::read(file).ok()
    }

    pub fn write(&self, address: &str, picture: &[u8]) -> io::Result<()> {
        let file = self.file(address);
        fs::create_dir_all(&self.folder)?;
        let new = file.with_extension("new");
        fs::write(&new, picture)?;
        fs::rename(new, file)
    }

    /// A copy that turned out to be damaged.
    pub fn forget(&self, address: &str) {
        // It is read again at worst.
        fs::remove_file(self.file(address)).ok();
    }

    /// Removes the oldest copies until the rest fits.
    pub fn trim(&self) -> io::Result<()> {
        self.trim_to(LARGEST_TOTAL)
    }

    pub fn clear(&self) -> io::Result<()> {
        match fs::remove_dir_all(&self.folder) {
            Err(error) if error.kind() != io::ErrorKind::NotFound => Err(error),
            _ => Ok(()),
        }
    }

    fn trim_to(&self, largest: u64) -> io::Result<()> {
        if !self.folder.exists() {
            return Ok(());
        }
        let mut files = Vec::new();
        for entry in fs::read_dir(&self.folder)? {
            let entry = entry?;
            let about = entry.metadata()?;
            files.push((
                about.modified().unwrap_or(SystemTime::UNIX_EPOCH),
                about.len(),
                entry,
            ));
        }
        files.sort_by_key(|(written, ..)| std::cmp::Reverse(*written));

        let mut total = 0;
        for (_, size, entry) in files {
            total += size;
            if total > largest {
                remove(&entry.path())?;
            }
        }
        Ok(())
    }

    fn file(&self, address: &str) -> PathBuf {
        let mut hasher = DefaultHasher::new();
        address.hash(&mut hasher);
        self.folder.join(format!("{:016x}", hasher.finish()))
    }
}

/// Another thread may have removed or replaced the file meanwhile.
fn remove(file: &Path) -> io::Result<()> {
    match fs::remove_file(file) {
        Err(error) if error.kind() != io::ErrorKind::NotFound => Err(error),
        _ => Ok(()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keeps_the_newest_that_fit() {
        let folder = std::env::temp_dir().join(format!("lms-pictures-{}", std::process::id()));
        let files = PictureFiles::new(folder);
        files.trim().unwrap();
        for (index, address) in ["old", "middle", "new"].into_iter().enumerate() {
            files.write(address, &[0; 100]).unwrap();
            let file = fs::File::options()
                .write(true)
                .open(files.file(address))
                .unwrap();
            let age = Duration::from_secs(100 - index as u64);
            file.set_modified(SystemTime::now() - age).unwrap();
        }

        files.trim_to(250).unwrap();
        let kept = ["old", "middle", "new"].map(|address| files.read(address).is_some());
        assert_eq!(kept, [false, true, true]);

        let file = fs::File::options()
            .write(true)
            .open(files.file("new"))
            .unwrap();
        file.set_modified(SystemTime::now() - LONGEST_KEPT * 2)
            .unwrap();
        assert!(files.read("new").is_none());

        files.clear().unwrap();
        files.clear().unwrap();
        assert!(files.read("middle").is_none());
    }
}
