use anyhow::Result;
use gpui_kit::{AssetSource, SharedString};
use std::borrow::Cow;

/// The line icons, built into the program.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Icon {
    AddOns,
    ArrowDown,
    ArrowUp,
    Back,
    Check,
    Down,
    Edit,
    Folder,
    Globe,
    Grip,
    Key,
    Libraries,
    List,
    People,
    Play,
    Posters,
    Refresh,
    Search,
    Settings,
    Stop,
    Trash,
}

impl Icon {
    pub fn path(self) -> &'static str {
        match self {
            Self::AddOns => "add-ons",
            Self::ArrowDown => "arrow-down",
            Self::ArrowUp => "arrow-up",
            Self::Back => "back",
            Self::Check => "check",
            Self::Down => "down",
            Self::Edit => "edit",
            Self::Folder => "folder",
            Self::Globe => "globe",
            Self::Grip => "grip",
            Self::Key => "key",
            Self::Libraries => "libraries",
            Self::List => "list",
            Self::People => "people",
            Self::Play => "play",
            Self::Posters => "posters",
            Self::Refresh => "refresh",
            Self::Search => "search",
            Self::Settings => "settings",
            Self::Stop => "stop",
            Self::Trash => "trash",
        }
    }
}

pub struct IconFiles;

impl AssetSource for IconFiles {
    fn load(&self, path: &str) -> Result<Option<Cow<'static, [u8]>>> {
        let file: &'static [u8] = match path {
            "add-ons" => include_bytes!("../icons/add-ons.svg"),
            "arrow-down" => include_bytes!("../icons/arrow-down.svg"),
            "arrow-up" => include_bytes!("../icons/arrow-up.svg"),
            "back" => include_bytes!("../icons/back.svg"),
            "check" => include_bytes!("../icons/check.svg"),
            "down" => include_bytes!("../icons/down.svg"),
            "edit" => include_bytes!("../icons/edit.svg"),
            "globe" => include_bytes!("../icons/globe.svg"),
            "grip" => include_bytes!("../icons/grip.svg"),
            "key" => include_bytes!("../icons/key.svg"),
            "folder" => include_bytes!("../icons/folder.svg"),
            "libraries" => include_bytes!("../icons/libraries.svg"),
            "list" => include_bytes!("../icons/list.svg"),
            "people" => include_bytes!("../icons/people.svg"),
            "play" => include_bytes!("../icons/play.svg"),
            "posters" => include_bytes!("../icons/posters.svg"),
            "refresh" => include_bytes!("../icons/refresh.svg"),
            "search" => include_bytes!("../icons/search.svg"),
            "settings" => include_bytes!("../icons/settings.svg"),
            "stop" => include_bytes!("../icons/stop.svg"),
            "trash" => include_bytes!("../icons/trash.svg"),
            _ => return Ok(None),
        };
        Ok(Some(Cow::Borrowed(file)))
    }

    fn list(&self, _: &str) -> Result<Vec<SharedString>> {
        Ok(Vec::new())
    }
}
