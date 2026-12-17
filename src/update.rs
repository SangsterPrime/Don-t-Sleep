use crate::http;
use semver::Version;
use serde::Deserialize;
use sha2::{Digest, Sha256};
use std::{
    env, fs, io, path::{Path, PathBuf}, process::Command,
    sync::mpsc::{self, Receiver, TryRecvError}, thread,
};

const REPO: &str = "SangsterPrime/Don-t-Sleep";
const MAX_SIZE: u64 = 32 * 1024 * 1024;
pub const CURRENT: &str = env!("CARGO_PKG_VERSION");

#[derive(Deserialize)]
struct Release {
    tag_name: String,
    draft: bool,
    prerelease: bool,
    assets: Vec<Asset>,
}

#[derive(Deserialize)]
struct Asset {
    name: String,
    size: u64,
    digest: Option<String>,
}

#[derive(Clone, Debug)]
pub struct Update {
    pub version: Version,
    size: usize,
    hash: String,
}

fn parse(bytes: &[u8], current: &str) -> Result<Option<Update>, String> {
    let release: Release = serde_json::from_slice(bytes).map_err(|_| "Respuesta de GitHub inválida.")?;
    if release.draft || release.prerelease { return Ok(None); }
    let tag = release.tag_name.strip_prefix('v').ok_or("Etiqueta de versión inválida.")?;
    let version = Version::parse(tag).map_err(|_| "Versión inválida.")?;
    let installed = Version::parse(current).map_err(|_| "Versión local inválida.")?;
    if !version.pre.is_empty() || !version.build.is_empty() || version <= installed {
        return Ok(None);
    }
    let exe = release.assets.into_iter().find(|a| a.name == "beca.exe")
        .ok_or("La publicación no incluye beca.exe.")?;
    let hash = exe.digest.as_deref().and_then(|s| s.strip_prefix("sha256:"))
        .filter(|s| s.len() == 64 && s.bytes().all(|b| b.is_ascii_hexdigit()))
        .ok_or("Falta la huella SHA-256 de GitHub.")?;
    if !(1..=MAX_SIZE).contains(&exe.size) {
        return Err("Tamaño de descarga inválido.".into());
    }
    Ok(Some(Update { version, size: exe.size as usize, hash: hash.to_ascii_lowercase() }))
}

fn latest() -> Result<Option<Update>, String> {
    let path = format!("/repos/{REPO}/releases/latest");
    let bytes = http::get("api.github.com", &path, 1024 * 1024).map_err(|e| e.to_string())?;
    parse(&bytes, CURRENT)
}

impl Update {
    fn verify(&self, data: &[u8]) -> Result<(), String> {
        if data.len() != self.size || format!("{:x}", Sha256::digest(data)) != self.hash {
            return Err("La descarga no coincide con el SHA-256 o tamaño publicado.".into());
        }
        Ok(())
    }

    fn download(&self) -> Result<Vec<u8>, String> {
        // Construct the path from the validated version, never a URL supplied in JSON.
        let path = format!("/{REPO}/releases/download/v{}/beca.exe", self.version);
        let data = http::get("github.com", &path, self.size).map_err(|e| e.to_string())?;
        self.verify(&data)?;
        Ok(data)
    }
}

pub enum Outcome {
    Checked(Option<Update>),
    Downloaded(Vec<u8>),
}

type Response = Result<Outcome, String>;

#[derive(Default)]
pub struct Updates {
    pub available: Option<Update>,
    pub automatic: bool,
    pub manual: bool,
    worker: Option<Receiver<Response>>,
}

fn preference_path() -> io::Result<PathBuf> {
    let dir = crate::Mode::path().ok_or_else(|| io::Error::other("Falta la carpeta local de Windows."))?;
    Ok(dir.with_file_name("actualizacion-automatica.txt"))
}

pub fn auto_enabled() -> bool {
    preference_path().and_then(fs::read_to_string).is_ok_and(|s| s == "on")
}

pub fn save_preference(enabled: bool) -> io::Result<()> {
    let path = preference_path()?;
    fs::create_dir_all(path.parent().unwrap())?;
    let temp = path.with_extension("tmp");
    fs::write(&temp, if enabled { "on" } else { "off" })?;
    fs::rename(temp, path)
}

impl Updates {
    pub fn busy(&self) -> bool { self.worker.is_some() }

    pub fn label(&self) -> String {
        if self.busy() {
            return if self.available.is_some() { "Descargando…".into() } else { "Buscando…".into() };
        }
        match &self.available {
            Some(next) => format!("Actualizar a v{}", next.version),
            None => format!("Buscar actualizaciones (v{CURRENT})"),
        }
    }

    pub fn start(&mut self, manual: bool) {
        if self.busy() { return; }
        self.manual = manual;
        let download = self.available.clone();
        let (send, recv) = mpsc::channel();
        self.worker = Some(recv);
        thread::spawn(move || {
            let outcome = match download {
                Some(next) => next.download().map(Outcome::Downloaded),
                None => latest().map(Outcome::Checked),
            };
            let _ = send.send(outcome);
        });
    }

    pub fn poll(&mut self) -> Option<Response> {
        let reply = match self.worker.as_ref()?.try_recv() {
            Ok(result) => result,
            Err(TryRecvError::Empty) => return None,
            Err(TryRecvError::Disconnected) => Err("Se interrumpió la comprobación.".into()),
        };
        self.worker = None;
        Some(reply)
    }
}

// Keep a recovery copy until the verified executable is in place and launched.
pub struct Restart {
    exe: PathBuf,
    backup: PathBuf,
    staging: tempfile::TempDir,
    paused: bool,
}

impl Restart {
    pub fn prepare(bytes: &[u8], paused: bool) -> io::Result<Self> {
        let exe = env::current_exe()?;
        let dir = exe.parent().ok_or_else(|| io::Error::other("Ruta de Beca inválida."))?;
        let staging = tempfile::Builder::new().prefix(".beca-").tempdir_in(dir)?;
        let backup = staging.path().join("anterior.exe");
        fs::copy(&exe, &backup)?;
        let next = staging.path().join("nueva.exe");
        fs::write(&next, bytes)?;
        if fs::read(&next)? != bytes {
            return Err(io::Error::other("Error al guardar el ejecutable."));
        }
        let restart = Self { exe, backup, staging, paused };
        if let Err(e) = self_replace::self_replace(&next) {
            if !restart.exe.exists() { return Err(restart.restore(e)); }
            return Err(e);
        }
        Ok(restart)
    }

    fn restore(self, reason: io::Error) -> io::Error {
        if fs::rename(&self.backup, &self.exe).is_err() {
            let folder = self.staging.keep();
            return io::Error::other(format!("{reason} La copia anterior está en {}.", folder.display()));
        }
        reason
    }

    pub fn launch(self) -> io::Result<()> {
        // The window and the single-instance mutex have already been released.
        if let Err(e) = launch(&self.exe, self.paused) {
            let reason = self.restore(e);
            return Err(io::Error::other(format!("No se pudo reiniciar Beca. {reason}")));
        }
        Ok(())
    }
}

fn launch(path: &Path, paused: bool) -> io::Result<()> {
    let mut command = Command::new(path);
    if paused { command.arg("--paused"); }
    command.spawn()?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stable_releases_only_and_hash_verification() {
        let mut release = serde_json::json!({
            "tag_name": "v0.10.0", "draft": false, "prerelease": false,
            "assets": [{"name":"beca.exe","size":3,"digest":format!("sha256:{:x}",Sha256::digest(b"abc"))}]
        });
        let get = |json: &serde_json::Value| parse(json.to_string().as_bytes(), "0.9.0");
        let next = get(&release).unwrap().unwrap();
        assert!(next.verify(b"abc").is_ok());
        assert!(next.verify(b"abd").is_err());
        assert!(next.verify(b"ab").is_err());
        for tag in ["v0.9.0", "v0.8.9", "v0.11.0-beta.1"] {
            release["tag_name"] = tag.into();
            assert!(get(&release).unwrap().is_none());
        }
        release["tag_name"] = "v1.0.0".into();
        release["assets"][0]["digest"] = serde_json::Value::Null;
        assert!(get(&release).is_err());
        release["draft"] = true.into();
        assert!(get(&release).unwrap().is_none());
        assert!(!Updates::default().automatic);
    }

    #[test]
    fn replace_and_rollback_in_a_disposable_copy() {
        // Only a copy of this test binary in a temporary directory may replace itself.
        let dir = tempfile::tempdir().unwrap();
        let target = dir.path().join("Beca de prueba.exe");
        let original = env::current_exe().unwrap();
        fs::copy(&original, &target).unwrap();
        let status = Command::new(&target)
            .args(["--ignored", "--exact", "update::tests::replacement_child"])
            .env("BECA_TEST_COPY", &target)
            .status().unwrap();
        assert!(status.success());
        assert_eq!(fs::read(&target).unwrap(), fs::read(&original).unwrap());
        assert!(dir.path().join("restored").is_file());
    }

    #[test]
    #[ignore = "solo se ejecuta dentro de la copia temporal de prueba"]
    fn replacement_child() {
        let Some(copy) = env::var_os("BECA_TEST_COPY") else { return; };
        let exe = env::current_exe().unwrap();
        assert_eq!(exe, PathBuf::from(copy));
        let original = fs::read(&exe).unwrap();
        let mut replacement = original.clone();
        replacement.extend_from_slice(b"updated");
        let restart = Restart::prepare(&replacement, true).unwrap();
        assert!(restart.paused);
        assert_eq!(fs::read(&exe).unwrap(), replacement);
        let _ = restart.restore(io::Error::other("simulated startup failure"));
        assert_eq!(fs::read(&exe).unwrap(), original);
        fs::write(exe.parent().unwrap().join("restored"), b"ok").unwrap();
    }

    #[test]
    #[ignore = "requiere conexión a GitHub"]
    fn check_public_download() {
        let data = http::get("api.github.com", &format!("/repos/{REPO}/releases/latest"), 1024 * 1024).unwrap();
        let next = parse(&data, "0.0.0").unwrap().unwrap();
        assert!(next.download().unwrap().starts_with(b"MZ"));
    }
}
