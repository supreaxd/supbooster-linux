# SupBoost for Linux

A native Linux port of [SupBoost / SteamHourBooster](https://github.com/supreaxd/SteamHourBooster).
The UI remains egui/eframe; the Windows platform layer has been replaced with
freedesktop/Linux equivalents.

The Windows build is still maintained in the original project and is not
affected by this repository.

## Features

- Multi-account Steam boosting with per-account schedules, game rotation,
  dynamic status titles, auto-reconnect and Steam Guard login.
- Inventory browser, My Listings, card drops, smart auto-sell, trade rules and
  auto-repricing with live Steam Community Market prices.
- Account health, live logs (CSV/TXT export), configuration backup/import/export
  and CSV exports.
- StatusNotifierItem tray icon, close-to-tray, always-on-top, compact mode and
  a borderless custom title bar.
- Night low-performance mode through `powerprofilesctl` (Power Profiles Daemon).
- Prevents automatic suspend during boosting with `systemd-inhibit`.
- Desktop notifications through `notify-send`.
- XDG autostart (`~/.config/autostart/supbooster.desktop`).
- Credentials encrypted with ChaCha20-Poly1305. The random key is stored in
  `~/.config/SupBoost/secret.key` with mode `0600`.
- **Mobile Connection (v1.5.3):** connect to the SupBoost Android app and
  control it from the desktop. Pair once with a six-digit code; the link is
  TLS 1.2+ with SHA-256 certificate pinning.
- **PC Connection (v1.5.4):** an optional TLS server so the Android app can
  control this PC (status, accounts, settings, logs and actions). Off by
  default; enable it in **Settings -> PC Connection**. **Account transfer:**
  the phone's **PC -> Accounts -> Import from PC** copies accounts with their
  Steam session tokens and Guard secrets (never passwords), so QR-only accounts
  keep boosting on the phone. **v1.5.5** adds `accounts.import`: **Export to
  PC** on the phone sends its accounts back to the PC, which adopts and starts
  them without passwords.

## Requirements

- Linux x86_64 with X11 or Wayland. The app prefers X11 (XWayland under a
  Wayland session) whenever `DISPLAY` is available; see
  [Display backend](#display-backend-x11--wayland).
- Rust stable and Cargo (install from <https://rustup.rs>).
- Build dependencies:

  **Debian / Ubuntu**
  ```bash
  sudo apt install build-essential pkg-config \
    libxkbcommon-dev libxkbcommon-x11-0 libwayland-dev libx11-dev \
    libxcursor-dev libxrandr-dev libxi-dev libgl1-mesa-dev
  ```

  **Fedora**
  ```bash
  sudo dnf install gcc gcc-c++ make pkgconf-pkg-config \
    libxkbcommon-devel libxkbcommon-x11 wayland-devel libX11-devel \
    libXcursor-devel libXrandr-devel libXi-devel mesa-libGL-devel
  ```

  **Arch Linux**
  ```bash
  sudo pacman -S base-devel pkgconf libxkbcommon libxkbcommon-x11 wayland \
    libx11 libxcursor libxrandr libxi mesa
  ```

- `libxkbcommon-x11-0` (Debian/Ubuntu), `libxkbcommon-x11` (Fedora/Arch) is
  required at runtime by the X11 backend. The install script checks for it.
- Optional runtime tools:
  - `zenity` or `kdialog` for native file dialogs.
  - `notify-send` for desktop notifications.
  - `powerprofilesctl` for night low-performance mode.
  - `systemd-inhibit` (systemd) for sleep prevention.

## Build and run

```bash
cargo build --release
./target/release/supbooster
```

For development:

```bash
cargo run
cargo test
```

## Install

The install script installs a per-user binary, icon and desktop entry:

```bash
./packaging/install.sh
```

It builds a release binary automatically if `target/release/supbooster` is
missing. Other options:

```bash
./packaging/install.sh --binary /path/to/supbooster
./packaging/install.sh --uninstall
```

Installed paths:

| What | Path |
| --- | --- |
| Binary | `~/.local/bin/supbooster` |
| Desktop entry | `~/.local/share/applications/supbooster.desktop` |
| Icon | `~/.local/share/icons/hicolor/256x256/apps/supbooster.png` |

Make sure `~/.local/bin` is in your `PATH`.

To build a portable tarball:

```bash
./packaging/build-release.sh
# -> supbooster-linux-x86_64.tar.gz + .sha256
```

### Debian / Ubuntu package (.deb)

```bash
./packaging/build-deb.sh
# -> dist/supbooster_1.5.5_amd64.deb
sudo apt install ./dist/supbooster_1.5.5_amd64.deb
```

Every GitHub release includes the source archive, the portable tarball and the
`.deb` package, so a normal install only needs:

```bash
sudo apt install ./supbooster_1.5.5_amd64.deb
```

## Display backend (X11 / Wayland)

On Linux the app prefers X11 whenever `DISPLAY` is set, including Wayland
sessions where XWayland is available. The winit Wayland backend cannot hide or
restore windows and ignores always-on-top requests, so close-to-tray, the tray
“Open SupBoost” action and always-on-top only work reliably through X11.

- Force Wayland anyway: `SUPBOOSTER_BACKEND=wayland supbooster`
- Pure Wayland without XWayland (no `DISPLAY`): the app starts on Wayland, but
  hiding the window and always-on-top are not available.

## Tray support

The tray uses StatusNotifierItem over D-Bus (`ksni`), so it works natively on
KDE Plasma and other SNI-aware desktops.

- **GNOME:** install the *AppIndicator and KStatusNotifierItem Support*
  extension.
- If no SNI host is available, the app detects that at startup and keeps the
  window in the taskbar. “Minimize to tray” falls back to a normal minimize so
  the window can never become unreachable.

## Where data is stored

| Data | Path |
| --- | --- |
| Config | `${XDG_CONFIG_HOME:-~/.config}/SupBoost/booster_config.json` |
| Encryption key | `${XDG_CONFIG_HOME:-~/.config}/SupBoost/secret.key` (`0600`) |
| Logs | `${XDG_DATA_HOME:-~/.local/share}/SupBoost/logs/` |
| Caches | `${XDG_DATA_HOME:-~/.local/share}/SupBoost/` |
| Autostart | `${XDG_CONFIG_HOME:-~/.config}/autostart/supbooster.desktop` |

Configs and DPAPI-encrypted credentials from the Windows build are not
compatible. Re-enter account credentials after moving to Linux.

## Windows → Linux mapping

| Windows | Linux |
| --- | --- |
| DPAPI credential encryption | ChaCha20-Poly1305 with a `0600` key file |
| Registry / Task Scheduler autostart | XDG `~/.config/autostart` entry |
| `powercfg` night power plan | `powerprofilesctl set power-saver` with restore |
| `SetThreadExecutionState` | `systemd-inhibit --mode=block sleep infinity` |
| `Shell_NotifyIcon` tray | StatusNotifierItem via `ksni` |
| `IFileDialog` | `zenity` / `kdialog` |
| MessageBox notifications | `notify-send` (or a zenity info dialog) |
| DWM acrylic / HyperGlass | solid themed surface (HyperGlass fallback) |
| In-place `.exe` updater | disabled; update with `packaging/install.sh` or packages |

## Notes and limitations

- HyperGlass compositor blur is Windows-only. The theme keeps its tint and
  contrast controls but renders on a solid surface.
- The in-app updater is disabled. Release updates are performed by replacing
  the installed binary (the install script does this) or through a distribution
  package.
- Global hotkeys are limited to the focused application window (for example
  `Ctrl+Q` to close/minimize). Wayland does not expose global hotkeys to
  ordinary applications.
- Steam automation can violate the Steam Subscriber Agreement. Use at your own
  risk. This project is not affiliated with Valve Corporation.

## CI

`.github/workflows/linux.yml` builds and tests on Ubuntu 24.04 and uploads a
release tarball artifact.

## License

MIT. See [LICENSE](LICENSE).
