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
    List,
    Play,
    Posters,
    Search,
}

impl Icon {
    pub fn path(self) -> &'static str {
        match self {
            Self::ArrowDown => "arrow-down",
            Self::ArrowUp => "arrow-up",
            Self::Back => "back",
            Self::Check => "check",
            Self::Down => "down",
            Self::List => "list",
            Self::Play => "play",
            Self::Posters => "posters",
            Self::Search => "search",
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
            "list" => include_bytes!("../icons/list.svg"),
            "play" => include_bytes!("../icons/play.svg"),
            "posters" => include_bytes!("../icons/posters.svg"),
            "search" => include_bytes!("../icons/search.svg"),
            _ => return Ok(None),
        };
        Ok(Some(Cow::Borrowed(file)))
    }

    fn list(&self, _: &str) -> Result<Vec<SharedString>> {
        Ok(Vec::new())
    }
}
