//! Coordina el ciclo de vida, el estado de energía y las acciones del menú.
mod animation;
mod events;
mod notifications;
mod window;

#[cfg(test)]
mod native_tests;

use self::{events::*, window::with_window};
use crate::{
    avatar::art::Art,
    platform::{startup, tray},
    settings::Mode,
    updates,
};
use std::{env, io, mem, ptr, sync::atomic::Ordering};
use windows_sys::{
    w,
    Win32::{Foundation::HWND, System::Power::*, UI::WindowsAndMessaging::*},
};

fn error_message(text: &str) {
    let msg: Vec<u16> = text.encode_utf16().chain(Some(0)).collect();
    unsafe {
        MessageBoxW(
            ptr::null_mut(),
            msg.as_ptr(),
            w!("Beca · Don’t Sleep"),
            MB_OK | MB_ICONERROR,
        );
    }
}

struct App {
    hwnd: HWND,
    tray: tray::Tray,
    updates: updates::Updates,
    animation: animation::Animation,
}

impl App {
    unsafe fn new(hwnd: HWND, art: Art, dpi: i32) -> Result<Self, String> {
        Ok(Self {
            hwnd,
            tray: tray::Tray::new(hwnd)?,
            updates: updates::Updates::default(),
            animation: animation::Animation::new(hwnd, art, dpi),
        })
    }

    unsafe fn set_active(&mut self, active: bool) -> Result<(), String> {
        if active == self.animation.active() {
            return Ok(());
        }
        let flags = if active {
            ES_CONTINUOUS | ES_SYSTEM_REQUIRED
        } else {
            ES_CONTINUOUS
        };
        if SetThreadExecutionState(flags) == 0 {
            return Err("Windows rechazó la solicitud de energía.".into());
        }
        if active {
            self.animation.start()?;
        } else {
            self.animation.stop();
        }
        self.tray.status(active);
        Ok(())
    }

    unsafe fn action(&mut self, id: i32) -> Result<bool, String> {
        let active = self.animation.active();
        match id {
            x if x == REREGISTER as i32 => {
                self.tray.register();
                self.tray.status(active);
            }
            tray::EXIT => return Ok(false),
            tray::CHECK_UPDATE => self.begin_update(true),
            tray::TOGGLE => self.set_active(!active)?,
            x if x == STOP as i32 => self.set_active(false)?,
            tray::AUTO | tray::ROAM | tray::LOUNGE => {
                let mode = match id {
                    tray::AUTO => Mode::Auto,
                    tray::ROAM => Mode::Roam,
                    _ => Mode::Lounge,
                };
                self.animation.set_mode(mode);
                if let Err(e) = mode.save() {
                    error_message(&format!("El modo se aplicó, pero no se pudo guardar: {e}"));
                }
                self.animation.tick()?;
            }
            _ => (),
        }
        Ok(true)
    }

    unsafe fn run(&mut self) -> Result<(), String> {
        if env::args_os().any(|arg| arg == "--paused") {
            self.tray.status(false);
        } else {
            self.set_active(true)?;
        }
        self.begin_update(false);
        SetTimer(self.hwnd, CHECK, 24 * 60 * 60 * 1000, None);
        TASKBAR_CREATED.store(
            RegisterWindowMessageW(w!("TaskbarCreated")),
            Ordering::Relaxed,
        );
        let mut msg: MSG = mem::zeroed();
        loop {
            let ret = GetMessageW(&mut msg, ptr::null_mut(), 0, 0);
            if ret < 0 {
                return Err(io::Error::last_os_error().to_string());
            }
            if ret == 0 {
                break;
            }
            if msg.hwnd == self.hwnd && msg.message == WM_TIMER {
                match msg.wParam {
                    TICK => self.animation.tick()?,
                    CHECK => self.begin_update(false),
                    POLL => self.finish_update(),
                    _ => (),
                }
            } else if msg.hwnd == self.hwnd && msg.message == ACTION {
                let active = self.animation.active();
                let id = if msg.wParam == MENU {
                    let startup = startup::enabled().unwrap_or(false);
                    let selected = self.tray.menu(
                        active,
                        self.animation.mode(),
                        startup,
                        &self.updates.label(),
                        self.updates.busy(),
                    );
                    if selected == tray::STARTUP {
                        if let Err(e) = startup::set_enabled(!startup) {
                            error_message(&format!(
                                "No se pudo cambiar el inicio con Windows. {e}"
                            ));
                        }
                        continue;
                    }
                    selected
                } else {
                    msg.wParam as i32
                };
                if !self.action(id)? {
                    break;
                }
            } else {
                TranslateMessage(&msg);
                DispatchMessageW(&msg);
            }
        }
        self.set_active(false)
    }
}

impl Drop for App {
    fn drop(&mut self) {
        unsafe {
            if self.animation.active() {
                SetThreadExecutionState(ES_CONTINUOUS);
            }
            KillTimer(self.hwnd, CHECK);
            KillTimer(self.hwnd, POLL);
            KillTimer(self.hwnd, TICK);
        }
    }
}

pub(crate) fn run() {
    use windows::Win32::System::Com::{CoInitializeEx, CoUninitialize, COINIT_APARTMENTTHREADED};
    unsafe {
        let com = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
        if com.is_err() {
            error_message("Windows no pudo iniciar la sesión de escritorio de Beca.");
            return;
        }
        let result = with_window(|app| app.run());
        CoUninitialize();
        if let Err(e) = result {
            error_message(&e);
        }
    }
}
