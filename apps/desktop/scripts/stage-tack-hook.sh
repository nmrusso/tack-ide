#!/bin/sh
# Builds `tack-hook` (release) and stages it at `src-tauri/binaries/tack-hook`, where the
# bundler picks it up: the `.deb` and the AppImage install it as `/usr/bin/tack-hook`, next to
# the app's executable, which is where the app looks for it (`activity.rs`).
#
# Run by `tauri build` (`beforeBuildCommand`). It builds for the same target as the app:
# `TAURI_ENV_TARGET_TRIPLE` (set by the Tauri CLI), else the host.
set -eu

desktop=$(cd "$(dirname "$0")/.." && pwd)
root=$(cd "$desktop/../.." && pwd)
target_dir=${CARGO_TARGET_DIR:-$root/target}

if [ -n "${TAURI_ENV_TARGET_TRIPLE:-}" ]; then
	cargo build --release --locked --manifest-path "$root/Cargo.toml" -p tack-hook \
		--target "$TAURI_ENV_TARGET_TRIPLE"
	built="$target_dir/$TAURI_ENV_TARGET_TRIPLE/release/tack-hook"
else
	cargo build --release --locked --manifest-path "$root/Cargo.toml" -p tack-hook
	built="$target_dir/release/tack-hook"
fi

mkdir -p "$desktop/src-tauri/binaries"
cp "$built" "$desktop/src-tauri/binaries/tack-hook"
chmod 0755 "$desktop/src-tauri/binaries/tack-hook"
echo "staged $built -> src-tauri/binaries/tack-hook"
