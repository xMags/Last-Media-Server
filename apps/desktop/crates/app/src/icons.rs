use anyhow::Result;
use gpui_kit::{AssetSource, SharedString};
use std::borrow::Cow;

/// The line icons, built into the program.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Icon {
    ArrowDown,
    ArrowUp,
    Back,
    Check,
    Down,
    Edit,
    Folder,
    Grip,
    Key,
    List,
    Play,
    Posters,
    Refresh,
    Search,
    Stop,
    Trash,
}

impl Icon {
    pub fn path(self) -> &'static str {
        match self {
            Self::ArrowDown => "arrow-down",
            Self::ArrowUp => "arrow-up",
            Self::Back => "back",
            Self::Check => "check",
            Self::Down => "down",
            Self::Edit => "edit",
            Self::Folder => "folder",
            Self::Grip => "grip",
            Self::Key => "key",
            Self::List => "list",
            Self::Play => "play",
            Self::Posters => "posters",
            Self::Refresh => "refresh",
            Self::Search => "search",
            Self::Stop => "stop",
            Self::Trash => "trash",
        }
    }
}

pub struct IconFiles;

impl AssetSource for IconFiles {
    fn load(&self, path: &str) -> Result<Option<Cow<'static, [u8]>>> {
        let file: &'static [u8] = match path {
            "arrow-down" => include_bytes!("../icons/arrow-down.svg"),
            "arrow-up" => include_bytes!("../icons/arrow-up.svg"),
            "back" => include_bytes!("../icons/back.svg"),
            "check" => include_bytes!("../icons/check.svg"),
            "down" => include_bytes!("../icons/down.svg"),
            "edit" => include_bytes!("../icons/edit.svg"),
            "grip" => include_bytes!("../icons/grip.svg"),
            "key" => include_bytes!("../icons/key.svg"),
            "folder" => include_bytes!("../icons/folder.svg"),
            "list" => include_bytes!("../icons/list.svg"),
            "play" => include_bytes!("../icons/play.svg"),
            "posters" => include_bytes!("../icons/posters.svg"),
            "refresh" => include_bytes!("../icons/refresh.svg"),
            "search" => include_bytes!("../icons/search.svg"),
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
