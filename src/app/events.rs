//! Convierte los mensajes nativos en eventos para el hilo principal.
use crate::platform::tray;
use std::sync::atomic::{AtomicU32, Ordering};
use windows_sys::Win32::{Foundation::*, UI::WindowsAndMessaging::*};
pub(super) static TASKBAR_CREATED: AtomicU32 = AtomicU32::new(0);
pub(super) const REREGISTER: usize = 12;
pub(super) const ACTION: u32 = WM_APP + 2;
pub(super) const STOP: usize = 10;
pub(super) const MENU: usize = 11;
pub(super) const TICK: usize = 1;
pub(super) const CHECK: usize = 2;
pub(super) const POLL: usize = 3;

// The window procedure only posts requests. Native calls can re-enter it
// without borrowing or mutating the owning App.
pub(super) unsafe extern "system" fn window_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    let action = match msg {
        m if m != 0 && m == TASKBAR_CREATED.load(Ordering::Relaxed) => REREGISTER,
        WM_MOUSEACTIVATE => return MA_NOACTIVATE as isize,
        WM_LBUTTONDOWN => STOP,
        WM_CLOSE => tray::EXIT as usize,
        WM_DESTROY => {
            PostQuitMessage(0);
            return 0;
        }
        tray::CALLBACK => match lparam as u32 {
            WM_LBUTTONUP => tray::TOGGLE as usize,
            WM_RBUTTONUP | WM_CONTEXTMENU => MENU,
            _ => return 0,
        },
        _ => return DefWindowProcW(hwnd, msg, wparam, lparam),
    };
    PostMessageW(hwnd, ACTION, action, 0);
    0
}
