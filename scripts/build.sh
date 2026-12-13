#!/usr/bin/env bash
set -euo pipefail

TARGET="${1:?Usage: $0 <target-triple>}"
VERSION="${TMJ_VERSION:-0.0.0}"

cargo build --release --locked --target "$TARGET" -p tmj_terminal -p tmj_wgpu

STAGING="staging/${TARGET}"
mkdir -p "$STAGING"
cp "target/${TARGET}/release/tmj_terminal" "$STAGING/"
cp "target/${TARGET}/release/tmj_wgpu" "$STAGING/"
cp README.md "$STAGING/"
cp LICENSE "$STAGING/"

# Ship the Steam runtime library next to the binaries; the executable is linked
# with an $ORIGIN rpath, so this is where the loader will look for it.
STEAM_LIB="$(find "target/${TARGET}/release/build" \
    -path '*/steamworks-sys*/out/libsteam_api.so' -print -quit 2>/dev/null || true)"
if [[ -n "$STEAM_LIB" ]]; then
    cp "$STEAM_LIB" "$STAGING/"
else
    echo "warning: libsteam_api.so not found under target/${TARGET}/release/build" >&2
fi

echo "Staged to ${STAGING}/"
