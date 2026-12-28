use anyhow::Result;
use gpui_kit::{AssetSource, SharedString};
use std::borrow::Cow;

/// The line icons and the logo in one colour, built into the program.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Icon {
    AddOns,
    AppWindow,
    ArrowDown,
    ArrowUp,
    Back,
    Charts,
    Check,
    Clock,
    Down,
    Edit,
    Folder,
    Globe,
    Grip,
    Home,
    Info,
    Key,
    Libraries,
    List,
    Lock,
    Log,
    Logo,
    Moon,
    NewFiles,
    People,
    Person,
    Picture,
    Play,
    Plug,
    Posters,
    Power,
    Refresh,
    Search,
    Server,
    Settings,
    Shield,
    Stop,
    Tag,
    Trash,
}

impl Icon {
    pub fn path(self) -> &'static str {
        match self {
            Self::AddOns => "add-ons",
            Self::AppWindow => "app-window",
            Self::ArrowDown => "arrow-down",
            Self::ArrowUp => "arrow-up",
            Self::Back => "back",
            Self::Charts => "charts",
            Self::Check => "check",
            Self::Clock => "clock",
            Self::Down => "down",
            Self::Edit => "edit",
            Self::Folder => "folder",
            Self::Globe => "globe",
            Self::Grip => "grip",
            Self::Home => "home",
            Self::Info => "info",
            Self::Key => "key",
            Self::Libraries => "libraries",
            Self::List => "list",
            Self::Lock => "lock",
            Self::Log => "log",
            Self::Logo => "logo",
            Self::Moon => "moon",
            Self::NewFiles => "new-files",
            Self::People => "people",
            Self::Person => "person",
            Self::Picture => "picture",
            Self::Play => "play",
            Self::Plug => "plug",
            Self::Posters => "posters",
            Self::Power => "power",
            Self::Refresh => "refresh",
            Self::Search => "search",
            Self::Server => "server",
            Self::Settings => "settings",
            Self::Shield => "shield",
            Self::Stop => "stop",
            Self::Tag => "tag",
            Self::Trash => "trash",
        }
    }
}

pub struct IconFiles;

impl AssetSource for IconFiles {
    fn load(&self, path: &str) -> Result<Option<Cow<'static, [u8]>>> {
        let file: &'static [u8] = match path {
            "add-ons" => include_bytes!("../icons/add-ons.svg"),
            "app-window" => include_bytes!("../icons/app-window.svg"),
            "arrow-down" => include_bytes!("../icons/arrow-down.svg"),
            "arrow-up" => include_bytes!("../icons/arrow-up.svg"),
            "back" => include_bytes!("../icons/back.svg"),
            "charts" => include_bytes!("../icons/charts.svg"),
            "check" => include_bytes!("../icons/check.svg"),
            "clock" => include_bytes!("../icons/clock.svg"),
            "down" => include_bytes!("../icons/down.svg"),
            "edit" => include_bytes!("../icons/edit.svg"),
            "folder" => include_bytes!("../icons/folder.svg"),
            "globe" => include_bytes!("../icons/globe.svg"),
            "grip" => include_bytes!("../icons/grip.svg"),
            "home" => include_bytes!("../icons/home.svg"),
            "info" => include_bytes!("../icons/info.svg"),
            "key" => include_bytes!("../icons/key.svg"),
            "libraries" => include_bytes!("../icons/libraries.svg"),
            "list" => include_bytes!("../icons/list.svg"),
            "lock" => include_bytes!("../icons/lock.svg"),
            "log" => include_bytes!("../icons/log.svg"),
            "logo" => include_bytes!("../icons/logo.svg"),
            "moon" => include_bytes!("../icons/moon.svg"),
            "new-files" => include_bytes!("../icons/new-files.svg"),
            "people" => include_bytes!("../icons/people.svg"),
            "person" => include_bytes!("../icons/person.svg"),
            "picture" => include_bytes!("../icons/picture.svg"),
            "play" => include_bytes!("../icons/play.svg"),
            "plug" => include_bytes!("../icons/plug.svg"),
            "posters" => include_bytes!("../icons/posters.svg"),
            "power" => include_bytes!("../icons/power.svg"),
            "refresh" => include_bytes!("../icons/refresh.svg"),
            "search" => include_bytes!("../icons/search.svg"),
            "server" => include_bytes!("../icons/server.svg"),
            "settings" => include_bytes!("../icons/settings.svg"),
            "shield" => include_bytes!("../icons/shield.svg"),
            "stop" => include_bytes!("../icons/stop.svg"),
            "tag" => include_bytes!("../icons/tag.svg"),
            "trash" => include_bytes!("../icons/trash.svg"),
            _ => return Ok(None),
        };
        Ok(Some(Cow::Borrowed(file)))
    }

    fn list(&self, _: &str) -> Result<Vec<SharedString>> {
        Ok(Vec::new())
    }
}
