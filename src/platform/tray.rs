use crate::settings::Mode;
use std::{mem, ptr};
use windows_sys::{
    w,
    Win32::{
        Foundation::{HWND, POINT},
        UI::{Shell::*, WindowsAndMessaging::*},
    },
};

pub const CALLBACK: u32 = WM_APP + 1;
pub const TOGGLE: i32 = 1;
pub const AUTO: i32 = 2;
pub const ROAM: i32 = 3;
pub const LOUNGE: i32 = 4;
pub const EXIT: i32 = 5;
pub const STARTUP: i32 = 6;
pub const CHECK_UPDATE: i32 = 7;

pub struct Tray {
    data: NOTIFYICONDATAW,
}

impl Tray {
    pub unsafe fn new(hwnd: HWND) -> Result<Self, String> {
        let mut data: NOTIFYICONDATAW = mem::zeroed();
        data.cbSize = mem::size_of_val(&data) as u32;
        data.hWnd = hwnd;
        data.uID = 1;
        data.uFlags = NIF_ICON | NIF_TIP | NIF_MESSAGE;
        data.uCallbackMessage = CALLBACK;
        let instance = windows_sys::Win32::System::LibraryLoader::GetModuleHandleW(ptr::null());
        data.hIcon = LoadImageW(
            instance,
            ptr::without_provenance(1), // MAKEINTRESOURCEW(1), identificador del icono.
            IMAGE_ICON,
            GetSystemMetrics(SM_CXSMICON),
            GetSystemMetrics(SM_CYSMICON),
            LR_DEFAULTCOLOR,
        );
        if data.hIcon.is_null() {
            return Err("Windows no pudo cargar el icono de Beca.".into());
        }
        let tray = Self { data };
        // Explorer may be restarting. TaskbarCreated will register it again.
        tray.register();
        Ok(tray)
    }
    pub unsafe fn register(&self) {
        Shell_NotifyIconW(NIM_ADD, &self.data);
    }
    pub unsafe fn status(&mut self, active: bool) {
        let msg = if active {
            "Beca · Mantener despierto activado"
        } else {
            "Beca · En pausa"
        };
        self.data.szTip = [0; 128];
        // Use a local array because NOTIFYICONDATA is packed on some targets.
        let mut tip = [0u16; 128];
        for (slot, unit) in tip.iter_mut().zip(msg.encode_utf16()) {
            *slot = unit;
        }
        self.data.szTip = tip;
        Shell_NotifyIconW(NIM_MODIFY, &self.data);
    }

    pub unsafe fn notify(&self, title: &str, text: &str) {
        let mut data = self.data;
        data.uFlags = NIF_INFO;
        data.dwInfoFlags = NIIF_INFO;
        let mut heading = [0u16; 64];
        let mut body = [0u16; 256];
        for (dest, ch) in heading[..63].iter_mut().zip(title.encode_utf16()) {
            *dest = ch;
        }
        for (dest, ch) in body[..255].iter_mut().zip(text.encode_utf16()) {
            *dest = ch;
        }
        data.szInfoTitle = heading;
        data.szInfo = body;
        Shell_NotifyIconW(NIM_MODIFY, &data);
    }

    pub unsafe fn menu(
        &self,
        active: bool,
        mode: Mode,
        startup: bool,
        update_label: &str,
        checking: bool,
    ) -> i32 {
        let menu = CreatePopupMenu();
        if menu.is_null() {
            return 0;
        }
        let action = if active {
            w!("Desactivar Don’t Sleep")
        } else {
            w!("Activar Don’t Sleep")
        };
        AppendMenuW(menu, MF_STRING, TOGGLE as usize, action);
        AppendMenuW(menu, MF_SEPARATOR, 0, ptr::null());
        for (id, label, choice) in [
            (AUTO, w!("Automático según las carpetas"), Mode::Auto),
            (ROAM, w!("Merodear"), Mode::Roam),
            (LOUNGE, w!("Jugar en el puff"), Mode::Lounge),
        ] {
            let flags = if mode == choice {
                MF_STRING | MF_CHECKED
            } else {
                MF_STRING
            };
            AppendMenuW(menu, flags, id as usize, label);
        }
        AppendMenuW(menu, MF_SEPARATOR, 0, ptr::null());
        let flags = if startup {
            MF_STRING | MF_CHECKED
        } else {
            MF_STRING
        };
        AppendMenuW(menu, flags, STARTUP as usize, w!("Iniciar con Windows"));
        AppendMenuW(menu, MF_SEPARATOR, 0, ptr::null());
        let label: Vec<u16> = update_label.encode_utf16().chain(Some(0)).collect();
        let flags = if checking { MF_GRAYED } else { MF_STRING };
        AppendMenuW(menu, flags, CHECK_UPDATE as usize, label.as_ptr());
        AppendMenuW(menu, MF_SEPARATOR, 0, ptr::null());
        AppendMenuW(menu, MF_STRING, EXIT as usize, w!("Salir"));
        let mut pt: POINT = mem::zeroed();
        GetCursorPos(&mut pt);
        SetForegroundWindow(self.data.hWnd);
        let id = TrackPopupMenu(
            menu,
            TPM_RETURNCMD | TPM_RIGHTBUTTON,
            pt.x,
            pt.y,
            0,
            self.data.hWnd,
            ptr::null(),
        );
        PostMessageW(self.data.hWnd, WM_NULL, 0, 0);
        DestroyMenu(menu);
        id
    }
}
impl Drop for Tray {
    fn drop(&mut self) {
        unsafe {
            Shell_NotifyIconW(NIM_DELETE, &self.data);
            DestroyIcon(self.data.hIcon);
        }
    }
}
