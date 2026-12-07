//! User settings stored as TOML in the platform config directory.
//!
//! Windows: `%APPDATA%\robotcraft\config\settings.toml`. Linux: `$XDG_CONFIG_HOME/robotcraft`.
//! macOS: `~/Library/Application Support/robotcraft`. No machine-specific default paths
//! live in the code: anything the user has not set stays unset.

use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

pub const NORI_URDF_ENV: &str = "ROBOTCRAFT_NORI_URDF";
pub const SETTINGS_FILE_ENV: &str = "ROBOTCRAFT_SETTINGS_FILE";

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Settings {
    /// URDF the studio and `urdf_pose` load when no path is given.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub nori_urdf: Option<PathBuf>,
}

/// `ROBOTCRAFT_SETTINGS_FILE`, else the platform config dir. `None` when the OS reports no
/// home directory.
pub fn settings_path() -> Option<PathBuf> {
    if let Ok(value) = std::env::var(SETTINGS_FILE_ENV) {
        if !value.trim().is_empty() {
            return Some(PathBuf::from(value.trim()));
        }
    }
    directories::ProjectDirs::from("", "", "robotcraft")
        .map(|dirs| dirs.config_dir().join("settings.toml"))
}

pub fn parse_settings(text: &str) -> Result<Settings, String> {
    toml::from_str(text).map_err(|err| format!("settings toml: {err}"))
}

pub fn load_from(path: &Path) -> Result<Settings, String> {
    match std::fs::read_to_string(path) {
        Ok(text) => parse_settings(&text),
        Err(err) if err.kind() == std::io::ErrorKind::NotFound => Ok(Settings::default()),
        Err(err) => Err(format!("read {}: {err}", path.display())),
    }
}

/// Missing or unreadable file gives defaults; the caller never sees a made-up value.
pub fn load() -> Settings {
    settings_path()
        .and_then(|path| load_from(&path).ok())
        .unwrap_or_default()
}

pub fn save_to(path: &Path, settings: &Settings) -> Result<(), String> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)
            .map_err(|err| format!("create {}: {err}", parent.display()))?;
    }
    let text = toml::to_string_pretty(settings).map_err(|err| format!("settings toml: {err}"))?;
    std::fs::write(path, text).map_err(|err| format!("write {}: {err}", path.display()))
}

pub fn save(settings: &Settings) -> Result<PathBuf, String> {
    let path = settings_path().ok_or_else(|| "no config directory on this system".to_string())?;
    save_to(&path, settings)?;
    Ok(path)
}

/// Env first, then a non-empty setting.
pub fn resolve_nori_urdf(env_value: Option<&str>, settings: &Settings) -> Option<PathBuf> {
    match env_value.map(str::trim) {
        Some(value) if !value.is_empty() => Some(PathBuf::from(value)),
        _ => settings
            .nori_urdf
            .as_ref()
            .filter(|path| !path.as_os_str().is_empty())
            .cloned(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn env_wins_over_settings() {
        let settings = Settings {
            nori_urdf: Some(PathBuf::from("from_settings.urdf")),
        };
        assert_eq!(
            resolve_nori_urdf(Some(" from_env.urdf "), &settings),
            Some(PathBuf::from("from_env.urdf"))
        );
        assert_eq!(
            resolve_nori_urdf(Some(""), &settings),
            Some(PathBuf::from("from_settings.urdf"))
        );
    }

    #[test]
    fn nothing_configured_means_none() {
        assert_eq!(resolve_nori_urdf(None, &Settings::default()), None);
        let empty = Settings {
            nori_urdf: Some(PathBuf::new()),
        };
        assert_eq!(resolve_nori_urdf(None, &empty), None);
    }

    #[test]
    fn settings_round_trip_through_a_file() {
        let dir = std::env::temp_dir().join(format!("robotcraft-settings-{}", std::process::id()));
        let path = dir.join("settings.toml");
        let settings = Settings {
            nori_urdf: Some(PathBuf::from("robots/nori.urdf")),
        };
        assert!(save_to(&path, &settings).is_ok());
        assert_eq!(load_from(&path), Ok(settings));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn missing_file_gives_defaults_and_bad_toml_errors() {
        let missing = std::env::temp_dir().join("robotcraft-no-such-dir-xyz/settings.toml");
        assert_eq!(load_from(&missing), Ok(Settings::default()));
        assert!(parse_settings("nori_urdf = [").is_err());
    }
}
