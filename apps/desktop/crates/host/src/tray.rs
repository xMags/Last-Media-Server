use crate::{PROFILE_ARGUMENT, window_title};
use anyhow::{Context, Result};
use std::{cell::OnceCell, env, process::Command, ptr};
use windows::{
    Win32::{
        Foundation::{HWND, LPARAM, LRESULT, POINT, WPARAM},
        System::LibraryLoader::GetModuleHandleW,
        UI::{
            HiDpi::{DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2, SetProcessDpiAwarenessContext},
            Shell::{
                NIF_ICON, NIF_MESSAGE, NIF_TIP, NIM_ADD, NIM_DELETE, NOTIFYICONDATAW,
                Shell_NotifyIconW,
            },
            WindowsAndMessaging::{
                AppendMenuW, CreatePopupMenu, CreateWindowExW, DefWindowProcW, DestroyIcon,
                DestroyMenu, DispatchMessageW, FindWindowW, GetCursorPos, GetMessageW,
                GetSystemMetrics, HICON, IMAGE_ICON, IsIconic, LR_DEFAULTCOLOR, LoadImageW,
                MF_STRING, MSG, PostMessageW, PostQuitMessage, RegisterClassW,
                RegisterWindowMessageW, SM_CXSMICON, SM_CYSMICON, SW_RESTORE, SetForegroundWindow,
                ShowWindow, TPM_NONOTIFY, TPM_RETURNCMD, TrackPopupMenu, WINDOW_EX_STYLE,
                WINDOW_STYLE, WM_APP, WM_CLOSE, WM_ENDSESSION, WM_LBUTTONUP, WM_RBUTTONUP,
                WNDCLASSW,
            },
        },
    },
    core::{HSTRING, PCWSTR, w},
};

/// The icon of the program this runs in, which holds a drawing for every size.
const PROGRAM_ICON: PCWSTR = PCWSTR(ptr::without_provenance(1));
const ICON_ID: u32 = 1;
const ICON_MESSAGE: u32 = WM_APP + 1;
const TRAY_CLASS: PCWSTR = w!("LastMediaServer.Tray");
/// What the app's interface toolkit calls its windows.
const APP_WINDOW_CLASS: PCWSTR = w!("GpuiFast::Window");
const OPEN: usize = 1;
const STOP: usize = 2;

thread_local! {
    /// What the window procedure needs, as Windows calls it without anything of ours.
    static STATE: OnceCell<State> = const { OnceCell::new() };
}

struct State {
    profile: Option<String>,
    icon: Icon,
    /// Sent to all windows when the taskbar was started anew and has lost its icons.
    taskbar_created: u32,
}

/// The icon beside the clock, with its menu. Lives on the thread that made it.
pub struct Tray {
    window: HWND,
}

/// Closes the tray from another thread.
pub struct Closer {
    window: isize,
}

impl Closer {
    pub fn close(&self) {
        close(HWND(self.window as *mut _));
    }
}

impl Tray {
    pub fn new(profile: Option<&str>) -> Result<Self> {
        // Otherwise Windows asks for a small icon and enlarges it. Without it the icon is only
        // less sharp, and it fails when the program has made this choice before.
        // SAFETY: changes a setting of this process, before it has any window.
        let _ =
            unsafe { SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2) };
        let state = State {
            profile: profile.map(str::to_owned),
            icon: Icon::new().context("making the tray icon")?,
            // SAFETY: the name is a constant.
            taskbar_created: unsafe { RegisterWindowMessageW(w!("TaskbarCreated")) },
        };
        STATE.with(|kept| kept.set(state).ok().context("a thread has one tray"))?;

        let window = create_window().context("making the window of the tray icon")?;
        show_icon(window);
        Ok(Self { window })
    }

    pub fn closer(&self) -> Closer {
        Closer {
            window: self.window.0 as isize,
        }
    }

    /// Answers clicks until the tray is closed.
    pub fn run(self) {
        let mut message = MSG::default();
        // SAFETY: `message` is written by the first call and read by the second.
        while unsafe { GetMessageW(&mut message, None, 0, 0) }.0 > 0 {
            // SAFETY: as above.
            unsafe { DispatchMessageW(&message) };
        }
        remove_icon(self.window);
    }
}

fn close(window: HWND) {
    // SAFETY: posting is allowed from any thread. It fails when the window is gone, which is
    // as good.
    let _ = unsafe { PostMessageW(Some(window), WM_CLOSE, WPARAM(0), LPARAM(0)) };
}

/// A window that is never shown. It can't be one for messages only, as those aren't told when
/// the taskbar comes back.
fn create_window() -> windows::core::Result<HWND> {
    // SAFETY: the class and its procedure live as long as the program, and all names are
    // constants.
    unsafe {
        let program = GetModuleHandleW(None)?.into();
        let class = WNDCLASSW {
            lpfnWndProc: Some(answer),
            hInstance: program,
            lpszClassName: TRAY_CLASS,
            ..Default::default()
        };
        RegisterClassW(&class);
        CreateWindowExW(
            WINDOW_EX_STYLE::default(),
            TRAY_CLASS,
            PCWSTR::null(),
            WINDOW_STYLE::default(),
            0,
            0,
            0,
            0,
            None,
            None,
            Some(program),
            None,
        )
    }
}

/// The window procedure.
extern "system" fn answer(window: HWND, message: u32, first: WPARAM, second: LPARAM) -> LRESULT {
    let is_ending = message == WM_ENDSESSION && first.0 != 0;
    match message {
        ICON_MESSAGE => match second.0 as u32 {
            WM_LBUTTONUP => open_app(),
            WM_RBUTTONUP => show_menu(window),
            _ => {}
        },
        // SAFETY: ends the loop of this very thread.
        _ if is_ending || message == WM_CLOSE => unsafe { PostQuitMessage(0) },
        _ if is_new_taskbar(message) => show_icon(window),
        // SAFETY: passes on what this procedure was given.
        _ => return unsafe { DefWindowProcW(window, message, first, second) },
    }
    LRESULT(0)
}

fn is_new_taskbar(message: u32) -> bool {
    STATE.with(|state| {
        let state = state.get();
        state.is_some_and(|state| state.taskbar_created == message)
    })
}

/// Without the icon the server still runs, and the app can stop it, so failing is no problem.
fn show_icon(window: HWND) {
    STATE.with(|state| {
        let Some(state) = state.get() else {
            return;
        };
        let mut icon = icon_data(window);
        icon.uFlags = NIF_ICON | NIF_MESSAGE | NIF_TIP;
        icon.uCallbackMessage = ICON_MESSAGE;
        icon.hIcon = state.icon.0;
        // The last place stays zero, which ends the text.
        let longest = icon.szTip.len() - 1;
        let title = window_title(state.profile.as_deref());
        for (place, letter) in icon.szTip[..longest].iter_mut().zip(title.encode_utf16()) {
            *place = letter;
        }
        // SAFETY: `icon` is complete, and its picture lives as long as the thread.
        let _ = unsafe { Shell_NotifyIconW(NIM_ADD, &icon) };
    });
}

fn remove_icon(window: HWND) {
    // SAFETY: names the icon by its window and number. It may be gone already.
    let _ = unsafe { Shell_NotifyIconW(NIM_DELETE, &icon_data(window)) };
}

fn icon_data(window: HWND) -> NOTIFYICONDATAW {
    NOTIFYICONDATAW {
        cbSize: size_of::<NOTIFYICONDATAW>() as u32,
        hWnd: window,
        uID: ICON_ID,
        ..Default::default()
    }
}

fn show_menu(window: HWND) {
    match ask_menu(window) {
        Ok(OPEN) => open_app(),
        Ok(STOP) => close(window),
        // Closed without a choice, or Windows couldn't show it: the next click tries again.
        _ => {}
    }
}

/// Shows the menu where the mouse is and returns what was picked.
fn ask_menu(window: HWND) -> windows::core::Result<usize> {
    let mut mouse = POINT::default();
    // SAFETY: the menu is made and destroyed here, and all texts are constants.
    unsafe {
        GetCursorPos(&mut mouse)?;
        let menu = CreatePopupMenu()?;
        let filled = AppendMenuW(menu, MF_STRING, OPEN, w!("Open Last Media Server"))
            .and_then(|()| AppendMenuW(menu, MF_STRING, STOP, w!("Stop the server")));
        // Otherwise the menu stays open when the person clicks elsewhere.
        let _ = SetForegroundWindow(window);
        let how = TPM_RETURNCMD | TPM_NONOTIFY;
        let picked = TrackPopupMenu(menu, how, mouse.x, mouse.y, None, window, None);
        DestroyMenu(menu)?;
        filled.map(|()| picked.0 as usize)
    }
}

/// Whether the app has its window open.
pub fn is_app_open(profile: Option<&str>) -> bool {
    app_window(profile).is_some()
}

fn app_window(profile: Option<&str>) -> Option<HWND> {
    let title = HSTRING::from(window_title(profile));
    // SAFETY: both names outlive the call.
    unsafe { FindWindowW(APP_WINDOW_CLASS, &title) }.ok()
}

/// Brings the app's window to the front, or starts the app when it has none.
fn open_app() {
    let profile = STATE.with(|state| state.get().and_then(|state| state.profile.clone()));
    match app_window(profile.as_deref()) {
        Some(window) => bring_forward(window),
        None => start_app(profile.as_deref()),
    }
}

fn bring_forward(window: HWND) {
    // SAFETY: works on a window by its handle; one that was just closed changes nothing.
    unsafe {
        if IsIconic(window).as_bool() {
            let _ = ShowWindow(window, SW_RESTORE);
        }
        let _ = SetForegroundWindow(window);
    }
}

fn start_app(profile: Option<&str>) {
    let Ok(app) = env::current_exe() else {
        return;
    };
    let mut command = Command::new(app);
    if let Some(profile) = profile {
        command.args([PROFILE_ARGUMENT, profile]);
    }
    // The person sees that nothing opened and clicks again; there is no one else to tell.
    let _ = command.spawn();
}

struct Icon(HICON);

impl Icon {
    fn new() -> windows::core::Result<Self> {
        // SAFETY: takes a copy of a picture that is part of the program.
        let icon = unsafe {
            let program = GetModuleHandleW(None)?.into();
            let (width, height) = (GetSystemMetrics(SM_CXSMICON), GetSystemMetrics(SM_CYSMICON));
            LoadImageW(
                Some(program),
                PROGRAM_ICON,
                IMAGE_ICON,
                width,
                height,
                LR_DEFAULTCOLOR,
            )?
        };
        Ok(Self(HICON(icon.0)))
    }
}

impl Drop for Icon {
    fn drop(&mut self) {
        // SAFETY: made by `new`, and this is its only owner.
        let _ = unsafe { DestroyIcon(self.0) };
    }
}
