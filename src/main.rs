#![windows_subsystem = "windows"]
mod art;
mod desktop;
mod motion;
mod lounge;
mod tray;
mod startup;
mod http;
mod update;

use art::Art;
use desktop::{Desktop, Places};
use motion::{pose, Pose};
use std::{env, fs, io, mem, path::PathBuf, ptr, time::{Duration, Instant}};
use windows_sys::{w, Win32::{
    Foundation::*, System::{LibraryLoader::GetModuleHandleW, Power::*, Threading::CreateMutexW},
    UI::{HiDpi::GetDpiForSystem, Shell::*, WindowsAndMessaging::*},
}};

use std::sync::atomic::{AtomicU32, Ordering};
static TASKBAR_CREATED: AtomicU32 = AtomicU32::new(0);
const REREGISTER: usize = 12;
const ACTION: u32 = WM_APP + 2;
const STOP: usize = 10;
const MENU: usize = 11;
const TICK: usize = 1;
const CHECK: usize = 2;
const POLL: usize = 3;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Mode { Auto, Roam, Lounge }

impl Mode {
    fn path() -> Option<PathBuf> {
        Some(PathBuf::from(env::var_os("LOCALAPPDATA")?).join("Sangster").join("Beca").join("modo.txt"))
    }
    fn load() -> Self {
        match Self::path().and_then(|p| fs::read_to_string(p).ok()).as_deref() {
            Some("roam") => Self::Roam, Some("lounge") => Self::Lounge, _ => Self::Auto,
        }
    }
    fn save(self) -> io::Result<()> {
        if let Some(path) = Self::path() {
            fs::create_dir_all(path.parent().unwrap())?;
            let tmp = path.with_extension("tmp");
            fs::write(&tmp, match self { Self::Auto => "auto", Self::Roam => "roam", Self::Lounge => "lounge" })?;
            fs::rename(tmp, path)?;
        }
        Ok(())
    }
}

fn error_message(text: &str) {
    let msg: Vec<u16> = text.encode_utf16().chain(Some(0)).collect();
    unsafe { MessageBoxW(ptr::null_mut(), msg.as_ptr(), w!("Beca · Don’t Sleep"), MB_OK | MB_ICONERROR); }
}

// The window procedure only posts requests. Native calls can re-enter it
// without borrowing or mutating the owning App.
unsafe extern "system" fn window_proc(hwnd: HWND, msg: u32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    let action = match msg {
        m if m != 0 && m == TASKBAR_CREATED.load(Ordering::Relaxed) => REREGISTER,
        WM_MOUSEACTIVATE => return MA_NOACTIVATE as isize,
        WM_LBUTTONDOWN => STOP,
        WM_CLOSE => tray::EXIT as usize,
        WM_DESTROY => { PostQuitMessage(0); return 0; }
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

struct App {
    lounge: Option<lounge::Lounge>,
    updates: update::Updates,
    restart: Option<update::Restart>,
    hwnd: HWND, art: Art, tray: tray::Tray, desktop: Desktop, dpi: i32, mode: Mode,
    since: Option<Instant>, places: Option<Places>, last_scan: Option<Instant>,
    last_shell_check: Option<Instant>, hidden: bool, on_desktop: bool, visible: bool,
    last: Option<(Pose, i32, i32)>, roam_origin: Option<(i32, i32)>, area: RECT,
}

impl App {
    unsafe fn set_active(&mut self, active: bool) -> Result<(), String> {
        if active == self.since.is_some() { return Ok(()); }
        let flags = if active { ES_CONTINUOUS | ES_SYSTEM_REQUIRED } else { ES_CONTINUOUS };
        if SetThreadExecutionState(flags) == 0 { return Err("Windows rechazó la solicitud de energía.".into()); }
        if active {
            self.since = Some(Instant::now());
            self.lounge = None;
            self.last_shell_check = None;
            self.last_scan = None;
            self.places = None;
            self.roam_origin = None;
            self.last = None;
            if SetTimer(self.hwnd, TICK, lounge::TICK_MS, None) == 0 { return Err("Windows no pudo iniciar la animación.".into()); }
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

    unsafe fn tick(&mut self) -> Result<(), String> {
        let Some(start) = self.since else { return Ok(()); };
        let now = Instant::now();
        if self.last_shell_check.map_or(true, |t| now.duration_since(t) >= Duration::from_secs(1)) {
            self.last_shell_check = Some(now);
            let mut status = 0;
            SHQueryUserNotificationState(&mut status);
            let was_hidden = self.hidden;
            self.hidden = matches!(status, QUNS_RUNNING_D3D_FULL_SCREEN | QUNS_PRESENTATION_MODE | QUNS_BUSY | QUNS_NOT_PRESENT);
            self.on_desktop = desktop::foreground_is_desktop();
            let old_area = self.area;
            if SystemParametersInfoW(SPI_GETWORKAREA, 0, (&mut self.area as *mut RECT).cast(), 0) == 0 {
                return Err(io::Error::last_os_error().to_string());
            }
            if (old_area.left, old_area.top, old_area.right, old_area.bottom)
                != (self.area.left, self.area.top, self.area.right, self.area.bottom) {
                self.last_scan = None;
            }
            if self.hidden != was_hidden {
                let interval = if self.hidden { 1000 } else { lounge::TICK_MS };
                if SetTimer(self.hwnd, TICK, interval, None) == 0 { return Err("Windows no pudo programar la animación.".into()); }
            }
        }
        if self.hidden {
            if self.visible { ShowWindow(self.hwnd, SW_HIDE); self.visible = false; self.last = None; }
            return Ok(());
        }
        if self.mode != Mode::Lounge && self.last_scan.map_or(true, |t| now.duration_since(t) >= Duration::from_secs(20)) {
            self.desktop.refresh(); self.last_scan = Some(now);
        }
        if let Some(result) = self.desktop.latest() {
            let area = self.area;
            self.places = result.map(|mut all| {
                all.retain(|&(x, y)| x >= area.left && x < area.right && y >= area.top && y < area.bottom);
                all
            });
        }
        let ms = now.duration_since(start).as_millis() as u64;
        let mut state = pose(ms);
        let area = self.area;
        // Use only folders on the same (primary) work area as the pet.
        let points = self.places.as_deref();
        if state != Pose::Wink && (self.mode == Mode::Lounge ||
            self.mode == Mode::Auto && points.as_ref().is_some_and(|p| p.is_empty())) {
            let game = self.lounge.get_or_insert_with(|| lounge::Lounge::new(ms));
            state = Pose::Lounge(game.frame(ms));
        } else {
            self.lounge = None;
        }
        let frame = self.art.frame(state);
        let scale = |n: i32| n * self.dpi / 96;
        let left = area.left;
        let top = area.top;
        let right = (area.right - frame.size.cx).max(left);
        let bottom = (area.bottom - frame.size.cy).max(top);
        let corner = ((right - scale(18)).max(left), (bottom - scale(10)).max(top));
        let (mut x, mut y) = corner;
        if let Pose::Sprite { offset, .. } = state {
            x = (x - scale(offset)).max(left);
            if self.on_desktop {
                if let Some(points) = points.as_ref().filter(|p| !p.is_empty()) {
                    let (fx, fy) = points[(ms / 9500) as usize % points.len()];
                    let target = ((fx + scale(60)).clamp(left, right), (fy - scale(36)).clamp(top, bottom));
                    let (px, py) = self.roam_origin.unwrap_or(corner);
                    let step = scale(10).max(1);
                    x = (px + (target.0 - px).clamp(-step, step)).clamp(left, right);
                    y = (py + (target.1 - py).clamp(-step, step)).clamp(top, bottom);
                    state = if (x,y) != (px,py) {
                        Pose::Sprite { row: if x < px {1} else {2}, column: ((ms / 160) % 8) as usize, offset: 0 }
                    } else if (ms / 1500) % 5 == 4 {
                        Pose::Sprite { row: 3, column: ((ms / 200) % 4) as usize, offset: 0 }
                    } else {
                        Pose::Sprite { row: 0, column: ((ms / 440) % 6) as usize, offset: 0 }
                    };
                }
            }
        }
        self.roam_origin = Some((x,y));
        let key = (state,x,y);
        if self.last != Some(key) {
            self.art.frame(state).paint(self.hwnd, POINT { x,y })?;
            self.last = Some(key);
        }
        if !self.visible { ShowWindow(self.hwnd, SW_SHOWNOACTIVATE); self.visible = true; }
        Ok(())
    }

    unsafe fn begin_update(&mut self, manual: bool) {
        if self.updates.busy() { return; }
        if SetTimer(self.hwnd, POLL, 400, None) == 0 {
            if manual { error_message("No se pudo iniciar la búsqueda de versiones."); }
            return;
        }
        self.updates.start(manual);
    }

    unsafe fn finish_update(&mut self) {
        let Some(result) = self.updates.poll() else { return; };
        KillTimer(self.hwnd, POLL);
        match result {
            Ok(update::Outcome::Checked(Some(next))) => {
                let version = next.version.clone();
                self.updates.available = Some(next);
                if self.updates.automatic {
                    self.begin_update(false);
                } else {
                    self.tray.notify(&format!("Beca v{version} disponible"),
                        "Haz clic derecho en el icono de Beca y elige Actualizar para instalarla.");
                }
            }
            Ok(update::Outcome::Checked(None)) => {
                self.updates.available = None;
                if self.updates.manual {
                    self.tray.notify("Beca está al día", &format!("Tienes la versión {}.", update::CURRENT));
                }
            }
            Ok(update::Outcome::Downloaded(bytes)) => {
                if self.updates.manual || self.updates.automatic {
                    match update::Restart::prepare(&bytes, self.since.is_none()) {
                        Ok(restart) => self.restart = Some(restart),
                        Err(e) => self.tray.notify("No se pudo actualizar Beca", &e.to_string()),
                    }
                }
            }
            Err(e) => {
                if self.updates.manual || self.updates.available.is_some() {
                    self.tray.notify("No se pudo actualizar Beca", &e);
                }
                self.updates.available = None;
            }
        }
    }

    unsafe fn action(&mut self, id: i32) -> Result<bool, String> {
        let active = self.since.is_some();
        match id {
            x if x == REREGISTER as i32 => { self.tray.register(); self.tray.status(active); }
            tray::EXIT => return Ok(false),
            tray::CHECK_UPDATE => self.begin_update(true),
            tray::AUTO_UPDATE => {
                let enable = !self.updates.automatic;
                match update::save_preference(enable) {
                    Ok(()) => {
                        self.updates.automatic = enable;
                        if enable { self.begin_update(false); }
                    }
                    Err(e) => error_message(&format!("No se pudo guardar la preferencia. {e}")),
                }
            }
            tray::TOGGLE => self.set_active(!active)?,
            x if x == STOP as i32 => self.set_active(false)?,
            tray::AUTO | tray::ROAM | tray::LOUNGE => {
                self.mode = match id { tray::AUTO => Mode::Auto, tray::ROAM => Mode::Roam, _ => Mode::Lounge };
                self.last_scan = None;
                if let Err(e) = self.mode.save() { error_message(&format!("El modo se aplicó, pero no se pudo guardar: {e}")); }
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
        self.updates.automatic = update::auto_enabled();
        self.begin_update(false);
        SetTimer(self.hwnd, CHECK, 24 * 60 * 60 * 1000, None);
        TASKBAR_CREATED.store(RegisterWindowMessageW(w!("TaskbarCreated")), Ordering::Relaxed);
        let mut msg: MSG = mem::zeroed();
        loop {
            let ret = GetMessageW(&mut msg, ptr::null_mut(), 0, 0);
            if ret < 0 { return Err(io::Error::last_os_error().to_string()); }
            if ret == 0 { break; }
            if msg.hwnd == self.hwnd && msg.message == WM_TIMER {
                match msg.wParam {
                    TICK => self.tick()?,
                    CHECK if !self.updates.busy() => {
                        self.updates.available = None;
                        self.begin_update(false);
                    }
                    POLL => {
                        self.finish_update();
                        if self.restart.is_some() { break; }
                    }
                    _ => (),
                }
            } else if msg.hwnd == self.hwnd && msg.message == ACTION {
                let active = self.since.is_some();
                let id = if msg.wParam == MENU {
                    let startup = startup::enabled().unwrap_or(false);
                    let selected = self.tray.menu(active, self.mode, startup, &self.updates);
                    if selected == tray::STARTUP {
                        if let Err(e) = startup::set_enabled(!startup) {
                            error_message(&format!("No se pudo cambiar el inicio con Windows. {e}"));
                        }
                        continue;
                    }
                    selected
                } else {
                    msg.wParam as i32
                };
                if !self.action(id)? { break; }
            } else {
                TranslateMessage(&msg); DispatchMessageW(&msg);
            }
        }
        self.set_active(false)
    }
}

impl Drop for App {
    fn drop(&mut self) { unsafe {
        if self.since.is_some() { SetThreadExecutionState(ES_CONTINUOUS); }
        KillTimer(self.hwnd, TICK);
    } }
}

unsafe fn with_window(run: impl FnOnce(&mut App) -> Result<(), String>) -> Result<(), String> {
    let lock = CreateMutexW(ptr::null(), 0, w!("Local\\Sangster.Beca.DontSleep"));
    if lock.is_null() { return Err(io::Error::last_os_error().to_string()); }
    if GetLastError() == ERROR_ALREADY_EXISTS { CloseHandle(lock); return Ok(()); }
    SetProcessDPIAware();
    let dpi = GetDpiForSystem().max(96);
    let art = Art::load(dpi)?;
    let class = w!("Sangster.Beca.Desktop");
    let instance = GetModuleHandleW(ptr::null());
    let mut wc: WNDCLASSW = mem::zeroed();
    wc.hInstance = instance; wc.lpszClassName = class; wc.lpfnWndProc = Some(window_proc);
    wc.hCursor = LoadCursorW(ptr::null_mut(), IDC_ARROW);
    if RegisterClassW(&wc) == 0 { return Err(io::Error::last_os_error().to_string()); }
    let hwnd = CreateWindowExW(WS_EX_NOACTIVATE | WS_EX_LAYERED | WS_EX_TOOLWINDOW | WS_EX_TOPMOST,
        class, w!("Beca"), WS_POPUP, 0, 0, 1, 1, ptr::null_mut(), ptr::null_mut(), instance, ptr::null());
    if hwnd.is_null() { return Err(io::Error::last_os_error().to_string()); }
    let mut app = App { lounge: None, updates: update::Updates::default(), restart: None, hwnd, art, tray: tray::Tray::new(hwnd)?, desktop: Desktop::new(), dpi: dpi as i32,
        mode: Mode::load(), since: None, places: None, last_scan: None, last_shell_check: None, hidden: false,
        on_desktop: false, visible: false, last: None, roam_origin: None, area: mem::zeroed() };
    let result = run(&mut app);
    let restart = app.restart.take();
    drop(app);
    DestroyWindow(hwnd);
    CloseHandle(lock);
    if let Some(restart) = restart {
        restart.launch().map_err(|e| e.to_string())?;
    }
    result
}

fn main() {
    use windows::Win32::System::Com::{CoInitializeEx, CoUninitialize, COINIT_APARTMENTTHREADED};
    unsafe {
        let com = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
        if com.is_err() { error_message("Windows no pudo iniciar la sesión de escritorio de Beca."); return; }
        let result = with_window(|app| app.run());
        CoUninitialize();
        if let Err(e) = result { error_message(&e); }
    }
}

#[cfg(test)]
mod native_tests {
    use super::*;
    #[test]
    fn click_on_the_window_releases_power_and_stops_animation() {
        unsafe {
            with_window(|app| {
                app.set_active(true)?;
                assert!(app.since.is_some());
                // Exercise the native window procedure, its posted command and the same
                // action handler used by the production message loop.
                SendMessageW(app.hwnd, WM_LBUTTONDOWN, 0, 0);
                let mut msg: MSG = mem::zeroed();
                assert_ne!(PeekMessageW(&mut msg, app.hwnd, ACTION, ACTION, PM_REMOVE), 0);
                assert_eq!(msg.wParam, STOP);
                app.action(msg.wParam as i32)?;
                assert!(app.since.is_none());
                assert_eq!(IsWindowVisible(app.hwnd), 0);
                app.action(tray::TOGGLE)?;
                assert!(app.since.is_some());
                app.set_active(false)
            }).expect("create the desktop window and toggle Beca");
        }
    }

    #[test]
    fn embedded_frames_and_power_request_work_on_windows() {
        let art = Art::load(96).expect("load embedded DIB frames");
        for state in [Pose::Wink, Pose::Lounge(0), Pose::Lounge(lounge::FRAMES - 1), pose(3200)] {
            let size = art.frame(state).size;
            assert!(size.cx > 0 && size.cy > 0);
        }
        unsafe {
            assert_ne!(SetThreadExecutionState(ES_CONTINUOUS | ES_SYSTEM_REQUIRED), 0);
            assert_ne!(SetThreadExecutionState(ES_CONTINUOUS), 0);
        }
    }
}
