use crate::{
    access::{self, Access},
    app_container::AppContainer,
    place::Place,
    private_places::PrivatePlaces,
    signal::Turn,
};
use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use std::{
    fs,
    io::ErrorKind,
    path::{Path, PathBuf},
};
use windows::Win32::Foundation::ERROR_ACCESS_DENIED;

/// Why the server can't be let into a folder.
#[derive(Debug)]
pub enum FolderProblem {
    /// It belongs to someone else, or to Windows. An administrator may open it.
    NotYours,
    /// It holds things that no server should read, such as passwords.
    Private,
    /// Its disk knows no permissions, as most USB sticks, so nothing can be opened on it.
    NoPermissions,
    /// It is on another device, where Windows doesn't let a program in a box go.
    Elsewhere,
    Missing,
    Other(anyhow::Error),
}

/// What the person has allowed the server beyond its own things. The server may read this, but
/// only the app writes it.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Allowed {
    /// Open to the server for reading.
    pub folders: Vec<String>,
    /// The only tunnel that is started for the server.
    pub tunnel_id: Option<String>,
    /// Not in use any more, but away when they should have been closed.
    left_open: Vec<String>,
}

impl Allowed {
    /// Nothing is allowed when nothing can be read.
    pub fn read(place: &Place) -> Self {
        let text = fs::read(place.allowed_file()).unwrap_or_default();
        serde_json::from_slice(&text).unwrap_or_default()
    }

    pub fn has_folder(&self, folder: &str) -> bool {
        self.folders.iter().any(|open| is_same(open, folder))
    }

    fn write(&self, place: &Place) -> Result<()> {
        // Written beside it first, so that the server never reads half of it.
        let unfinished = place.allowed_file().with_extension("new");
        fs::create_dir_all(place.shared_folder())?;
        fs::write(&unfinished, serde_json::to_vec_pretty(self)?)?;
        fs::rename(unfinished, place.allowed_file())?;
        Ok(())
    }
}

/// Opens a folder to the server for reading and returns its full name. Takes seconds when it
/// holds many files.
pub fn open_folder(
    place: &Place,
    folder: &Path,
    let_in: impl FnOnce(&Place, &Path) -> Result<(), FolderProblem>,
) -> Result<String, FolderProblem> {
    let folder = full_name(folder)?;
    if PrivatePlaces::of_this_pc().touch(Path::new(&folder)) {
        return Err(FolderProblem::Private);
    }
    if !access::has_permissions(Path::new(&folder)).context("asking about a disk")? {
        return Err(FolderProblem::NoPermissions);
    }
    let_in(place, Path::new(&folder))?;
    change(place, |allowed| {
        allowed.left_open.retain(|open| !is_same(open, &folder));
        if !allowed.has_folder(&folder) {
            allowed.folders.push(folder.clone());
        }
    })?;
    Ok(folder)
}

/// Changes the folder's permissions, and nothing else.
pub fn let_in(place: &Place, folder: &Path) -> Result<(), FolderProblem> {
    let container = AppContainer::of(place)?;
    access::open_folder(folder, container.sid(), Access::Read).map_err(|error| {
        match is_refusal(&error) {
            true => FolderProblem::NotYours,
            false => FolderProblem::Other(error.into()),
        }
    })
}

/// Closes every open folder that `is_used` says no to.
pub fn close_folders(place: &Place, is_used: impl Fn(&str) -> bool) -> Result<()> {
    let container = AppContainer::of(place)?;
    change(place, |allowed| {
        let (used, unused) = allowed
            .folders
            .drain(..)
            .partition(|folder| is_used(folder));
        allowed.folders = used;
        allowed.left_open.extend(unused);
        allowed
            .left_open
            .retain(|folder| access::close_folder(Path::new(folder), container.sid()).is_err());
    })
}

/// Reaches files that were moved into an open folder since it was opened.
pub fn renew_folder(place: &Place, folder: &str) -> Result<()> {
    if !Allowed::read(place).has_folder(folder) {
        return Ok(());
    }
    let (folder, container) = (Path::new(folder), AppContainer::of(place)?);
    match access::open_folder(folder, container.sid(), Access::Read) {
        // An administrator opened it. What was moved in since may still be the person's own.
        Err(error) if is_refusal(&error) => access::open_newcomers(folder, container.sid()),
        opened => opened.context("opening a folder again"),
    }
}

fn is_refusal(error: &windows::core::Error) -> bool {
    error.code() == ERROR_ACCESS_DENIED.to_hresult()
}

pub fn allow_tunnel(place: &Place, tunnel_id: &str) -> Result<()> {
    change(place, |allowed| {
        allowed.tunnel_id = Some(tunnel_id.to_owned())
    })
}

/// The window and the host may both want to change the list.
fn change(place: &Place, change: impl FnOnce(&mut Allowed)) -> Result<()> {
    let _turn = Turn::wait_for(place, "Allowed")?;
    let before = Allowed::read(place);
    let mut allowed = before.clone();
    change(&mut allowed);
    if allowed == before {
        return Ok(());
    }
    allowed
        .write(place)
        .context("saving what the server is allowed")
}

/// The name that the server gives it too, whatever way it was reached.
fn full_name(folder: &Path) -> Result<String, FolderProblem> {
    let found = fs::canonicalize(folder).map_err(|error| match error.kind() {
        ErrorKind::NotFound => FolderProblem::Missing,
        ErrorKind::PermissionDenied => FolderProblem::NotYours,
        _ => FolderProblem::Other(error.into()),
    })?;
    let name = plain_name(found);
    if name.starts_with(r"\\") {
        return Err(FolderProblem::Elsewhere);
    }
    Ok(name)
}

/// Without the marks that Rust puts before a full name.
fn plain_name(folder: PathBuf) -> String {
    let name = folder.to_string_lossy();
    if let Some(share) = name.strip_prefix(r"\\?\UNC\") {
        return format!(r"\\{share}");
    }
    name.strip_prefix(r"\\?\").unwrap_or(&name).to_owned()
}

/// Windows doesn't tell capitals from small letters in names.
fn is_same(one: &str, other: &str) -> bool {
    one.to_lowercase() == other.to_lowercase()
}

impl From<anyhow::Error> for FolderProblem {
    fn from(error: anyhow::Error) -> Self {
        Self::Other(error)
    }
}
