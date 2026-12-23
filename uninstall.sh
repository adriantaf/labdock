#!/bin/sh
# labdock uninstaller
set -eu

AUTOSTART="${XDG_CONFIG_HOME:-$HOME/.config}/labwc/autostart"

pkill -x labdock || true
rm -f "$HOME/.local/bin/labdock"
if [ -f "$AUTOSTART" ]; then
    sed -i '/# labdock$/d' "$AUTOSTART"
fi

echo "labdock uninstalled."