//! Desktop notifications via the freedesktop notification daemon.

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

fn has_notify_send() -> bool {
    static AVAILABLE: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *AVAILABLE.get_or_init(|| command_available("notify-send"))
}

fn has_zenity() -> bool {
    static AVAILABLE: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *AVAILABLE.get_or_init(|| command_available("zenity"))
}

/// Shows a desktop notification. Falls back to a zenity info dialog when
/// `notify-send` is not installed; silently does nothing on minimal systems.
///
/// The child is reaped on a short-lived worker thread so notifications never
/// block the UI and never leave zombie processes behind.
pub fn show_toast(title: &str, msg: &str) {
    if !has_notify_send() && !has_zenity() {
        return;
    }

    let title = title.to_string();
    let msg = msg.to_string();
    std::thread::spawn(move || {
        if has_notify_send() {
            let _ = Command::new("notify-send")
                .args(["--app-name=SupBoost", "--urgency=normal"])
                .arg(&title)
                .arg(&msg)
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .status();
        } else {
            let _ = Command::new("zenity")
                .args(["--info", "--title"])
                .arg(&title)
                .arg("--text")
                .arg(&msg)
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .status();
        }
    });
}
