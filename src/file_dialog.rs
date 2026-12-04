//! File pickers backed by zenity (GNOME) or kdialog (KDE).
//!
//! Both tools are optional; when neither is installed the picker returns
//! `None` so callers can fall back to a text field instead of failing.

use std::path::PathBuf;
use std::process::{Command, Stdio};

fn command_available(program: &str) -> bool {
    Command::new(program)
        .arg("--version")
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .map(|status| status.success())
        .unwrap_or(false)
}

fn has_zenity() -> bool {
    static AVAILABLE: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *AVAILABLE.get_or_init(|| command_available("zenity"))
}

fn has_kdialog() -> bool {
    static AVAILABLE: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *AVAILABLE.get_or_init(|| command_available("kdialog"))
}

fn patterns(extension: &str) -> String {
    extension
        .split(';')
        .map(|part| {
            let clean = part.trim().trim_start_matches("*.");
            if clean.is_empty() {
                "*".to_string()
            } else {
                format!("*.{clean}")
            }
        })
        .collect::<Vec<_>>()
        .join(" ")
}

fn first_extension(extension: &str) -> String {
    extension
        .split(';')
        .next()
        .unwrap_or(extension)
        .trim()
        .trim_start_matches("*.")
        .to_string()
}

fn output_path(output: std::process::Output) -> Option<PathBuf> {
    if !output.status.success() {
        return None;
    }
    let text = String::from_utf8_lossy(&output.stdout).trim().to_string();
    if text.is_empty() {
        None
    } else {
        Some(PathBuf::from(text))
    }
}

/// Opens a native "Open File" dialog. Returns `None` if cancelled or if no
/// supported dialog tool is installed.
pub fn pick_open_file(title: &str, filter_label: &str, extension: &str) -> Option<PathBuf> {
    if has_zenity() {
        let filter = format!("{filter_label} | {}", patterns(extension));
        let output = Command::new("zenity")
            .args(["--file-selection", "--title", title, "--file-filter", &filter])
            .output()
            .ok()?;
        return output_path(output);
    }

    if has_kdialog() {
        let filter = patterns(extension);
        let output = Command::new("kdialog")
            .args(["--getopenfilename", ".", &filter])
            .output()
            .ok()?;
        return output_path(output);
    }

    crate::logger::log_warn(
        "File dialog unavailable: install zenity or kdialog to browse for files.",
    );
    None
}

/// Opens a native "Save File" dialog. Returns `None` if cancelled or if no
/// supported dialog tool is installed.
pub fn pick_save_file(
    title: &str,
    default_name: &str,
    filter_label: &str,
    extension: &str,
) -> Option<PathBuf> {
    let ext = first_extension(extension);
    let suggested = if default_name.contains('.') || ext.is_empty() {
        default_name.to_string()
    } else {
        format!("{default_name}.{ext}")
    };

    if has_zenity() {
        let filter = format!("{filter_label} | {}", patterns(extension));
        let output = Command::new("zenity")
            .args([
                "--file-selection",
                "--save",
                "--confirm-overwrite",
                "--title",
                title,
                "--filename",
                &suggested,
                "--file-filter",
                &filter,
            ])
            .output()
            .ok()?;
        return output_path(output);
    }

    if has_kdialog() {
        let filter = patterns(extension);
        let output = Command::new("kdialog")
            .args(["--getsavefilename", &suggested, &filter])
            .output()
            .ok()?;
        return output_path(output);
    }

    crate::logger::log_warn(
        "File dialog unavailable: install zenity or kdialog to choose a save location.",
    );
    None
}
