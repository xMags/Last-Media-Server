//! Windows asks a window what is at a point, for example to show the snap menu over Maximise.
//! GPUI 0.3.0 answers for where the pointer was before, so a quick move onto a button of the
//! title bar gets the wrong answer. This one is asked first and answers for the point itself.

use super::title_bar::{BAR_HEIGHT, BUTTON_WIDTH};
use anyhow::{Result, anyhow, bail};
use gpui_kit::Window;
use raw_window_handle::{HasWindowHandle, RawWindowHandle};
use windows::Win32::{
    Foundation::{HWND, LPARAM, LRESULT, POINT, RECT, WPARAM},
    Graphics::Gdi::ScreenToClient,
    UI::{
        HiDpi::GetDpiForWindow,
        Shell::{DefSubclassProc, RemoveWindowSubclass, SetWindowSubclass},
        WindowsAndMessaging::{
            GetClientRect, HTCAPTION, HTCLIENT, HTCLOSE, HTMAXBUTTON, HTMINBUTTON, WM_NCDESTROY,
            WM_NCHITTEST,
        },
    },
};

const SUBCLASS_ID: usize = 1;
const USUAL_DPI: f32 = 96.0;

pub fn fix_caption_buttons(window: &Window) -> Result<()> {
    let handle = HasWindowHandle::window_handle(window)
        .map_err(|error| anyhow!("no window handle: {error}"))?;
    let RawWindowHandle::Win32(handle) = handle.as_raw() else {
        bail!("not a window of Windows");
    };
    let window = HWND(handle.hwnd.get() as *mut _);
    // SAFETY: the window belongs to this thread and is open. `answer` is a plain function and
    // takes itself off again when the window goes.
    unsafe { SetWindowSubclass(window, Some(answer), SUBCLASS_ID, 0) }.ok()?;
    Ok(())
}

unsafe extern "system" fn answer(
    window: HWND,
    message: u32,
    wparam: WPARAM,
    lparam: LPARAM,
    _: usize,
    _: usize,
) -> LRESULT {
    // SAFETY: Windows calls this with the window and message the subclass was set up for.
    unsafe {
        if message == WM_NCDESTROY {
            // The window is going either way.
            let _ = RemoveWindowSubclass(window, Some(answer), SUBCLASS_ID);
        }
        let usual = DefSubclassProc(window, message, wparam, lparam);
        if message != WM_NCHITTEST {
            return usual;
        }
        match place_in_window(window, lparam) {
            Some((x, y, width)) => LRESULT(correct(usual.0 as u32, x, y, width) as isize),
            None => usual,
        }
    }
}

/// The asked point and the window's width, in sizes before display scaling.
unsafe fn place_in_window(window: HWND, lparam: LPARAM) -> Option<(f32, f32, f32)> {
    let mut point = POINT {
        x: low_word(lparam.0),
        y: low_word(lparam.0 >> 16),
    };
    let mut client = RECT::default();
    // SAFETY: both only write to the values they are given.
    let scale = unsafe {
        if !ScreenToClient(window, &mut point).as_bool() {
            return None;
        }
        GetClientRect(window, &mut client).ok()?;
        GetDpiForWindow(window) as f32 / USUAL_DPI
    };
    Some((
        point.x as f32 / scale,
        point.y as f32 / scale,
        client.right as f32 / scale,
    ))
}

/// Coordinates are negative on screens left of or above the main one.
fn low_word(value: isize) -> i32 {
    i32::from(value as u16 as i16)
}

/// The right answer for a point, given GPUI's. Edges and the drag area stay as GPUI says.
fn correct(usual: u32, x: f32, y: f32, width: f32) -> u32 {
    let is_edge = !matches!(
        usual,
        HTCLIENT | HTCAPTION | HTMINBUTTON | HTMAXBUTTON | HTCLOSE
    );
    if is_edge {
        return usual;
    }
    let is_in_bar = (0.0..BAR_HEIGHT).contains(&y);
    let from_right = width - x;
    if is_in_bar && from_right > 0.0 && from_right <= 3.0 * BUTTON_WIDTH {
        return match (from_right / BUTTON_WIDTH).ceil() as u32 {
            1 => HTCLOSE,
            2 => HTMAXBUTTON,
            _ => HTMINBUTTON,
        };
    }
    if !is_in_bar || usual != HTCAPTION {
        HTCLIENT
    } else {
        usual
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use windows::Win32::UI::WindowsAndMessaging::HTTOP;

    #[test]
    fn answers_for_the_point_itself() {
        // GPUI still answers for wherever the pointer was before.
        assert_eq!(correct(HTCLIENT, 1210.0, 20.0, 1280.0), HTMAXBUTTON);
        assert_eq!(correct(HTCAPTION, 1270.0, 20.0, 1280.0), HTCLOSE);
        assert_eq!(correct(HTCLIENT, 1150.0, 20.0, 1280.0), HTMINBUTTON);
        assert_eq!(correct(HTCLOSE, 600.0, 300.0, 1280.0), HTCLIENT);
        assert_eq!(correct(HTMAXBUTTON, 100.0, 20.0, 1280.0), HTCLIENT);
    }

    #[test]
    fn leaves_edges_and_dragging_alone() {
        assert_eq!(correct(HTTOP, 1210.0, 2.0, 1280.0), HTTOP);
        assert_eq!(correct(HTCAPTION, 600.0, 20.0, 1280.0), HTCAPTION);
    }

    #[test]
    fn reads_negative_coordinates() {
        assert_eq!(low_word(0xffff), -1);
        assert_eq!(low_word(0x0001_0005 >> 16), 1);
    }
}
