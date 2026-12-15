#!/bin/sh
# Opt-in, for development: gives the dock the app's icon while it runs with `pnpm dev`.
#
#   pnpm desktop-entry install   writes the two files below
#   pnpm desktop-entry remove    deletes them
#
#   $XDG_DATA_HOME/applications/tack-ide.desktop                     (default ~/.local/share)
#   $XDG_DATA_HOME/icons/hicolor/scalable/apps/tack-ide-dev.svg
#
# A dock takes a window's icon from the desktop entry that names its app id, and a development
# run installs none. `StartupWMClass` is `window_identity::APP_ID` (checked by a test). The entry
# starts the debug build, which needs the dev server of `pnpm dev`: it is there for the icon.
# With the `.deb` installed too, remove it: both entries name the same windows.
set -eu

app_id=tack-ide
# In the entry the script writes, so it never overwrites or deletes another one.
mark=X-TackIDE-Development=true

desktop=$(cd "$(dirname "$0")/.." && pwd)
root=$(cd "$desktop/../.." && pwd)
data=${XDG_DATA_HOME:-$HOME/.local/share}
binary=${CARGO_TARGET_DIR:-$root/target}/debug/tack-ide
entry=$data/applications/$app_id.desktop
icon=$data/icons/hicolor/scalable/apps/$app_id-dev.svg

fail() {
	echo "dev-desktop-entry: $1" >&2
	exit 1
}

if [ -e "$entry" ] && ! grep -qxF "$mark" "$entry"; then
	fail "$entry was not written by this script; left as it is"
fi

case "${1:-}" in
install)
	case "$binary" in
	*[\"\`\$\\%]*) fail "a desktop entry cannot start a path with \" \` \$ \\ or %: $binary" ;;
	/*) ;;
	*) fail "CARGO_TARGET_DIR must be an absolute path: $binary" ;;
	esac
	mkdir -p "$(dirname "$entry")" "$(dirname "$icon")"
	cp "$desktop/src-tauri/icons/tack-ide.svg" "$icon"
	cat >"$entry" <<EOF
[Desktop Entry]
Type=Application
Name=Tack IDE (development)
Exec="$binary"
Icon=$icon
StartupWMClass=$app_id
Terminal=false
Categories=Development;
$mark
EOF
	echo "wrote $entry"
	echo "wrote $icon"
	echo "restart the app to see its icon in the dock"
	;;
remove)
	rm -f "$entry" "$icon"
	echo "removed $entry"
	echo "removed $icon"
	;;
*) fail "usage: pnpm desktop-entry install|remove" ;;
esac
