#!/usr/bin/env bash
# Builds a portable x86_64 Linux release tarball.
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

STAGE="$(mktemp -d)"
trap 'rm -rf "$STAGE"' EXIT

install -Dm755 "$BIN" "${STAGE}/supbooster"
install -Dm644 assets/icon.png "${STAGE}/supbooster.png"
install -Dm644 packaging/supbooster.desktop "${STAGE}/supbooster.desktop"
install -Dm644 README.md "${STAGE}/README.md"
install -Dm644 LICENSE "${STAGE}/LICENSE"

OUT="${ROOT_DIR}/supbooster-linux-x86_64.tar.gz"
tar -C "$STAGE" -czf "$OUT" .
if command -v sha256sum >/dev/null 2>&1; then
    (cd "$ROOT_DIR" && sha256sum "$(basename "$OUT")" > "${OUT}.sha256")
fi

echo "Created:"
echo "  ${OUT}"
[[ -f "${OUT}.sha256" ]] && echo "  ${OUT}.sha256"
