//! A shortcut in the current user's Startup folder. Only the tray toggle writes it.
use std::{
    env, fs, io,
    os::windows::ffi::OsStringExt,
    path::{Path, PathBuf},
};
use windows::{
    core::{Interface, HSTRING},
    Win32::{
        System::Com::{CoCreateInstance, CoTaskMemFree, IPersistFile, CLSCTX_INPROC_SERVER, STGM_READ},
        UI::Shell::{FOLDERID_Startup, IShellLinkW, ShellLink, SHGetKnownFolderPath, KF_FLAG_DEFAULT},
    },
};

const DESCRIPTION: &str = "Don’t Sleep · Beca (Sangster)";
type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;

fn shortcut() -> Result<PathBuf> {
    unsafe {
        let raw = SHGetKnownFolderPath(&FOLDERID_Startup, KF_FLAG_DEFAULT, None)?;
        let dir = std::ffi::OsString::from_wide(raw.as_wide());
        CoTaskMemFree(Some(raw.0.cast()));
        Ok(PathBuf::from(dir).join("Sangster - Beca.lnk"))
    }
}

fn shell_link() -> Result<IShellLinkW> {
    Ok(unsafe { CoCreateInstance(&ShellLink, None, CLSCTX_INPROC_SERVER)? })
}

fn owned(path: &Path) -> Result<bool> {
    if !path.try_exists()? {
        return Ok(false);
    }
    let link = shell_link()?;
    let file: IPersistFile = link.cast()?;
    let mut description = [0u16; 256];
    unsafe {
        file.Load(&HSTRING::from(path.as_os_str()), STGM_READ)?;
        link.GetDescription(&mut description)?;
    }
    let end = description.iter().position(|&ch| ch == 0).unwrap_or(description.len());
    if !description[..end].iter().copied().eq(DESCRIPTION.encode_utf16()) {
        return Err(io::Error::new(io::ErrorKind::AlreadyExists,
            "Ya hay otro acceso directo con el mismo nombre en la carpeta de inicio.").into());
    }
    Ok(true)
}

fn change(path: &Path, exe: &Path, enable: bool) -> Result<()> {
    if owned(path)? == enable {
        return Ok(());
    }
    if !enable {
        fs::remove_file(path)?;
        return Ok(());
    }
    let link = shell_link()?;
    let file: IPersistFile = link.cast()?;
    unsafe {
        link.SetPath(&HSTRING::from(exe.as_os_str()))?;
        link.SetDescription(&HSTRING::from(DESCRIPTION))?;
        file.Save(&HSTRING::from(path.as_os_str()), true)?;
    }
    Ok(())
}

pub fn enabled() -> Result<bool> {
    owned(&shortcut()?)
}

pub fn set_enabled(enable: bool) -> Result<()> {
    change(&shortcut()?, &env::current_exe()?, enable)
}

#[cfg(test)]
mod tests {
    use super::*;
    use windows::Win32::System::Com::{CoInitializeEx, CoUninitialize, COINIT_APARTMENTTHREADED};

    #[test]
    fn toggle_is_reversible_and_preserves_foreign_files() -> Result<()> {
        unsafe { CoInitializeEx(None, COINIT_APARTMENTTHREADED).ok()?; }
        let folder = tempfile::tempdir()?;
        let path = folder.path().join("Beca de prueba ñ.lnk");
        let exe = env::current_exe()?;
        assert!(!owned(&path)?);
        change(&path, &exe, true)?;
        assert!(owned(&path)?);
        change(&path, &exe, true)?;
        change(&path, &exe, false)?;
        assert!(!path.exists());
        fs::write(&path, b"foreign data")?;
        assert!(change(&path, &exe, false).is_err());
        assert_eq!(fs::read(&path)?, b"foreign data");
        unsafe { CoUninitialize(); }
        Ok(())
    }
}
