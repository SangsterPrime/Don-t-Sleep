//! Consulta de versiones. Solo se entrega un número de versión a la interfaz.
mod http;
use semver::Version;
use serde::Deserialize;
use std::{
    sync::mpsc::{self, Receiver, TryRecvError},
    thread,
};

pub const CURRENT: &str = env!("CARGO_PKG_VERSION");
const LATEST: &str = "/repos/SangsterPrime/Don-t-Sleep/releases/latest";
type Response = Result<Option<Version>, String>;

#[derive(Deserialize)]
struct Release {
    tag_name: String,
    draft: bool,
    prerelease: bool,
}

fn parse(bytes: &[u8], current: &str) -> Response {
    let release: Release =
        serde_json::from_slice(bytes).map_err(|_| "Respuesta de GitHub inválida.")?;
    if release.draft || release.prerelease {
        return Ok(None);
    }
    let tag = release
        .tag_name
        .strip_prefix('v')
        .ok_or("Etiqueta inválida.")?;
    let version = Version::parse(tag).map_err(|_| "Versión inválida.")?;
    let installed = Version::parse(current).map_err(|_| "Versión local inválida.")?;
    Ok(
        (version.pre.is_empty() && version.build.is_empty() && version > installed)
            .then_some(version),
    )
}

fn latest() -> Response {
    let bytes = http::get("api.github.com", LATEST, 1024 * 1024).map_err(|e| e.to_string())?;
    parse(&bytes, CURRENT)
}

#[derive(Default)]
pub struct Updates {
    worker: Option<Receiver<Response>>,
    manual: bool,
    available: Option<Version>,
}

impl Updates {
    pub fn busy(&self) -> bool {
        self.worker.is_some()
    }

    pub fn label(&self) -> String {
        match &self.available {
            _ if self.busy() => "Buscando…".into(),
            Some(version) => format!("Disponible v{version} · Volver a comprobar"),
            None => format!("Buscar actualizaciones (v{CURRENT})"),
        }
    }

    pub fn start(&mut self, manual: bool) {
        if self.busy() {
            return;
        }
        self.manual = manual;
        let (send, recv) = mpsc::channel();
        self.worker = Some(recv);
        thread::spawn(move || {
            let _ = send.send(latest());
        });
    }

    pub fn poll(&mut self) -> Option<(bool, Response)> {
        let reply = match self.worker.as_ref()?.try_recv() {
            Ok(result) => result,
            Err(TryRecvError::Empty) => return None,
            Err(TryRecvError::Disconnected) => Err("Se interrumpió la comprobación.".into()),
        };
        self.worker = None;
        if let Ok(version) = &reply {
            self.available = version.clone();
        }
        Some((self.manual, reply))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_new_stable_versions_are_announced() {
        let mut release = serde_json::json!({
            "tag_name": "v0.10.0", "draft": false, "prerelease": false,
            "assets": [{"name":"beca.exe","browser_download_url":"ignored"}]
        });
        let get = |json: &serde_json::Value| parse(json.to_string().as_bytes(), "0.9.0");
        assert_eq!(get(&release).unwrap(), Some(Version::new(0, 10, 0)));
        for tag in ["v0.9.0", "v0.8.9", "v1.0.0-beta.1", "v1.0.0+build"] {
            release["tag_name"] = tag.into();
            assert_eq!(get(&release).unwrap(), None);
        }
        release["tag_name"] = "v1.0.0".into();
        for flag in ["draft", "prerelease"] {
            release[flag] = true.into();
            assert_eq!(get(&release).unwrap(), None);
            release[flag] = false.into();
        }
        release["tag_name"] = "v1.0.0/other".into();
        assert!(get(&release).is_err());
        assert!(parse(b"{}", CURRENT).is_err());
    }

    #[test]
    fn disconnected_worker_releases_the_menu() {
        let (_, recv) = mpsc::channel();
        let mut updates = Updates {
            worker: Some(recv),
            ..Updates::default()
        };
        assert!(matches!(updates.poll(), Some((false, Err(_)))));
        assert!(!updates.busy());
    }
}
