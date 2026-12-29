use crate::{
    LET_IN_ARGUMENT, PROFILE_ARGUMENT, allowed::FolderProblem, place::Place, signal::Owned,
};
use anyhow::Context;
use std::{env, mem::size_of, path::Path};
use windows::{
    Win32::{
        Foundation::ERROR_CANCELLED,
        System::Threading::{GetExitCodeProcess, INFINITE, WaitForSingleObject},
        UI::{
            Shell::{SEE_MASK_NOCLOSEPROCESS, SHELLEXECUTEINFOW, ShellExecuteExW},
            WindowsAndMessaging::SW_HIDE,
        },
    },
    core::{HSTRING, PCWSTR, w},
};

/// Has the app itself open a folder to the server with an administrator's rights, which Windows
/// asks the person for. Waits for the answer.
pub fn let_in(place: &Place, folder: &Path) -> Result<(), FolderProblem> {
    let app = env::current_exe().context("finding the app's own file")?;
    let (app, arguments) = (HSTRING::from(app.as_os_str()), arguments(place, folder));
    let mut start = SHELLEXECUTEINFOW {
        cbSize: size_of::<SHELLEXECUTEINFOW>() as u32,
        fMask: SEE_MASK_NOCLOSEPROCESS,
        lpVerb: w!("runas"),
        lpFile: PCWSTR(app.as_ptr()),
        lpParameters: PCWSTR(arguments.as_ptr()),
        nShow: SW_HIDE.0,
        ..Default::default()
    };
    // SAFETY: the texts outlive the call, which writes the new program's handle into `start`.
    if let Err(error) = unsafe { ShellExecuteExW(&mut start) } {
        return Err(match error.code() == ERROR_CANCELLED.to_hresult() {
            true => FolderProblem::NotYours,
            false => FolderProblem::Other(error.into()),
        });
    }

    let helper = Owned::new(start.hProcess);
    let mut code = 1;
    // SAFETY: the handle is open as long as `helper`; the code is written into `code`.
    unsafe {
        WaitForSingleObject(helper.handle(), INFINITE);
        GetExitCodeProcess(helper.handle(), &mut code).context("asking how the helper ended")?;
    }
    match code {
        0 => Ok(()),
        _ => Err(FolderProblem::NotYours),
    }
}

fn arguments(place: &Place, folder: &Path) -> HSTRING {
    let mut arguments = format!("{LET_IN_ARGUMENT} {}", quoted(&folder.to_string_lossy()));
    if let Some(profile) = place.profile() {
        arguments.push_str(&format!(" {PROFILE_ARGUMENT} {profile}"));
    }
    arguments.into()
}

/// A folder's name never holds a quote itself, but that of a whole drive ends with a backslash,
/// which would take the closing quote for a part of the name.
fn quoted(folder: &str) -> String {
    let end = if folder.ends_with('\\') { "\\" } else { "" };
    format!("\"{folder}{end}\"")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hands_over_the_whole_name_of_a_folder() {
        let trial = Place::new(Path::new("app"), Some("trial"));
        assert_eq!(
            arguments(&trial, Path::new(r"D:\My Films")),
            r#"--let-server-into "D:\My Films" --profile trial"#
        );
        let main = Place::new(Path::new("app"), None);
        assert_eq!(
            arguments(&main, Path::new(r"D:\")),
            r#"--let-server-into "D:\\""#
        );
    }
}
