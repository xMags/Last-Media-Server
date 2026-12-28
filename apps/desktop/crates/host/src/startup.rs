use crate::{HOST_ARGUMENT, SIGN_IN_ARGUMENT};
use anyhow::{Context, Result};
use std::env;
use windows::{
    Win32::{
        Foundation::ERROR_FILE_NOT_FOUND,
        System::Registry::{
            HKEY_CURRENT_USER, REG_SZ, RRF_RT_REG_SZ, RegDeleteKeyValueW, RegGetValueW,
            RegSetKeyValueW,
        },
    },
    core::{HSTRING, w},
};

/// What Windows starts when this person signs in.
const RUN_KEY: windows::core::PCWSTR = w!("Software\\Microsoft\\Windows\\CurrentVersion\\Run");
const ENTRY: windows::core::PCWSTR = w!("Last Media Server");

pub fn is_on() -> bool {
    // SAFETY: both names are constants, and no value is asked for.
    let found = unsafe {
        RegGetValueW(
            HKEY_CURRENT_USER,
            RUN_KEY,
            ENTRY,
            RRF_RT_REG_SZ,
            None,
            None,
            None,
        )
    };
    found.is_ok()
}

pub fn turn_on() -> Result<()> {
    let app = env::current_exe().context("finding the app's own file")?;
    let command = format!("\"{}\" {HOST_ARGUMENT} {SIGN_IN_ARGUMENT}", app.display());
    let command = HSTRING::from(command);
    // The size counts the closing zero, which an HSTRING always has.
    let size = (command.len() + 1) * size_of::<u16>();
    // SAFETY: the names are constants, and `command` holds `size` bytes for the whole call.
    let written = unsafe {
        RegSetKeyValueW(
            HKEY_CURRENT_USER,
            RUN_KEY,
            ENTRY,
            REG_SZ.0,
            Some(command.as_ptr().cast()),
            size as u32,
        )
    };
    written.ok().context("adding the server to the sign-in")
}

pub fn turn_off() -> Result<()> {
    // SAFETY: both names are constants.
    let removed = unsafe { RegDeleteKeyValueW(HKEY_CURRENT_USER, RUN_KEY, ENTRY) };
    if removed == ERROR_FILE_NOT_FOUND {
        return Ok(());
    }
    removed.ok().context("removing the server from the sign-in")
}
