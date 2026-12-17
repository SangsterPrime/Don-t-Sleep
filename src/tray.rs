use crate::Mode;
use std::{mem, ptr};
use windows_sys::{w, Win32::{Foundation::{HWND, POINT}, UI::{Shell::*, WindowsAndMessaging::*}}};

pub const CALLBACK: u32 = WM_APP + 1;
pub const TOGGLE: i32 = 1;
pub const AUTO: i32 = 2;
pub const ROAM: i32 = 3;
pub const LOUNGE: i32 = 4;
pub const EXIT: i32 = 5;
pub const STARTUP: i32 = 6;

pub struct Tray { data: NOTIFYICONDATAW }

impl Tray {
    pub unsafe fn new(hwnd: HWND) -> Result<Self, String> {
        let mut data: NOTIFYICONDATAW = mem::zeroed();
        data.cbSize = mem::size_of_val(&data) as u32;
        data.hWnd = hwnd;
        data.uID = 1;
        data.uFlags = NIF_ICON | NIF_TIP | NIF_MESSAGE;
        data.uCallbackMessage = CALLBACK;
        let ico = include_bytes!("../assets/beca.ico");
        // A single embedded icon. The directory points at its PNG payload.
        let offset = u32::from_le_bytes(ico[18..22].try_into().unwrap()) as usize;
        let payload = &ico[offset..];
        data.hIcon = CreateIconFromResourceEx(payload.as_ptr(), payload.len() as u32, 1,
                                               0x00030000, 32, 32, LR_DEFAULTCOLOR);
        if data.hIcon.is_null() { return Err("Windows no pudo cargar el icono de Beca.".into()); }
        let tray = Self { data };
        // Explorer may be restarting. TaskbarCreated will register it again.
        tray.register();
        Ok(tray)
    }
    pub unsafe fn register(&self) { Shell_NotifyIconW(NIM_ADD, &self.data); }
    pub unsafe fn status(&mut self, active: bool) {
        let msg = if active { "Beca · Mantener despierto activado" } else { "Beca · En pausa" };
        self.data.szTip = [0; 128];
        // Use a local array because NOTIFYICONDATA is packed on some targets.
        let mut tip = [0u16; 128];
        for (slot, unit) in tip.iter_mut().zip(msg.encode_utf16()) { *slot = unit; }
        self.data.szTip = tip;
        Shell_NotifyIconW(NIM_MODIFY, &self.data);
    }

    pub unsafe fn menu(&self, active: bool, mode: Mode, startup: bool) -> i32 {
        let menu = CreatePopupMenu();
        if menu.is_null() { return 0; }
        let action = if active { w!("Desactivar Don’t Sleep") } else { w!("Activar Don’t Sleep") };
        AppendMenuW(menu, MF_STRING, TOGGLE as usize, action);
        AppendMenuW(menu, MF_SEPARATOR, 0, ptr::null());
        for (id, label, choice) in [
            (AUTO, w!("Automático según las carpetas"), Mode::Auto),
            (ROAM, w!("Merodear"), Mode::Roam),
            (LOUNGE, w!("Jugar en el puff"), Mode::Lounge),
        ] {
            let flags = if mode == choice { MF_STRING | MF_CHECKED } else { MF_STRING };
            AppendMenuW(menu, flags, id as usize, label);
        }
        AppendMenuW(menu, MF_SEPARATOR, 0, ptr::null());
        let flags = if startup { MF_STRING | MF_CHECKED } else { MF_STRING };
        AppendMenuW(menu, flags, STARTUP as usize, w!("Iniciar con Windows"));
        AppendMenuW(menu, MF_SEPARATOR, 0, ptr::null());
        AppendMenuW(menu, MF_STRING, EXIT as usize, w!("Salir"));
        let mut pt: POINT = mem::zeroed();
        GetCursorPos(&mut pt);
        SetForegroundWindow(self.data.hWnd);
        let id = TrackPopupMenu(menu, TPM_RETURNCMD | TPM_RIGHTBUTTON, pt.x, pt.y, 0, self.data.hWnd, ptr::null());
        PostMessageW(self.data.hWnd, WM_NULL, 0, 0);
        DestroyMenu(menu);
        id
    }
}
impl Drop for Tray {
    fn drop(&mut self) { unsafe { Shell_NotifyIconW(NIM_DELETE, &self.data); DestroyIcon(self.data.hIcon); } }
}
