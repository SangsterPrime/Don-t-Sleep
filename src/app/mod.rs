//! Coordina el ciclo de vida, el estado de energía y las acciones del menú.
mod animation;
mod events;
mod notifications;
mod window;

#[cfg(test)]
mod native_tests;

use self::{events::*, window::with_window};
use crate::{
    avatar::{
        art::Art,
        lounge,
        motion::{self, Pose},
    },
    platform::{
        desktop::{Desktop, Places},
        startup, tray,
    },
    settings::Mode,
    updates,
};
use std::{env, io, mem, ptr, sync::atomic::Ordering, time::Instant};
use windows_sys::{
    w,
    Win32::{
        Foundation::{HWND, RECT},
        System::Power::*,
        UI::WindowsAndMessaging::*,
    },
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
    lounge: Option<lounge::Lounge>,
    updates: updates::Updates,
    hwnd: HWND,
    art: Art,
    tray: tray::Tray,
    desktop: Desktop,
    dpi: i32,
    mode: Mode,
    since: Option<Instant>,
    places: Option<Places>,
    last_scan: Option<Instant>,
    last_shell_check: Option<Instant>,
    hidden: bool,
    on_desktop: bool,
    visible: bool,
    last: Option<(Pose, i32, i32)>,
    walker: motion::Walker,
    tick_ms: u32,
    area: RECT,
}

impl App {
    unsafe fn new(hwnd: HWND, art: Art, dpi: i32) -> Result<Self, String> {
        Ok(Self {
            lounge: None,
            updates: updates::Updates::default(),
            hwnd,
            art,
            tray: tray::Tray::new(hwnd)?,
            desktop: Desktop::new(),
            dpi,
            mode: Mode::load(),
            since: None,
            places: None,
            last_scan: None,
            last_shell_check: None,
            hidden: false,
            on_desktop: false,
            visible: false,
            last: None,
            walker: motion::Walker::default(),
            tick_ms: 0,
            area: mem::zeroed(),
        })
    }
    unsafe fn set_active(&mut self, active: bool) -> Result<(), String> {
        if active == self.since.is_some() {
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
            self.since = Some(Instant::now());
            self.lounge = None;
            self.last_shell_check = None;
            self.last_scan = None;
            self.places = None;
            self.walker = motion::Walker::default();
            self.last = None;
            self.tick_ms = 0;
            self.tick()?;
        } else {
            self.since = None;
            KillTimer(self.hwnd, TICK);
            ShowWindow(self.hwnd, SW_HIDE);
            self.visible = false;
        }
        self.tray.status(active);
        Ok(())
    }

    unsafe fn action(&mut self, id: i32) -> Result<bool, String> {
        let active = self.since.is_some();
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
                self.mode = match id {
                    tray::AUTO => Mode::Auto,
                    tray::ROAM => Mode::Roam,
                    _ => Mode::Lounge,
                };
                self.last_scan = None;
                if let Err(e) = self.mode.save() {
                    error_message(&format!("El modo se aplicó, pero no se pudo guardar: {e}"));
                }
                self.tick()?;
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
                    TICK => self.tick()?,
                    CHECK => self.begin_update(false),
                    POLL => self.finish_update(),
                    _ => (),
                }
            } else if msg.hwnd == self.hwnd && msg.message == ACTION {
                let active = self.since.is_some();
                let id = if msg.wParam == MENU {
                    let startup = startup::enabled().unwrap_or(false);
                    let selected = self.tray.menu(
                        active,
                        self.mode,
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
            if self.since.is_some() {
                SetThreadExecutionState(ES_CONTINUOUS);
            }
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
