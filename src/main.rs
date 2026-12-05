mod account_health;
mod app;
mod autostart;
mod crypto;
mod data;
mod debug_log;
mod discord;
mod file_dialog;
mod free_games;
mod http_client;
mod i18n;
mod inventory;
mod logger;
mod memory;
mod notifications;
mod paths;
mod ping;
mod qr_auth;
mod remote;
mod remote_host;
mod steam;
mod system_monitor;
mod system_priority;
mod telegram;
mod trade_rules;
mod tray;
mod ui;
mod updater;

use eframe::egui;

const APP_ICON_PNG: &[u8] = include_bytes!("../assets/icon.png");

fn main() -> eframe::Result<()> {
    crate::updater::cleanup_old_executable();
    let args: Vec<String> = std::env::args().collect();
    let config = crate::data::AppConfig::load();

    // Keep the XDG autostart entry pointing at this executable.
    crate::autostart::sync_autostart_on_startup(config.settings.start_minimized);

    let start_minimized =
        args.iter().any(|arg| arg == "--minimized" || arg == "--tray" || arg == "--background")
            || config.settings.start_minimized;

    let mut viewport = egui::ViewportBuilder::default()
        .with_title("SupBoost")
        .with_app_id("supbooster")
        .with_inner_size([1250.0, 770.0])
        .with_min_inner_size([890.0, 550.0])
        // Keep the custom title bar to match the Windows design. Dragging and
        // resizing are handled with egui viewport commands.
        .with_decorations(false)
        .with_window_level(if config.settings.always_on_top {
            egui::WindowLevel::AlwaysOnTop
        } else {
            egui::WindowLevel::Normal
        });

    if let Ok(icon) = eframe::icon_data::from_png_bytes(APP_ICON_PNG) {
        viewport = viewport.with_icon(icon);
    }

    // Do not create an invisible top-level window on Linux: without a
    // StatusNotifier host there would be no way to bring it back. The app
    // minimizes/hides itself on the first frame when a tray is available.
    let mut options = eframe::NativeOptions {
        viewport,
        ..Default::default()
    };

    // winit 0.30 cannot hide windows or apply always-on-top on Wayland. Under a
    // Wayland session XWayland is normally available, so prefer the X11
    // backend whenever a display is present; pure-Wayland sessions still fall
    // back to Wayland. Set SUPBOOSTER_BACKEND=wayland to opt out.
    #[cfg(target_os = "linux")]
    {
        let wayland_requested = std::env::var("SUPBOOSTER_BACKEND")
            .map(|backend| backend.eq_ignore_ascii_case("wayland"))
            .unwrap_or(false);
        if !wayland_requested && std::env::var_os("DISPLAY").is_some() {
            options.event_loop_builder = Some(Box::new(|builder| {
                use winit::platform::x11::EventLoopBuilderExtX11;
                builder.with_x11();
            }));
        }
    }

    eframe::run_native(
        "SupBoost",
        options,
        Box::new(|cc| {
            egui_extras::install_image_loaders(&cc.egui_ctx);

            // egui ships with Ubuntu-Light, Hack and NotoEmoji, which cover the
            // Latin, Cyrillic and emoji glyphs used by the UI. Users can drop
            // additional fonts into ~/.local/share/fonts and reload the app.
            cc.egui_ctx.tessellation_options_mut(|opts| {
                opts.feathering = true;
                opts.feathering_size_in_pixels = 1.0;
                opts.round_text_to_pixels = true;
            });

            Ok(Box::new(app::SteamBoosterApp::new(cc, start_minimized)))
        }),
    )
}
