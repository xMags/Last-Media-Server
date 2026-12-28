//! What only the owner of a server may ask of it, and what a person may do with their own
//! account.

mod answers;

pub use answers::*;

use crate::{
    Client, Error, LibraryKind, UnnamedFile,
    client::{Method, check_id, percent_encoded, read_json},
};
use serde_json::{Value, json};

/// The libraries a person sees.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Access {
    All,
    Only(Vec<String>),
}

/// One change of an add-on. Each is saved on its own.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ServiceChange {
    Name(String),
    Enabled(bool),
    HideCatalogs(bool),
    Relayed(bool),
    Address(String),
    Key(String),
    /// Empty goes back to the add-on's own.
    Logo(String),
}

/// One change of the settings. Each is saved on its own.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SettingChange {
    ServerName(String),
    WatchFolders(bool),
    RescanHours(u32),
    MusicCountry(String),
    BehindProxy(bool),
}

impl Client {
    pub fn overview(&self) -> Result<Overview, Error> {
        read_json(self.get("/api/overview", None)?)
    }

    pub fn libraries(&self) -> Result<Vec<LibraryDetails>, Error> {
        read_json(self.get("/api/libraries", None)?)
    }

    /// Adds a library and starts looking through its folders.
    pub fn add_library(
        &self,
        name: &str,
        kind: LibraryKind,
        folders: &[String],
    ) -> Result<LibraryDetails, Error> {
        let body = json!({ "name": name, "kind": kind.key(), "folders": folders });
        read_json(self.post("/api/libraries", body)?)
    }

    /// `kind` and `folders` only when they changed: the server looks through the files again
    /// then, and a name can be changed while a drive is away.
    pub fn change_library(
        &self,
        id: &str,
        name: &str,
        kind: Option<LibraryKind>,
        folders: Option<&[String]>,
    ) -> Result<LibraryDetails, Error> {
        check_id(id)?;
        let mut body = json!({ "name": name });
        if let Some(kind) = kind {
            body["kind"] = json!(kind.key());
        }
        if let Some(folders) = folders {
            body["folders"] = json!(folders);
        }
        read_json(self.change(Method::Patch, &format!("/api/libraries/{id}"), body)?)
    }

    /// The files themselves stay where they are.
    pub fn remove_library(&self, id: &str) -> Result<(), Error> {
        self.delete_one("libraries", id)
    }

    pub fn scan_library(&self, id: &str) -> Result<(), Error> {
        check_id(id)?;
        let path = format!("/api/libraries/{id}/scan");
        self.post(&path, json!({})).map(drop)
    }

    pub fn stop_scan(&self, id: &str) -> Result<(), Error> {
        check_id(id)?;
        self.delete(&format!("/api/libraries/{id}/scan")).map(drop)
    }

    /// The folders in one of the server's folders, or where the server starts.
    pub fn browse(&self, folder: Option<&str>) -> Result<FolderPage, Error> {
        let path = match folder.filter(|folder| !folder.is_empty()) {
            Some(folder) => format!("/api/browse?path={}", percent_encoded(folder.bytes())),
            None => "/api/browse".to_owned(),
        };
        read_json(self.get(&path, None)?)
    }

    pub fn ignored_files(&self) -> Result<Vec<UnnamedFile>, Error> {
        read_json(self.get("/api/attention?status=ignored", None)?)
    }

    /// Takes a file that was ignored back into the library.
    pub fn restore_file(&self, id: &str) -> Result<(), Error> {
        self.change_file(id, "unignore", json!({}))
    }

    pub fn people(&self) -> Result<Vec<Person>, Error> {
        read_json(self.get("/api/users", None)?)
    }

    pub fn add_person(&self, name: &str, access: &Access) -> Result<Person, Error> {
        let mut body = access_body(access);
        body["name"] = name.into();
        read_json(self.post("/api/users", body)?)
    }

    pub fn change_access(&self, id: &str, access: &Access) -> Result<Person, Error> {
        check_id(id)?;
        let path = format!("/api/users/{id}");
        read_json(self.change(Method::Patch, &path, access_body(access))?)
    }

    pub fn rename_person(&self, id: &str, name: &str) -> Result<Person, Error> {
        check_id(id)?;
        let path = format!("/api/users/{id}");
        read_json(self.change(Method::Patch, &path, json!({ "name": name }))?)
    }

    pub fn remove_person(&self, id: &str) -> Result<(), Error> {
        self.delete_one("users", id)
    }

    /// A new link with which a person sets their password. Older links of theirs stop working.
    pub fn invite(&self, id: &str) -> Result<Invite, Error> {
        check_id(id)?;
        read_json(self.post(&format!("/api/users/{id}/invite"), json!({}))?)
    }

    pub fn cancel_invite(&self, id: &str) -> Result<(), Error> {
        check_id(id)?;
        self.delete(&format!("/api/users/{id}/invite")).map(drop)
    }

    pub fn connected_apps(&self) -> Result<Vec<ConnectedApp>, Error> {
        read_json(self.get("/api/keys", None)?)
    }

    /// A key with which one of the owner's people connects an app by hand.
    pub fn make_key(&self, person: &str, label: &str, app: KeyApp) -> Result<NewKey, Error> {
        let body = json!({ "userId": person, "label": label, "app": app.key() });
        read_json(self.post("/api/keys", body)?)
    }

    pub fn disconnect_app(&self, id: &str) -> Result<(), Error> {
        self.delete_one("keys", id)
    }

    /// The signed-in person's own apps, for anyone.
    pub fn my_account(&self) -> Result<MyAccount, Error> {
        read_json(self.get("/api/me", None)?)
    }

    pub fn make_my_key(&self, label: &str, app: KeyApp) -> Result<NewKey, Error> {
        let body = json!({ "label": label, "app": app.key() });
        read_json(self.post("/api/me/keys", body)?)
    }

    pub fn disconnect_my_app(&self, id: &str) -> Result<(), Error> {
        self.delete_one("me/keys", id)
    }

    pub fn change_password(&self, current: &str, next: &str) -> Result<(), Error> {
        let body = json!({ "current": current, "next": next });
        self.post("/api/auth/password", body).map(drop)
    }

    pub fn services(&self) -> Result<Vec<Service>, Error> {
        read_json(self.get("/api/links", None)?)
    }

    pub fn service(&self, id: &str) -> Result<ServicePage, Error> {
        check_id(id)?;
        read_json(self.get(&format!("/api/links/{id}"), None)?)
    }

    /// The server finds out by itself what kind of service is at `address`.
    pub fn add_service(&self, address: &str, key: Option<&str>) -> Result<Service, Error> {
        let mut body = json!({ "url": address });
        if let Some(key) = key {
            body["token"] = key.into();
        }
        read_json(self.post("/api/links", body)?)
    }

    pub fn change_service(&self, id: &str, change: ServiceChange) -> Result<Service, Error> {
        check_id(id)?;
        let body = match change {
            ServiceChange::Name(name) => json!({ "name": name }),
            ServiceChange::Enabled(is_on) => json!({ "enabled": is_on }),
            ServiceChange::HideCatalogs(is_on) => json!({ "hideCatalogs": is_on }),
            ServiceChange::Relayed(is_on) => json!({ "relayed": is_on }),
            ServiceChange::Address(address) => json!({ "url": address }),
            ServiceChange::Key(key) => json!({ "token": key }),
            ServiceChange::Logo(address) => json!({ "logo": address }),
        };
        read_json(self.change(Method::Patch, &format!("/api/links/{id}"), body)?)
    }

    /// `ids` are all services of one kind, in their new order.
    pub fn order_services(&self, ids: &[String]) -> Result<Vec<Service>, Error> {
        read_json(self.change(Method::Put, "/api/links/order", json!({ "ids": ids }))?)
    }

    /// Asks the service again whether it answers.
    pub fn check_service(&self, id: &str) -> Result<Service, Error> {
        check_id(id)?;
        read_json(self.post(&format!("/api/links/{id}/test"), json!({}))?)
    }

    pub fn remove_service(&self, id: &str) -> Result<(), Error> {
        self.delete_one("links", id)
    }

    pub fn outside(&self) -> Result<Outside, Error> {
        read_json(self.get("/api/outside", None)?)
    }

    pub fn choose_way_in(&self, way: WayIn) -> Result<Outside, Error> {
        let body = json!({ "mode": way.key() });
        read_json(self.change(Method::Put, "/api/outside/mode", body)?)
    }

    /// `pasted` is the tunnel's token, or the whole command it comes in.
    pub fn save_tunnel(&self, pasted: &str) -> Result<Outside, Error> {
        let body = json!({ "token": pasted });
        read_json(self.change(Method::Put, "/api/outside/tunnel", body)?)
    }

    pub fn remove_tunnel(&self) -> Result<Outside, Error> {
        read_json(self.delete("/api/outside/tunnel")?)
    }

    /// Whether `address` reaches this very server. If so it becomes the server's own.
    pub fn check_outside(&self, address: &str) -> Result<OutsideCheck, Error> {
        read_json(self.post("/api/outside/check", json!({ "address": address }))?)
    }

    pub fn forget_outside(&self) -> Result<Outside, Error> {
        read_json(self.delete("/api/outside/address")?)
    }

    pub fn settings(&self) -> Result<Settings, Error> {
        read_json(self.get("/api/settings", None)?)
    }

    pub fn change_setting(&self, change: SettingChange) -> Result<Settings, Error> {
        let body = match change {
            SettingChange::ServerName(name) => json!({ "serverName": name }),
            SettingChange::WatchFolders(is_on) => json!({ "watchFolders": is_on }),
            SettingChange::RescanHours(hours) => json!({ "rescanHours": hours }),
            SettingChange::MusicCountry(code) => json!({ "musicCountry": code }),
            SettingChange::BehindProxy(is_on) => json!({ "behindProxy": is_on }),
        };
        read_json(self.change(Method::Patch, "/api/settings", body)?)
    }

    pub fn save_tmdb_key(&self, key: &str) -> Result<Settings, Error> {
        let body = json!({ "key": key });
        read_json(self.change(Method::Put, "/api/settings/tmdb-key", body)?)
    }

    pub fn remove_tmdb_key(&self) -> Result<Settings, Error> {
        read_json(self.delete("/api/settings/tmdb-key")?)
    }

    fn delete_one(&self, kind: &str, id: &str) -> Result<(), Error> {
        check_id(id)?;
        self.delete(&format!("/api/{kind}/{id}")).map(drop)
    }
}

fn access_body(access: &Access) -> Value {
    match access {
        Access::All => json!({ "allLibraries": true, "libraryIds": [] }),
        Access::Only(ids) => json!({ "allLibraries": false, "libraryIds": ids }),
    }
}
