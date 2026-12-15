#!/bin/sh
# Renders the app's icons (`src-tauri/icons/*.png`) from their two sources, with the Tauri CLI:
# - `tack-ide.svg`: the logo, for 48 px and up;
# - `tack-ide-small.svg`: the same shapes, larger and on whole pixels, for up to 32 px (and for a
#   favicon).
# Run it after changing either (`pnpm icons`) and commit the PNGs.
set -eu

desktop=$(cd "$(dirname "$0")/.." && pwd)
icons=$desktop/src-tauri/icons
out=$(mktemp -d)
trap 'rm -r "$out"' EXIT

render() {
	source=$1
	shift
	for size in "$@"; do set -- "$@" -p "$size"; shift; done
	pnpm -C "$desktop" tauri icon "$icons/$source" -o "$out" "$@"
}
render tack-ide-small.svg 16 24 32
render tack-ide.svg 48 64 128 256 512

for size in 16 24 32 48 64 128 256; do
	cp "$out/${size}x$size.png" "$icons/"
done
cp "$out/512x512.png" "$icons/icon.png"
