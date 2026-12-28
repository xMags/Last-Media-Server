//! Halo and Last Music Player, which do the playing. Windows starts them by their links.

use anyhow::{Result, ensure};
use lms_library::{album_link, episode_link, film_link};
use windows::{
    Win32::{
        System::Registry::{HKEY_CLASSES_ROOT, RRF_RT_REG_SZ, RegGetValueW},
        UI::{Shell::ShellExecuteW, WindowsAndMessaging::SW_SHOWNORMAL},
    },
    core::{HSTRING, PCWSTR},
};

/// Something to be started in one of the players.
#[derive(Clone, Debug, PartialEq)]
pub enum PlayRequest {
    Film {
        play_id: String,
        file_id: Option<String>,
    },
    Episode {
        play_id: String,
        file_id: Option<String>,
    },
    Album {
        id: String,
        track_id: Option<String>,
    },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Player {
    Halo,
    LastMusicPlayer,
}

impl Player {
    pub fn name(self) -> &'static str {
        match self {
            Self::Halo => "Halo",
            Self::LastMusicPlayer => "Last Music Player",
        }
    }

    fn scheme(self) -> &'static str {
        match self {
            Self::Halo => "halo",
            Self::LastMusicPlayer => "lastmusicplayer",
        }
    }

    /// Whether a version that opens links is installed.
    fn is_installed(self) -> bool {
        let command = HSTRING::from(format!("{}\\shell\\open\\command", self.scheme()));
        // SAFETY: the key name outlives the call, and no value is asked for.
        let found = unsafe {
            RegGetValueW(
                HKEY_CLASSES_ROOT,
                &command,
                PCWSTR::null(),
                RRF_RT_REG_SZ,
                None,
                None,
                None,
            )
        };
        found.is_ok()
    }
}

impl PlayRequest {
    pub fn player(&self) -> Player {
        match self {
            Self::Film { .. } | Self::Episode { .. } => Player::Halo,
            Self::Album { .. } => Player::LastMusicPlayer,
        }
    }

    /// Hands the request to its player. Starting a program can take a moment, so this must
    /// not run on the window's own thread.
    pub fn start(&self) -> Result<()> {
        let player = self.player();
        // Windows would offer to look for an app in its store.
        ensure!(player.is_installed(), "{} is missing", player.name());

        let link = HSTRING::from(self.link());
        // SAFETY: the link outlives the call; everything else is left out.
        let started = unsafe {
            ShellExecuteW(
                None,
                PCWSTR::null(),
                &link,
                PCWSTR::null(),
                PCWSTR::null(),
                SW_SHOWNORMAL,
            )
        };
        // By its own rules, anything up to 32 is an error.
        ensure!(
            started.0 as usize > 32,
            "{} didn't start: {started:?}",
            player.name()
        );
        Ok(())
    }

    fn link(&self) -> String {
        match self {
            Self::Film { play_id, file_id } => film_link(play_id, file_id.as_deref()),
            Self::Episode { play_id, file_id } => episode_link(play_id, file_id.as_deref()),
            Self::Album { id, track_id } => album_link(id, track_id.as_deref()),
        }
    }
}
