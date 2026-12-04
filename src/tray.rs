//! StatusNotifierItem (KDE/freedesktop) system tray via `ksni`.
//!
//! `ksni` speaks D-Bus directly, so the Linux build has no GTK or
//! libappindicator dependency. Desktops without a StatusNotifier host simply
//! keep the normal window and skip tray integration.

use std::sync::mpsc::{channel, Receiver, Sender};
use std::sync::{Arc, Mutex};

use eframe::egui;
use ksni::blocking::{Handle, TrayMethods};
use ksni::menu::{MenuItem, StandardItem};
use ksni::{Icon, ToolTip};

use crate::data::{Account, AccountStatus};

const TRAY_ICON_RGBA: &[u8] = include_bytes!("../assets/icon_32.rgba");

/// No Win32 window handle exists on Linux. Kept so call sites remain
/// platform-neutral.
pub fn register_window_hwnd(_hwnd: isize) {}

/// Window visibility is controlled through egui viewport commands.
pub fn restore_and_focus_app_window() {}

/// Window visibility is controlled through egui viewport commands.
pub fn hide_app_window_to_tray() {}

/// Window visibility is controlled through egui viewport commands.
pub fn minimize_app_window() {}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TrayAction {
    OpenWindow,
    StartAll,
    StopAll,
    Quit,
}

fn tray_icons() -> Vec<Icon> {
    static ICONS: std::sync::OnceLock<Vec<Icon>> = std::sync::OnceLock::new();
    ICONS
        .get_or_init(|| {
            // assets/icon_32.rgba is RGBA; StatusNotifierItem wants ARGB.
            let mut data = TRAY_ICON_RGBA.to_vec();
            for pixel in data.chunks_exact_mut(4) {
                pixel.rotate_right(1);
            }
            vec![Icon {
                width: 32,
                height: 32,
                data,
            }]
        })
        .clone()
}

struct LinuxTray {
    tx: Sender<TrayAction>,
    ctx: egui::Context,
    tooltip: String,
}

impl LinuxTray {
    fn send(&self, action: TrayAction) {
        let _ = self.tx.send(action);
        self.ctx.request_repaint();
    }
}

impl ksni::Tray for LinuxTray {
    fn id(&self) -> String {
        "supbooster".to_string()
    }

    fn title(&self) -> String {
        "SupBoost".to_string()
    }

    fn icon_name(&self) -> String {
        "supbooster".to_string()
    }

    fn icon_pixmap(&self) -> Vec<Icon> {
        tray_icons()
    }

    fn tool_tip(&self) -> ToolTip {
        ToolTip {
            title: "SupBoost".to_string(),
            description: self.tooltip.clone(),
            ..Default::default()
        }
    }

    fn activate(&mut self, _x: i32, _y: i32) {
        self.send(TrayAction::OpenWindow);
    }

    fn menu(&self) -> Vec<MenuItem<Self>> {
        let mut items = Vec::new();

        let tx = self.tx.clone();
        let ctx = self.ctx.clone();
        items.push(
            StandardItem {
                label: "Open SupBoost".to_string(),
                activate: Box::new(move |_| {
                    let _ = tx.send(TrayAction::OpenWindow);
                    ctx.request_repaint();
                }),
                ..Default::default()
            }
            .into(),
        );

        let tx = self.tx.clone();
        let ctx = self.ctx.clone();
        items.push(
            StandardItem {
                label: "Start All Boosting".to_string(),
                activate: Box::new(move |_| {
                    let _ = tx.send(TrayAction::StartAll);
                    ctx.request_repaint();
                }),
                ..Default::default()
            }
            .into(),
        );

        let tx = self.tx.clone();
        let ctx = self.ctx.clone();
        items.push(
            StandardItem {
                label: "Stop All Boosting".to_string(),
                activate: Box::new(move |_| {
                    let _ = tx.send(TrayAction::StopAll);
                    ctx.request_repaint();
                }),
                ..Default::default()
            }
            .into(),
        );

        items.push(MenuItem::Separator);

        let tx = self.tx.clone();
        let ctx = self.ctx.clone();
        items.push(
            StandardItem {
                label: "Exit".to_string(),
                activate: Box::new(move |_| {
                    let _ = tx.send(TrayAction::Quit);
                    ctx.request_repaint();
                }),
                ..Default::default()
            }
            .into(),
        );

        items
    }
}

pub struct TrayManager {
    handle: Handle<LinuxTray>,
    rx: Mutex<Receiver<TrayAction>>,
    last_tooltip: String,
}

impl TrayManager {
    pub fn new(ctx: &egui::Context) -> Option<Self> {
        let (tx, rx) = channel();
        let initial_tooltip = "SupBoost - Active".to_string();
        let tray = LinuxTray {
            tx,
            ctx: ctx.clone(),
            tooltip: initial_tooltip.clone(),
        };

        match tray.spawn() {
            Ok(handle) => Some(Self {
                handle,
                rx: Mutex::new(rx),
                last_tooltip: initial_tooltip,
            }),
            Err(e) => {
                crate::logger::log_warn(&format!(
                    "System tray unavailable ({e}). The window will stay visible; \
                     install a StatusNotifierItem host (for GNOME, the AppIndicator extension)."
                ));
                None
            }
        }
    }

    pub fn update_status(&mut self, accounts: &[Arc<Mutex<Account>>]) {
        let mut boosting = Vec::new();
        let mut awaiting_guard = Vec::new();
        let mut idle_count = 0;

        for acc in accounts {
            if let Ok(a) = acc.lock() {
                match &a.status {
                    AccountStatus::Boosting => boosting.push(a.username.clone()),
                    AccountStatus::AwaitingSteamGuard { .. } => awaiting_guard.push(a.username.clone()),
                    _ => idle_count += 1,
                }
            }
        }

        let mut lines = Vec::new();
        lines.push("SupBoost".to_string());

        if !boosting.is_empty() {
            let names = boosting.join(", ");
            lines.push(format!("Active ({}): {}", boosting.len(), names));
        } else {
            lines.push(format!("Idle ({} accounts)", idle_count));
        }

        if !awaiting_guard.is_empty() {
            lines.push(format!("Guard: {}", awaiting_guard.join(", ")));
        }

        let mut tooltip = lines.join("\n");
        if tooltip.chars().count() > 120 {
            tooltip = tooltip.chars().take(117).collect::<String>() + "...";
        }

        if tooltip != self.last_tooltip {
            let new_tooltip = tooltip.clone();
            self.handle.update(move |tray| {
                tray.tooltip = new_tooltip;
            });
            self.last_tooltip = tooltip;
        }
    }

    pub fn poll_events(&self) -> Option<TrayAction> {
        self.rx.lock().ok()?.try_recv().ok()
    }
}
