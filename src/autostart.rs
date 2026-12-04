use std::path::{Path, PathBuf};

/// `~/.config/autostart/supbooster.desktop`
fn autostart_path() -> PathBuf {
    crate::paths::config_dir()
        .parent()
        .map(|p| p.join("autostart"))
        .unwrap_or_else(|| crate::paths::config_dir())
        .join("supbooster.desktop")
}

pub fn get_exe_path() -> PathBuf {
    std::env::current_exe().unwrap_or_else(|_| PathBuf::from("supbooster"))
}

/// Escapes a path for the `Exec=` key of a Desktop Entry file.
///
/// The Desktop Entry spec requires double-quoting arguments that contain
/// spaces, and escaping backslashes, double quotes, backticks and `$`.
fn desktop_exec(path: &Path) -> String {
    let escaped = path
        .to_string_lossy()
        .replace('\\', "\\\\")
        .replace('"', "\\\"")
        .replace('`', "\\`")
        .replace('$', "\\$");
    format!("\"{}\"", escaped)
}

fn desktop_contents(start_minimized: bool) -> String {
    let exec = if start_minimized {
        format!("{} --minimized", desktop_exec(&get_exe_path()))
    } else {
        desktop_exec(&get_exe_path())
    };
    format!(
        "[Desktop Entry]\n\
         Type=Application\n\
         Version=1.0\n\
         Name=SupBoost\n\
         Comment=Steam game boosting and inventory manager\n\
         Exec={exec}\n\
         Icon=supbooster\n\
         Terminal=false\n\
         Categories=Utility;Game;\n\
         StartupNotify=false\n\
         X-GNOME-Autostart-enabled=true\n",
    )
}

pub fn is_autostart_enabled() -> bool {
    autostart_path().is_file()
}

pub fn set_autostart(enable: bool, start_minimized: bool) -> Result<(), String> {
    let path = autostart_path();
    if enable {
        let dir = path
            .parent()
            .ok_or_else(|| "cannot resolve the autostart directory".to_string())?;
        std::fs::create_dir_all(dir).map_err(|e| format!("cannot create {}: {e}", dir.display()))?;
        let tmp = path.with_extension("desktop.tmp");
        std::fs::write(&tmp, desktop_contents(start_minimized))
            .map_err(|e| format!("cannot write {}: {e}", tmp.display()))?;
        std::fs::rename(&tmp, &path)
            .map_err(|e| format!("cannot install {}: {e}", path.display()))?;
    } else if path.exists() {
        std::fs::remove_file(&path)
            .map_err(|e| format!("cannot remove {}: {e}", path.display()))?;
    }
    Ok(())
}

fn desktop_exec_path() -> Option<PathBuf> {
    let content = std::fs::read_to_string(autostart_path()).ok()?;
    let line = content.lines().find_map(|line| line.strip_prefix("Exec="))?;
    let line = line.trim();
    let raw = if let Some(rest) = line.strip_prefix('"') {
        rest.split('"').next()?
    } else {
        line.split_whitespace().next()?
    };
    if raw.is_empty() {
        None
    } else {
        Some(PathBuf::from(raw))
    }
}

/// Keeps the XDG autostart entry pointing at the executable that is actually
/// running. The entry is only rewritten when the recorded executable no longer
/// exists, so running a debug build cannot hijack an installed autostart entry.
pub fn sync_autostart_on_startup(start_minimized: bool) {
    if !is_autostart_enabled() {
        return;
    }
    if desktop_exec_path().map(|path| path.is_file()).unwrap_or(false) {
        return;
    }
    match set_autostart(true, start_minimized) {
        Ok(()) => crate::logger::log_info(&format!(
            "Autostart: XDG entry synced to {}.",
            get_exe_path().display()
        )),
        Err(e) => crate::logger::log_warn(&format!(
            "Autostart: could not sync the XDG entry: {e}"
        )),
    }
}
