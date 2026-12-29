use crate::place::Place;
use anyhow::{Context, Result};
use std::ptr;
use windows::{
    Win32::{
        Foundation::{ERROR_ALREADY_EXISTS, HLOCAL, LocalFree},
        Security::{
            Authorization::ConvertSidToStringSidW,
            Authorization::ConvertStringSidToSidW,
            FreeSid,
            Isolation::{
                CreateAppContainerProfile, DeleteAppContainerProfile,
                DeriveAppContainerSidFromAppContainerName,
            },
            PSID,
        },
        System::{RemoteDesktop::ProcessIdToSessionId, Threading::GetCurrentProcessId},
    },
    core::{HRESULT, HSTRING, PWSTR, w},
};

const NAME: &str = "LastMediaServer";
/// The internet, and other devices at home. Nothing else is asked for.
const CAPABILITIES: [windows::core::PCWSTR; 2] = [w!("S-1-15-3-1"), w!("S-1-15-3-3")];

/// The closed box of Windows that the server runs in. A program in it is refused every file of
/// the person that wasn't opened to the box, and so is every program it starts.
pub struct AppContainer {
    name: HSTRING,
    sid: ContainerSid,
}

impl AppContainer {
    pub fn of(place: &Place) -> Result<Self> {
        let name = match place.profile() {
            Some(profile) => format!("{NAME}.{profile}"),
            None => NAME.to_owned(),
        };
        let name = HSTRING::from(name);
        // SAFETY: the name outlives the call, and the identity is owned from here on.
        let sid = unsafe { DeriveAppContainerSidFromAppContainerName(&name) }
            .context("naming the server's box")?;
        Ok(Self {
            name,
            sid: ContainerSid(sid),
        })
    }

    /// Makes the box known to Windows. It stays until it is deleted.
    pub fn create(&self) -> Result<()> {
        // SAFETY: the name outlives the call; the identity it returns is freed at once.
        let made = unsafe {
            CreateAppContainerProfile(&self.name, &self.name, &self.name, None)
                .map(|sid| drop(ContainerSid(sid)))
        };
        match made {
            Err(error) if error.code() != HRESULT::from_win32(ERROR_ALREADY_EXISTS.0) => {
                Err(error).context("creating the server's box")
            }
            _ => Ok(()),
        }
    }

    pub fn delete(&self) -> Result<()> {
        // SAFETY: the name outlives the call.
        unsafe { DeleteAppContainerProfile(&self.name) }.context("deleting the server's box")
    }

    pub fn sid(&self) -> PSID {
        self.sid.0
    }

    /// Where programs outside the box find a pipe that the server opened as `\\.\pipe\LOCAL\name`.
    pub fn pipe_path(&self, name: &str) -> Result<String> {
        let mut session = 0;
        // SAFETY: writes into `session` only.
        unsafe { ProcessIdToSessionId(GetCurrentProcessId(), &mut session) }
            .context("asking for the Windows session")?;
        let sid = text_of(self.sid())?;
        Ok(format!(
            r"\\.\pipe\Sessions\{session}\AppContainerNamedObjects\{sid}\{name}"
        ))
    }
}

struct ContainerSid(PSID);

// SAFETY: the identity is never changed after it was made, so any thread may read it.
unsafe impl Send for ContainerSid {}
// SAFETY: as above.
unsafe impl Sync for ContainerSid {}

impl Drop for ContainerSid {
    fn drop(&mut self) {
        // SAFETY: Windows made it to be freed this way, and this is its only owner.
        unsafe { FreeSid(self.0) };
    }
}

/// What the server may use beside its files.
pub struct Capabilities(Vec<PSID>);

impl Capabilities {
    pub fn new() -> Result<Self> {
        let mut found = Self(Vec::new());
        for text in CAPABILITIES {
            let mut sid = PSID(ptr::null_mut());
            // SAFETY: the text is a constant; the identity is owned from here on.
            unsafe { ConvertStringSidToSidW(text, &mut sid) }.context("naming a capability")?;
            found.0.push(sid);
        }
        Ok(found)
    }

    pub fn sids(&self) -> &[PSID] {
        &self.0
    }
}

impl Drop for Capabilities {
    fn drop(&mut self) {
        for sid in &self.0 {
            // SAFETY: Windows made each of them to be freed this way, and only here.
            unsafe { LocalFree(Some(HLOCAL(sid.0))) };
        }
    }
}

fn text_of(sid: PSID) -> Result<String> {
    let mut text = PWSTR::null();
    // SAFETY: `sid` is valid as long as its container; the text is copied, then freed.
    unsafe {
        ConvertSidToStringSidW(sid, &mut text).context("reading the box's identity")?;
        let copy = text.to_string();
        LocalFree(Some(HLOCAL(text.0.cast())));
        copy.context("reading the box's identity")
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::Path;

    #[test]
    fn each_profile_has_a_box_of_its_own() {
        let sid = |profile| {
            let container = AppContainer::of(&Place::new(Path::new("app"), profile)).unwrap();
            text_of(container.sid()).unwrap()
        };
        assert!(sid(None).starts_with("S-1-15-2-"));
        assert_eq!(sid(None), sid(None));
        assert_ne!(sid(None), sid(Some("trial")));
    }
}
