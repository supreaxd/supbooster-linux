//! XDG base-directory helpers.
//!
//! SupBoost keeps user configuration (accounts, tokens, night-mode restore
//! state) under `$XDG_CONFIG_HOME/SupBoost` and regenerable data (logs,
//! inventory/price caches) under `$XDG_DATA_HOME/SupBoost`.

use std::path::PathBuf;

fn home_dir() -> PathBuf {
    std::env::var_os("HOME")
        .map(PathBuf::from)
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or_else(|| PathBuf::from("."))
}

fn xdg_dir(var: &str, fallback: &str) -> PathBuf {
    std::env::var_os(var)
        .map(PathBuf::from)
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or_else(|| home_dir().join(fallback))
}

/// `$XDG_CONFIG_HOME/SupBoost` (usually `~/.config/SupBoost`).
pub fn config_dir() -> PathBuf {
    xdg_dir("XDG_CONFIG_HOME", ".config").join("SupBoost")
}

/// `$XDG_DATA_HOME/SupBoost` (usually `~/.local/share/SupBoost`).
pub fn data_dir() -> PathBuf {
    xdg_dir("XDG_DATA_HOME", ".local/share").join("SupBoost")
}

/// Creates and returns the configuration directory.
pub fn ensure_config_dir() -> PathBuf {
    let dir = config_dir();
    let _ = std::fs::create_dir_all(&dir);
    dir
}

/// Creates and returns the data directory.
pub fn ensure_data_dir() -> PathBuf {
    let dir = data_dir();
    let _ = std::fs::create_dir_all(&dir);
    dir
}
