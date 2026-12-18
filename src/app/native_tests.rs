use super::{
    events::{ACTION, STOP},
    window::with_window,
};
use crate::{
    avatar::{
        art::Art,
        lounge,
        motion::{pose, Pose},
    },
    platform::tray,
};
use std::mem;
use windows_sys::Win32::{System::Power::*, UI::WindowsAndMessaging::*};

#[test]
fn click_on_the_window_releases_power_and_stops_animation() {
    unsafe {
        with_window(|app| {
            app.set_active(true)?;
            assert!(app.animation.active());
            // Exercise the native window procedure, its posted command and the same
            // action handler used by the production message loop.
            SendMessageW(app.hwnd, WM_LBUTTONDOWN, 0, 0);
            let mut msg: MSG = mem::zeroed();
            assert_ne!(
                PeekMessageW(&mut msg, app.hwnd, ACTION, ACTION, PM_REMOVE),
                0
            );
            assert_eq!(msg.wParam, STOP);
            app.action(msg.wParam as i32)?;
            assert!(!app.animation.active());
            // Un temporizador que ya estaba en la cola no debe reactivar el avatar.
            app.animation.tick()?;
            app.action(STOP as i32)?;
            assert!(!app.animation.active());
            assert_eq!(IsWindowVisible(app.hwnd), 0);
            app.action(tray::TOGGLE)?;
            assert!(app.animation.active());
            app.set_active(false)
        })
        .expect("create the desktop window and toggle Beca");
    }
}

#[test]
fn embedded_frames_and_power_request_work_on_windows() {
    let art = Art::load(96).expect("load embedded DIB frames");
    for index in 0..9 {
        let frame = art.frame(Pose::Greeting(index));
        assert!(frame.size.cx > 0 && frame.size.cy > 0);
    }
    for state in [
        Pose::Lounge(0),
        Pose::Lounge(lounge::FRAMES - 1),
        pose(3200),
    ] {
        let size = art.frame(state).size;
        assert!(size.cx > 0 && size.cy > 0);
    }
    unsafe {
        assert_ne!(
            SetThreadExecutionState(ES_CONTINUOUS | ES_SYSTEM_REQUIRED),
            0
        );
        assert_ne!(SetThreadExecutionState(ES_CONTINUOUS), 0);
    }
}
