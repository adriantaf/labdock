#!/bin/sh
# labdock installer - https://github.com/adriantaf/labdock
set -eu

cd "$(dirname "$0")"

BIN="$HOME/.local/bin/labdock"
CONFIG="${XDG_CONFIG_HOME:-$HOME/.config}/labwc"
AUTOSTART="$CONFIG/autostart"

if ! command -v cargo >/dev/null 2>&1; then
    echo "cargo not found. Install Rust 1.85+ from https://rustup.rs" >&2
    exit 1
fi

cargo build --release --locked
install -Dm755 "${CARGO_TARGET_DIR:-target}/release/labdock" "$BIN"

mkdir -p "$CONFIG"

if [ ! -e "$AUTOSTART" ] && [ -f /etc/xdg/labwc/autostart ] &&
    ! pgrep -af labwc | grep -Eq -- ' (-m|--merge-config)( |$)'; then
    cp /etc/xdg/labwc/autostart "$AUTOSTART"
fi

if ! grep -q '# labdock$' "$AUTOSTART" 2>/dev/null; then
    printf '\n"%s" >/dev/null 2>&1 & # labdock\n' "$BIN" >>"$AUTOSTART"
fi

echo "labdock installed in $BIN"
echo "Log out and back in to start it."