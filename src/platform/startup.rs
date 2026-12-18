//! A shortcut in the current user's Startup folder. Only the tray toggle writes it.
use std::{
    env, fs, io,
    os::windows::ffi::OsStringExt,
    path::{Path, PathBuf},
};
use windows::{
    core::{Interface, HSTRING},
    Win32::{
        System::Com::{
            CoCreateInstance, CoTaskMemFree, IPersistFile, CLSCTX_INPROC_SERVER, STGM_READ,
        },
        UI::Shell::{
            FOLDERID_Startup, IShellLinkW, SHGetKnownFolderPath, ShellLink, KF_FLAG_DEFAULT,
        },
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

fn terminated(buffer: &[u16]) -> io::Result<&[u16]> {
    let end = buffer
        .iter()
        .position(|&ch| ch == 0)
        .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidData, "Campo de acceso incompleto."))?;
    Ok(&buffer[..end])
}

fn owned(path: &Path, expected: &Path) -> Result<bool> {
    if !path.try_exists()? {
        return Ok(false);
    }
    let link = shell_link()?;
    let file: IPersistFile = link.cast()?;
    // Inspect the saved path without resolving the target or launching anything.
    let mut target = vec![0u16; 32768];
    let mut arguments = vec![0u16; 32768];
    let mut description = [0u16; 256];
    unsafe {
        file.Load(&HSTRING::from(path.as_os_str()), STGM_READ)?;
        link.GetDescription(&mut description)?;
        link.GetPath(
            &mut target,
            std::ptr::null_mut(),
            windows::Win32::UI::Shell::SLGP_RAWPATH.0 as u32,
        )?;
        link.GetArguments(&mut arguments)?;
    }
    let target = std::ffi::OsString::from_wide(terminated(&target)?);
    let known = terminated(&description)?
        .iter()
        .copied()
        .eq(DESCRIPTION.encode_utf16());
    if !known || target != expected.as_os_str() || !terminated(&arguments)?.is_empty() {
        return Err(io::Error::new(
            io::ErrorKind::AlreadyExists,
            "El acceso de inicio tiene otro destino, argumentos o descripción. Se conservó intacto.",
        ).into());
    }
    Ok(true)
}

fn change(path: &Path, exe: &Path, enable: bool) -> Result<()> {
    if owned(path, exe)? == enable {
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
    owned(&shortcut()?, &env::current_exe()?)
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
        unsafe {
            CoInitializeEx(None, COINIT_APARTMENTTHREADED).ok()?;
        }
        let folder = tempfile::tempdir()?;
        let path = folder.path().join("Beca de prueba ñ.lnk");
        let exe = env::current_exe()?;
        assert!(!owned(&path, &exe)?);
        change(&path, &exe, true)?;
        assert!(owned(&path, &exe)?);
        change(&path, &exe, true)?;
        let saved = fs::read(&path)?;
        let other = folder.path().join("otra.exe");
        assert!(change(&path, &other, false).is_err());
        assert_eq!(fs::read(&path)?, saved);
        change(&path, &exe, false)?;
        assert!(!path.exists());
        let link = shell_link()?;
        let file: IPersistFile = link.cast()?;
        unsafe {
            link.SetPath(&HSTRING::from(exe.as_os_str()))?;
            link.SetDescription(&HSTRING::from(DESCRIPTION))?;
            link.SetArguments(&HSTRING::from("--paused"))?;
            file.Save(&HSTRING::from(path.as_os_str()), true)?;
        }
        drop(file);
        drop(link);
        let modified = fs::read(&path)?;
        assert!(change(&path, &exe, false).is_err());
        assert_eq!(fs::read(&path)?, modified);
        fs::write(&path, b"foreign data")?;
        assert!(change(&path, &exe, false).is_err());
        assert_eq!(fs::read(&path)?, b"foreign data");
        unsafe {
            CoUninitialize();
        }
        Ok(())
    }
}
