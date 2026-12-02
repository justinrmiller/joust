#!/bin/sh
# Installs joust from this folder (an unpacked Linux release):
#
#   <prefix>/bin/joust
#   <prefix>/share/applications/joust.desktop               joust in the app menu
#   <prefix>/share/icons/hicolor/512x512/apps/joust.png     and its icon in the dock
#
# The prefix is ~/.local, for you alone. For everyone on the machine:
#
#   sudo PREFIX=/usr/local ./install.sh
#
# Run it again to update joust; `./install.sh --uninstall` removes the three files.
set -eu

here=$(cd "$(dirname "$0")" && pwd)
prefix=${PREFIX:-$HOME/.local}
bin="$prefix/bin/joust"
entry="$prefix/share/applications/joust.desktop"
icon="$prefix/share/icons/hicolor/512x512/apps/joust.png"

if [ "${1:-}" = "--uninstall" ]; then
    rm -f "$bin" "$entry" "$icon"
    echo "Removed joust from $prefix."
    exit 0
fi

mkdir -p "$prefix/bin" "$prefix/share/applications" "$(dirname "$icon")"
cp "$here/joust" "$bin"
chmod 755 "$bin"
cp "$here/joust.png" "$icon"
# Point the entry at the installed program: the app menu doesn't always have
# ~/.local/bin on its PATH.
sed "s|^Exec=joust\$|Exec=\"$bin\"|" "$here/joust.desktop" >"$entry"

echo "Installed $bin"
echo "joust is now in your app menu. Log out and back in if its icon doesn't show yet."
case ":$PATH:" in
*":$prefix/bin:"*) ;;
*) echo "To run joust from a terminal, add $prefix/bin to your PATH." ;;
esac
