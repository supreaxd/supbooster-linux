#!/usr/bin/env bash
# Per-user installer for SupBoost on Linux.
set -euo pipefail

SCRIPT_DIR="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd)"
ROOT_DIR="$(cd -- "${SCRIPT_DIR}/.." && pwd)"

APP_BIN="supbooster"
APP_TITLE="SupBoost"
BIN_DIR="${XDG_BIN_HOME:-$HOME/.local/bin}"
DATA_HOME="${XDG_DATA_HOME:-$HOME/.local/share}"
CONFIG_HOME="${XDG_CONFIG_HOME:-$HOME/.config}"
ICON_DIR="${DATA_HOME}/icons/hicolor/256x256/apps"
APP_DIR="${DATA_HOME}/applications"
BIN_SRC="${ROOT_DIR}/target/release/${APP_BIN}"
DO_UNINSTALL=0

usage() {
    cat <<EOF
Usage: $0 [--binary PATH] [--uninstall]

  --binary PATH   Install this executable instead of target/release/${APP_BIN}.
  --uninstall     Remove the binary, desktop entry, icon and autostart entry.
  -h, --help      Show this help.

Installs to:
  ${BIN_DIR}/${APP_BIN}
  ${APP_DIR}/${APP_BIN}.desktop
  ${ICON_DIR}/${APP_BIN}.png
EOF
}

while (($#)); do
    case "$1" in
        --uninstall)
            DO_UNINSTALL=1
            shift
            ;;
        --binary)
            BIN_SRC="${2:?--binary needs a path}"
            shift 2
            ;;
        -h|--help)
            usage
            exit 0
            ;;
        *)
            echo "Unknown option: $1" >&2
            usage >&2
            exit 1
            ;;
    esac
done

update_caches() {
    if command -v update-desktop-database >/dev/null 2>&1; then
        update-desktop-database "$APP_DIR" >/dev/null 2>&1 || true
    fi
    if command -v gtk-update-icon-cache >/dev/null 2>&1; then
        gtk-update-icon-cache -f -t "${DATA_HOME}/icons/hicolor" >/dev/null 2>&1 || true
    fi
}

if ((DO_UNINSTALL)); then
    rm -f \
        "${BIN_DIR}/${APP_BIN}" \
        "${APP_DIR}/${APP_BIN}.desktop" \
        "${ICON_DIR}/${APP_BIN}.png" \
        "${CONFIG_HOME}/autostart/${APP_BIN}.desktop"
    update_caches
    echo "Removed ${APP_TITLE}."
    echo "User configuration in ${CONFIG_HOME}/SupBoost was left untouched."
    exit 0
fi

# winit loads this at runtime; without it the binary panics before any window
# can be created. It is a separate package on most distributions.
if command -v ldconfig >/dev/null 2>&1; then
    if ! ldconfig -p 2>/dev/null | grep -q 'libxkbcommon-x11.so'; then
        echo "warning: libxkbcommon-x11 is missing; SupBoost will not start." >&2
        echo "  Debian/Ubuntu: sudo apt install libxkbcommon-x11-0" >&2
        echo "  Fedora:        sudo dnf install libxkbcommon-x11" >&2
        echo "  Arch:          sudo pacman -S libxkbcommon-x11" >&2
    fi
fi

if [[ ! -x "$BIN_SRC" ]]; then
    echo "Release binary not found; building ${APP_TITLE}..."
    (cd "$ROOT_DIR" && cargo build --release --locked)
fi

if [[ ! -x "$BIN_SRC" ]]; then
    echo "error: $BIN_SRC is not executable" >&2
    exit 1
fi

install -Dm755 "$BIN_SRC" "${BIN_DIR}/${APP_BIN}"
install -Dm644 "${ROOT_DIR}/assets/icon.png" "${ICON_DIR}/${APP_BIN}.png"

# Escape backslashes and quotes for a quoted Exec= argument.
exec_escaped="$(printf '%s' "${BIN_DIR}/${APP_BIN}" | sed 's/\\/\\\\/g; s/"/\\"/g')"

desktop_tmp="$(mktemp)"
trap 'rm -f "$desktop_tmp"' EXIT
cat >"$desktop_tmp" <<EOF
[Desktop Entry]
Type=Application
Version=1.0
Name=${APP_TITLE}
GenericName=Steam Booster
Comment=Steam game boosting and inventory manager
Exec="${exec_escaped}"
Icon=${APP_BIN}
Terminal=false
Categories=Utility;Game;
Keywords=steam;boost;inventory;
StartupNotify=false
StartupWMClass=${APP_BIN}
EOF

install -Dm644 "$desktop_tmp" "${APP_DIR}/${APP_BIN}.desktop"
update_caches

echo "Installed ${APP_TITLE}:"
echo "  binary:  ${BIN_DIR}/${APP_BIN}"
echo "  desktop: ${APP_DIR}/${APP_BIN}.desktop"
echo "  icon:    ${ICON_DIR}/${APP_BIN}.png"
case ":${PATH}:" in
    *":${BIN_DIR}:"*) ;;
    *) echo "Add ${BIN_DIR} to PATH to launch '${APP_BIN}' from a terminal." ;;
esac
