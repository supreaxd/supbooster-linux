#!/usr/bin/env bash
# Builds a Debian package for the already-compiled Linux binary.
set -euo pipefail

SCRIPT_DIR="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd)"
ROOT_DIR="$(cd -- "${SCRIPT_DIR}/.." && pwd)"
cd "$ROOT_DIR"

if [[ "${1:-}" != "--no-build" ]]; then
    cargo build --release --locked
fi

BIN="target/release/supbooster"
if [[ ! -x "$BIN" ]]; then
    echo "error: $BIN not found; run without --no-build first" >&2
    exit 1
fi

VERSION="$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -n 1)"
if [[ -z "$VERSION" ]]; then
    echo "error: could not read version from Cargo.toml" >&2
    exit 1
fi

STAGE="$(mktemp -d)"
trap 'rm -rf "$STAGE"' EXIT

install -Dm755 "$BIN" "${STAGE}/usr/bin/supbooster"
install -Dm644 assets/icon.png \
    "${STAGE}/usr/share/icons/hicolor/256x256/apps/supbooster.png"
install -Dm644 packaging/supbooster.desktop \
    "${STAGE}/usr/share/applications/supbooster.desktop"
install -Dm644 README.md "${STAGE}/usr/share/doc/supbooster/README.md"
install -Dm644 README.tr.md "${STAGE}/usr/share/doc/supbooster/README.tr.md"
install -Dm644 README.ru.md "${STAGE}/usr/share/doc/supbooster/README.ru.md"
install -Dm644 CHANGELOG.md "${STAGE}/usr/share/doc/supbooster/CHANGELOG.md"
install -Dm644 LICENSE "${STAGE}/usr/share/doc/supbooster/copyright"

SIZE_KB="$(du -sk "${STAGE}" | cut -f1)"
mkdir -p "${STAGE}/DEBIAN"
cat >"${STAGE}/DEBIAN/control" <<EOF
Package: supbooster
Version: ${VERSION}
Section: games
Priority: optional
Architecture: amd64
Installed-Size: ${SIZE_KB}
Maintainer: SupReaxD <supreaxd@users.noreply.github.com>
Homepage: https://github.com/supreaxd/supbooster-linux
Depends: libxkbcommon-x11-0, libxkbcommon0, libwayland-client0, libx11-6, libxcursor1, libxrandr2, libxi6, libgl1
Recommends: libayatana-appindicator3-1
Description: SupBoost - Steam game booster and inventory manager
 Native Linux Steam hour booster with automatic card-drop handling,
 inventory management, trading tools and Telegram/Discord notifications.
EOF

mkdir -p dist
OUT="${ROOT_DIR}/dist/supbooster_${VERSION}_amd64.deb"
dpkg-deb --build --root-owner-group "$STAGE" "$OUT" >/dev/null
if command -v sha256sum >/dev/null 2>&1; then
    (cd "$ROOT_DIR" && sha256sum "dist/$(basename "$OUT")" > "${OUT}.sha256")
fi

echo "Created:"
echo "  ${OUT}"
[[ -f "${OUT}.sha256" ]] && echo "  ${OUT}.sha256"
