//! XDG settings. Writes are atomic. Corrupt files are left in place.
//! Implements: SSS026, SSS034

use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::model::snapshot::CpuConvention;
use crate::sampler::scheduler::RefreshSetting;

pub const SCHEMA: u32 = 1;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Settings {
    pub schema: u32,
    pub refresh: RefreshSetting,
    pub theme: ThemeChoice,
    pub cpu_convention: CpuConvention,
    pub current_user_only: bool,
    pub tree: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ThemeChoice {
    System,
    Light,
    Dark,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            schema: SCHEMA,
            refresh: RefreshSetting::Ms1000,
            theme: ThemeChoice::System,
            cpu_convention: CpuConvention::PerCore,
            current_user_only: false,
            tree: false,
        }
    }
}

#[derive(Debug)]
pub enum LoadStatus {
    Loaded(Settings),
    Defaulted { preserved: bool },
}

pub fn config_path(xdg: &Path) -> PathBuf {
    xdg.join("rust-task-manager").join("config.toml")
}

pub fn load(path: &Path) -> LoadStatus {
    let text = match fs::read_to_string(path) {
        Ok(t) => t,
        Err(_) => return LoadStatus::Defaulted { preserved: false },
    };
    match toml::from_str::<Settings>(&text) {
        Ok(s) if s.schema == SCHEMA && RefreshSetting::from_ms(s.refresh_ms()).is_some() => {
            LoadStatus::Loaded(s)
        }
        _ => LoadStatus::Defaulted { preserved: true },
    }
}

impl Settings {
    pub fn refresh_ms(&self) -> u64 {
        self.refresh.duration().as_millis() as u64
    }
}

pub fn store(path: &Path, settings: &Settings) -> std::io::Result<()> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    let tmp = path.with_extension("toml.tmp");
    {
        let mut f = fs::File::create(&tmp)?;
        let body = toml::to_string_pretty(settings).map_err(std::io::Error::other)?;
        f.write_all(body.as_bytes())?;
        f.sync_all()?;
    }
    fs::rename(&tmp, path)?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let _ = fs::set_permissions(path, fs::Permissions::from_mode(0o600));
    }
    Ok(())
}

pub fn reset(path: &Path) -> std::io::Result<()> {
    match fs::remove_file(path) {
        Ok(()) => Ok(()),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Err(e) => Err(e),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::os::unix::fs::PermissionsExt;

    #[test]
    fn round_trip() {
        // T-035
        let dir = tempfile::tempdir().unwrap();
        let path = config_path(dir.path());
        let s = Settings {
            theme: ThemeChoice::Dark,
            ..Settings::default()
        };
        store(&path, &s).unwrap();
        match load(&path) {
            LoadStatus::Loaded(got) => assert_eq!(got.theme, ThemeChoice::Dark),
            LoadStatus::Defaulted { .. } => panic!("defaulted"),
        }
        let mode = fs::metadata(&path).unwrap().permissions().mode() & 0o777;
        assert_eq!(mode, 0o600);
    }

    #[test]
    fn malformed_preserves_file() {
        // T-036
        let dir = tempfile::tempdir().unwrap();
        let path = config_path(dir.path());
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(&path, "schema = 99\n").unwrap();
        match load(&path) {
            LoadStatus::Defaulted { preserved: true } => {}
            other => panic!("{other:?}"),
        }
        assert_eq!(fs::read_to_string(&path).unwrap(), "schema = 99\n");
    }

    #[test]
    fn interrupted_write_keeps_previous() {
        // T-037: rename is the commit point; a leftover tmp is not the config.
        let dir = tempfile::tempdir().unwrap();
        let path = config_path(dir.path());
        store(&path, &Settings::default()).unwrap();
        let tmp = path.with_extension("toml.tmp");
        fs::write(&tmp, "not valid").unwrap();
        match load(&path) {
            LoadStatus::Loaded(_) => {}
            LoadStatus::Defaulted { .. } => panic!("lost"),
        }
    }

    #[test]
    fn reset_only_own_file() {
        // T-082
        let dir = tempfile::tempdir().unwrap();
        let path = config_path(dir.path());
        store(&path, &Settings::default()).unwrap();
        let other = dir.path().join("other.txt");
        fs::write(&other, "keep").unwrap();
        reset(&path).unwrap();
        assert!(!path.exists());
        assert_eq!(fs::read_to_string(&other).unwrap(), "keep");
    }
}
