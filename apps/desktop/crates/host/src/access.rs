use std::{ffi::c_void, fs, path::Path, ptr};
use windows::{
    Win32::{
        Foundation::{ERROR_SUCCESS, GENERIC_EXECUTE, GENERIC_READ, HLOCAL, LocalFree, MAX_PATH},
        Security::{
            ACCESS_ALLOWED_ACE, ACE_HEADER, ACL,
            Authorization::{
                ACCESS_MODE, EXPLICIT_ACCESS_W, GetNamedSecurityInfoW, REVOKE_ACCESS,
                SE_FILE_OBJECT, SET_ACCESS, SetEntriesInAclW, SetNamedSecurityInfoW,
                TRUSTEE_IS_SID, TRUSTEE_IS_UNKNOWN, TRUSTEE_W,
            },
            CONTAINER_INHERIT_ACE, DACL_SECURITY_INFORMATION, EqualSid, GetAce, INHERITED_ACE,
            OBJECT_INHERIT_ACE, PSECURITY_DESCRIPTOR, PSID,
        },
        Storage::FileSystem::{
            DELETE, FILE_GENERIC_WRITE, GetVolumeInformationW, GetVolumePathNameW,
        },
        System::SystemServices::FILE_PERSISTENT_ACLS,
    },
    core::{Error, HSTRING, PCWSTR, PWSTR, Result},
};

/// How far a folder is opened, with everything in it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Access {
    Read,
    /// Also adding, changing and deleting.
    Change,
}

impl Access {
    fn rights(self) -> u32 {
        let read = GENERIC_READ.0 | GENERIC_EXECUTE.0;
        match self {
            Self::Read => read,
            Self::Change => read | FILE_GENERIC_WRITE.0 | DELETE.0,
        }
    }
}

/// Lets `who` into a folder and all that is in it, now and later. Nothing else about who may
/// use the folder changes. Done again, it reaches files that were moved in since, as Windows
/// leaves those as they were elsewhere. Takes seconds for a folder with many files.
pub fn open_folder(folder: &Path, who: PSID, access: Access) -> Result<()> {
    change_entry(folder, who, access.rights(), SET_ACCESS)
}

/// Opens what is in the folder but got nothing from it, as far as the person may.
pub fn open_newcomers(folder: &Path, who: PSID) -> anyhow::Result<()> {
    for item in fs::read_dir(folder)? {
        let Ok(item) = item else { continue };
        let is_known = Permissions::of(&item.path()).is_ok_and(|now| now.lets_in(who));
        if !is_known {
            // Not the person's own. The scan tells that it can't be read.
            let _ = open_folder(&item.path(), who, Access::Read);
        } else if item.file_type().is_ok_and(|kind| kind.is_dir()) {
            let _ = open_newcomers(&item.path(), who);
        }
    }
    Ok(())
}

/// Whether the disk that the folder is on keeps permissions at all.
pub fn has_permissions(folder: &Path) -> Result<bool> {
    let mut disk = [0; MAX_PATH as usize + 1];
    let mut features = 0;
    // SAFETY: the name outlives both calls, which write into `disk` and `features` only.
    unsafe {
        GetVolumePathNameW(&HSTRING::from(folder), &mut disk)?;
        let disk = PCWSTR(disk.as_ptr());
        GetVolumeInformationW(disk, None, None, None, Some(&mut features), None)?;
    }
    Ok(features & FILE_PERSISTENT_ACLS != 0)
}

/// Takes the entry of `open_folder` away again.
pub fn close_folder(folder: &Path, who: PSID) -> Result<()> {
    change_entry(folder, who, 0, REVOKE_ACCESS)
}

/// Whether the folder has an entry of its own for `who`.
pub fn is_open(folder: &Path, who: PSID) -> Result<bool> {
    let current = Permissions::of(folder)?;
    Ok(current.has_entry_for(who))
}

fn change_entry(folder: &Path, who: PSID, rights: u32, mode: ACCESS_MODE) -> Result<()> {
    let current = Permissions::of(folder)?;
    if current.entries.is_null() {
        // Everyone may do everything here, as on a disk that knows no permissions. A list with
        // one entry would lock all others out.
        return Ok(());
    }

    let entry = EXPLICIT_ACCESS_W {
        grfAccessPermissions: rights,
        grfAccessMode: mode,
        grfInheritance: OBJECT_INHERIT_ACE | CONTAINER_INHERIT_ACE,
        Trustee: TRUSTEE_W {
            TrusteeForm: TRUSTEE_IS_SID,
            TrusteeType: TRUSTEE_IS_UNKNOWN,
            ptstrName: PWSTR(who.0.cast()),
            ..Default::default()
        },
    };
    let mut changed = Freed(ptr::null_mut());
    // SAFETY: `entry` and `current` outlive the call; the new list is owned from here on.
    unsafe { SetEntriesInAclW(Some(&[entry]), Some(current.entries), &mut changed.0) }.ok()?;

    let name = HSTRING::from(folder);
    // SAFETY: the name and the new list outlive the call.
    unsafe {
        SetNamedSecurityInfoW(
            &name,
            SE_FILE_OBJECT,
            DACL_SECURITY_INFORMATION,
            None,
            None,
            Some(changed.0),
            None,
        )
    }
    .ok()
}

/// Who may use a folder.
struct Permissions {
    /// Null when nothing is said, which lets everyone in.
    entries: *mut ACL,
    _holder: Freed<c_void>,
}

impl Permissions {
    fn of(folder: &Path) -> Result<Self> {
        let name = HSTRING::from(folder);
        let mut entries = ptr::null_mut();
        let mut holder = PSECURITY_DESCRIPTOR::default();
        // SAFETY: writes the two pointers; `entries` lies in `holder`, which is owned below.
        let read = unsafe {
            GetNamedSecurityInfoW(
                &name,
                SE_FILE_OBJECT,
                DACL_SECURITY_INFORMATION,
                None,
                None,
                Some(&mut entries),
                None,
                &mut holder,
            )
        };
        if read != ERROR_SUCCESS {
            return Err(Error::from_hresult(read.to_hresult()));
        }
        Ok(Self {
            entries,
            _holder: Freed(holder.0),
        })
    }

    /// Whether the folder itself has an entry for `who`.
    fn has_entry_for(&self, who: PSID) -> bool {
        self.has(who, |flags| flags & INHERITED_ACE.0 == 0)
    }

    /// Whether `who` has an entry here or from a folder above.
    fn lets_in(&self, who: PSID) -> bool {
        self.has(who, |_| true)
    }

    fn has(&self, who: PSID, counts: impl Fn(u32) -> bool) -> bool {
        // SAFETY: the list lies in `_holder`, which lives as long as `self`.
        let Some(list) = (unsafe { self.entries.as_ref() }) else {
            return false;
        };
        (0..u32::from(list.AceCount)).any(|index| {
            let mut entry = ptr::null_mut();
            // SAFETY: `index` is below the number of entries. Every kind of entry begins with
            // its header, and the kind looked for holds the identity where it is read.
            unsafe {
                if GetAce(list, index, &mut entry).is_err() {
                    return false;
                }
                let header = &*entry.cast::<ACE_HEADER>();
                let allows = header.AceType == ACCESS_ALLOWED;
                allows && counts(header.AceFlags.into()) && {
                    let entry = entry.cast::<ACCESS_ALLOWED_ACE>();
                    let sid = PSID((&raw mut (*entry).SidStart).cast());
                    EqualSid(sid, who).is_ok()
                }
            }
        })
    }
}

const ACCESS_ALLOWED: u8 = 0;

/// Memory that Windows handed out.
struct Freed<T>(*mut T);

impl<T> Drop for Freed<T> {
    fn drop(&mut self) {
        // SAFETY: Windows made it to be freed this way, and this is its only owner. Freeing
        // nothing does nothing.
        unsafe { LocalFree(Some(HLOCAL(self.0.cast()))) };
    }
}
