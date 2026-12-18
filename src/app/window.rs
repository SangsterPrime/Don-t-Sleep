//! La ventana vive más que App y menos que el bloqueo de instancia.
use super::{events::window_proc, App};
use crate::avatar::art::Art;
use std::{io, mem, ptr};
use windows_sys::{
    w,
    Win32::{
        Foundation::*,
        System::{LibraryLoader::GetModuleHandleW, Threading::CreateMutexW},
        UI::{HiDpi::GetDpiForSystem, WindowsAndMessaging::*},
    },
};

struct InstanceLock(HANDLE);

impl Drop for InstanceLock {
    fn drop(&mut self) {
        unsafe {
            CloseHandle(self.0);
        }
    }
}

struct Window(HWND);

impl Drop for Window {
    fn drop(&mut self) {
        unsafe {
            DestroyWindow(self.0);
        }
    }
}
pub(super) unsafe fn with_window(
    run: impl FnOnce(&mut App) -> Result<(), String>,
) -> Result<(), String> {
    let lock = CreateMutexW(ptr::null(), 0, w!("Local\\Sangster.Beca.DontSleep"));
    if lock.is_null() {
        return Err(io::Error::last_os_error().to_string());
    }
    if GetLastError() == ERROR_ALREADY_EXISTS {
        CloseHandle(lock);
        return Ok(());
    }
    let _instance_lock = InstanceLock(lock);
    SetProcessDPIAware();
    let dpi = GetDpiForSystem().max(96);
    let art = Art::load(dpi)?;
    let class = w!("Sangster.Beca.Desktop");
    let instance = GetModuleHandleW(ptr::null());
    let mut wc: WNDCLASSW = mem::zeroed();
    wc.hInstance = instance;
    wc.lpszClassName = class;
    wc.lpfnWndProc = Some(window_proc);
    wc.hCursor = LoadCursorW(ptr::null_mut(), IDC_ARROW);
    if RegisterClassW(&wc) == 0 {
        return Err(io::Error::last_os_error().to_string());
    }
    let hwnd = CreateWindowExW(
        WS_EX_NOACTIVATE | WS_EX_LAYERED | WS_EX_TOOLWINDOW | WS_EX_TOPMOST,
        class,
        w!("Beca"),
        WS_POPUP,
        0,
        0,
        1,
        1,
        ptr::null_mut(),
        ptr::null_mut(),
        instance,
        ptr::null(),
    );
    if hwnd.is_null() {
        return Err(io::Error::last_os_error().to_string());
    }
    let _window = Window(hwnd);
    let mut app = App::new(hwnd, art, dpi as i32)?;
    run(&mut app)
}
