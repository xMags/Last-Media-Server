//! Runs the server on this PC without Docker.
//!
//! The app starts itself a second time as the host: a process without a window that keeps the
//! server running and shows an icon beside the clock. So the server goes on when the app's
//! window is closed. The app and the host find each other through [`LocalServer`].

mod backup;
mod home_ip;
mod local_server;
mod place;
mod port;
mod program;
mod signal;
mod startup;
mod supervisor;
mod tray;

pub use home_ip::home_ip;
pub use local_server::{LocalServer, StartProblem};
pub use tray::is_app_open;

/// Starts the app as the host instead of opening its window.
pub const HOST_ARGUMENT: &str = "--host";
/// Tells the host that Windows started it and not the app.
pub const SIGN_IN_ARGUMENT: &str = "--at-sign-in";
pub const PROFILE_ARGUMENT: &str = "--profile";

/// The title of the app's window, which the host finds it by.
pub fn window_title(profile: Option<&str>) -> String {
    match profile {
        Some(profile) => format!("Last Media Server ({profile})"),
        None => "Last Media Server".to_owned(),
    }
}
