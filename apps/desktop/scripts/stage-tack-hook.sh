#!/bin/sh
# Builds `tack-hook` (release) and stages it as the app's sidecar
# (`tauri.bundle.conf.json` → `bundle.externalBin`): `src-tauri/binaries/tack-hook-<target triple>`,
# which the bundler installs beside the app's executable, where the app looks for it
# (`activity.rs`): `/usr/bin/tack-hook` in the `.deb` and the AppImage,
# `Contents/MacOS/tack-hook` in the macOS `.app`, `tack-hook.exe` in the Windows install folder.
#
# Run by `tauri build` (`beforeBuildCommand`). It builds for the same target as the app:
# `TAURI_ENV_TARGET_TRIPLE` (set by the Tauri CLI), else the host. A universal macOS build
# (`universal-apple-darwin`) gets both architectures' programs, which the app's build script copies,
# and the two joined by `lipo`, which the bundler puts in the `.app`. A Windows target's program
# is `tack-hook.exe`, staged as `tack-hook-<triple>.exe` (the bundler's name for it).
set -eu

desktop=$(cd "$(dirname "$0")/.." && pwd)
root=$(cd "$desktop/../.." && pwd)
target_dir=${CARGO_TARGET_DIR:-$root/target}
binaries=$desktop/src-tauri/binaries

triple=${TAURI_ENV_TARGET_TRIPLE:-}
if [ -z "$triple" ]; then
	triple=$(rustc -vV | sed -n 's/^host: //p')
fi

# Builds for $1 and stages the program as `tack-hook-$1` (with `.exe` for Windows).
stage() {
	case $1 in
	*-windows-*) exe=.exe ;;
	*) exe= ;;
	esac
	cargo build --release --locked --manifest-path "$root/Cargo.toml" -p tack-hook --target "$1"
	built=$target_dir/$1/release/tack-hook$exe
	mkdir -p "$binaries"
	cp "$built" "$binaries/tack-hook-$1$exe"
	chmod 0755 "$binaries/tack-hook-$1$exe"
	echo "staged $built -> src-tauri/binaries/tack-hook-$1$exe"
}

if [ "$triple" = universal-apple-darwin ]; then
	stage aarch64-apple-darwin
	stage x86_64-apple-darwin
	lipo -create "$binaries/tack-hook-aarch64-apple-darwin" "$binaries/tack-hook-x86_64-apple-darwin" \
		-output "$binaries/tack-hook-$triple"
	chmod 0755 "$binaries/tack-hook-$triple"
	echo "staged src-tauri/binaries/tack-hook-$triple (lipo)"
else
	stage "$triple"
fi
