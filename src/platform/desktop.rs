// Explorer supplies the positions. Read on a separate STA so a busy shell
// cannot stall animation, the tray, or releasing the power request.
use std::{
    ptr,
    sync::mpsc::{self, Receiver, SyncSender},
    thread,
};
use windows::{
    core::{Interface, Result, VARIANT},
    Win32::{
        System::{
            Com::*,
            SystemServices::{SFGAO_FILESYSTEM, SFGAO_FOLDER, SFGAO_STREAM},
        },
        UI::Shell::*,
    },
};
use windows_sys::{
    w,
    Win32::{Foundation::POINT, Graphics::Gdi::ClientToScreen, UI::WindowsAndMessaging::*},
};

pub type Places = Vec<(i32, i32)>;

unsafe fn read_places() -> Result<Places> {
    let shell: IShellWindows = CoCreateInstance(&ShellWindows, None, CLSCTX_LOCAL_SERVER)?;
    let empty = VARIANT::default();
    let mut id = 0;
    let dispatch = shell.FindWindowSW(&empty, &empty, SWC_DESKTOP, &mut id, SWFO_NEEDDISPATCH)?;
    let service: IServiceProvider = dispatch.cast()?;
    let browser: IShellBrowser = service.QueryService(&SID_STopLevelBrowser)?;
    let view = browser.QueryActiveShellView()?;
    let icons = FindWindowExW(
        view.GetWindow()?.0,
        ptr::null_mut(),
        w!("SysListView32"),
        ptr::null(),
    );
    if icons.is_null() {
        return Err(windows::core::Error::from_win32());
    }
    if IsWindowVisible(icons) == 0 {
        return Ok(Vec::new());
    }
    let layout: IFolderView2 = view.cast()?;
    if layout.GetCurrentFolderFlags()? & FWF_NOICONS.0 as u32 != 0 {
        return Ok(Vec::new());
    }
    let folder: IShellFolder = layout.GetFolder()?;
    let mut points = Vec::new();
    for i in 0..layout.ItemCount(SVGIO_ALLVIEW)? {
        let item = layout.Item(i)?;
        if item.is_null() {
            continue;
        }
        let mask = SFGAO_FOLDER.0 | SFGAO_FILESYSTEM.0;
        let mut attrs = mask | SFGAO_STREAM.0;
        if folder
            .GetAttributesOf(&[item as *const _], &mut attrs)
            .is_ok()
            && attrs & (mask | SFGAO_STREAM.0) == mask
        {
            if let Ok(p) = layout.GetItemPosition(item) {
                let mut pt = POINT { x: p.x, y: p.y };
                if ClientToScreen(icons, &mut pt) != 0 {
                    points.push((pt.x, pt.y));
                }
            }
        }
        CoTaskMemFree(Some(item.cast()));
    }
    points.sort_unstable();
    Ok(points)
}

pub struct Desktop {
    requests: SyncSender<()>,
    replies: Receiver<Option<Places>>,
}

impl Desktop {
    pub fn new() -> Self {
        let (requests, jobs) = mpsc::sync_channel(1);
        let (send, replies) = mpsc::channel();
        thread::spawn(move || unsafe {
            if CoInitializeEx(None, COINIT_APARTMENTTHREADED).is_err() {
                return;
            }
            while jobs.recv().is_ok() {
                if send.send(read_places().ok()).is_err() {
                    break;
                }
            }
            CoUninitialize();
        });
        Self { requests, replies }
    }
    pub fn refresh(&self) {
        let _ = self.requests.try_send(());
    }
    pub fn latest(&self) -> Option<Option<Places>> {
        self.replies.try_iter().last()
    }
}

pub unsafe fn foreground_is_desktop() -> bool {
    let hwnd = GetForegroundWindow();
    if hwnd.is_null() {
        return false;
    }
    if hwnd == GetShellWindow() {
        return true;
    }
    let mut name = [0u16; 64];
    let n = GetClassNameW(hwnd, name.as_mut_ptr(), name.len() as i32);
    matches!(
        String::from_utf16_lossy(&name[..n.max(0) as usize]).as_str(),
        "Progman" | "WorkerW"
    )
}
