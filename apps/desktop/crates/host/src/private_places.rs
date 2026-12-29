use std::{
    env,
    path::{Path, PathBuf},
};

const SYSTEM_PLACES: [&str; 4] = [
    "SystemRoot",
    "ProgramFiles",
    "ProgramFiles(x86)",
    "ProgramData",
];
const SETTINGS_OF_APPS: [&str; 2] = ["APPDATA", "LOCALAPPDATA"];
/// The one folder among those of the people that is there for sharing.
const SHARED_BY_ALL: &str = "public";

/// Where Windows, the programs and the people of this PC keep what nobody else should read, such
/// as passwords and keys. The server is never let in, not even by an administrator: whoever broke
/// into it could ask for such a folder as if it held films.
pub struct PrivatePlaces {
    /// Private with everything in them.
    whole: Vec<PathBuf>,
    /// Holds a folder for each person.
    people: Option<PathBuf>,
}

impl PrivatePlaces {
    pub fn of_this_pc() -> Self {
        let named = SYSTEM_PLACES.iter().chain(&SETTINGS_OF_APPS);
        let home = env::home_dir();
        Self {
            whole: named
                .filter_map(env::var_os)
                .map(|place| lowercase(Path::new(&place)))
                .collect(),
            people: home.as_deref().and_then(Path::parent).map(lowercase),
        }
    }

    /// Whether a private place is in the folder, or the folder in one.
    pub fn touch(&self, folder: &Path) -> bool {
        let folder = lowercase(folder);
        let is_near = |place: &PathBuf| place.starts_with(&folder) || folder.starts_with(place);
        self.whole.iter().any(is_near) || self.touch_a_person(&folder)
    }

    /// A person's films and music may be opened, but neither everything of theirs nor what
    /// programs keep there.
    fn touch_a_person(&self, folder: &Path) -> bool {
        let Some(people) = &self.people else {
            return false;
        };
        if people.starts_with(folder) {
            return true;
        }
        let Ok(within) = folder.strip_prefix(people) else {
            return false;
        };
        let mut names = within.iter().map(|name| name.to_string_lossy());
        let person = names.next();
        match names.next() {
            None => person.is_some_and(|person| person != SHARED_BY_ALL),
            Some(first) => first == "appdata" || first.starts_with('.'),
        }
    }
}

/// Windows doesn't tell capitals from small letters in names.
fn lowercase(folder: &Path) -> PathBuf {
    folder.to_string_lossy().to_lowercase().into()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn touch(folder: &str) -> bool {
        let places = PrivatePlaces {
            whole: vec![r"c:\windows".into(), r"c:\program files".into()],
            people: Some(r"c:\users".into()),
        };
        places.touch(Path::new(folder))
    }

    #[test]
    fn keeps_out_of_what_belongs_to_windows_and_programs() {
        for folder in [
            r"C:\",
            r"C:\Windows",
            r"c:\WINDOWS\Temp",
            r"C:\Program Files\App",
        ] {
            assert!(touch(folder), "{folder}");
        }
    }

    #[test]
    fn keeps_out_of_what_programs_store_for_a_person() {
        for folder in [
            r"C:\Users",
            r"C:\Users\Ana",
            r"C:\Users\Ana\.ssh",
            r"C:\Users\Ana\AppData\Local\Temp",
        ] {
            assert!(touch(folder), "{folder}");
        }
    }

    #[test]
    fn goes_where_people_keep_media() {
        for folder in [
            r"D:\",
            r"C:\Films",
            r"C:\Windows Films",
            r"C:\Users\Ana\Videos",
            r"C:\Users\Public",
        ] {
            assert!(!touch(folder), "{folder}");
        }
    }
}
