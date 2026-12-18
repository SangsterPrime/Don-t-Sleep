//! Preferencias de escritorio del usuario actual.
use std::{env, fs, io, path::PathBuf};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Mode {
    Auto,
    Roam,
    Lounge,
}

impl Mode {
    fn path() -> io::Result<PathBuf> {
        let root = env::var_os("LOCALAPPDATA")
            .filter(|s| !s.is_empty())
            .ok_or_else(|| io::Error::other("Falta la carpeta local de Windows."))?;
        Ok(PathBuf::from(root)
            .join("Sangster")
            .join("Beca")
            .join("modo.txt"))
    }

    fn parse(value: &str) -> Self {
        match value.trim() {
            "roam" => Self::Roam,
            "lounge" => Self::Lounge,
            _ => Self::Auto,
        }
    }

    fn key(self) -> &'static str {
        match self {
            Self::Auto => "auto",
            Self::Roam => "roam",
            Self::Lounge => "lounge",
        }
    }

    pub fn load() -> Self {
        Self::path()
            .and_then(fs::read_to_string)
            .map(|text| Self::parse(&text))
            .unwrap_or(Self::Auto)
    }

    pub fn save(self) -> io::Result<()> {
        let path = Self::path()?;
        let parent = path
            .parent()
            .ok_or_else(|| io::Error::other("Ruta inválida."))?;
        fs::create_dir_all(parent)?;
        let tmp = path.with_extension("tmp");
        fs::write(&tmp, self.key())?;
        fs::rename(tmp, path)
    }
}

#[cfg(test)]
mod tests {
    use super::Mode;

    #[test]
    fn saved_modes_round_trip_and_unknown_values_use_auto() {
        for mode in [Mode::Auto, Mode::Roam, Mode::Lounge] {
            assert_eq!(Mode::parse(mode.key()), mode);
        }
        assert_eq!(Mode::parse("roam\r\n"), Mode::Roam);
        assert_eq!(Mode::parse("unknown"), Mode::Auto);
    }
}
