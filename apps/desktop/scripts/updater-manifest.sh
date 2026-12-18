#!/bin/sh
# Writes `latest.json`, the in-app updater's manifest (TECHNICAL.md §6.1, App updates), to stdout:
# the release's version, notes and date, and for each platform the URL of its update and the
# update's signature:
# - Linux (x86_64): the AppImage, `tack-ide_<version>_amd64.AppImage`;
# - macOS (Apple Silicon and Intel): the universal app, `tack-ide_<version>_universal.app.tar.gz`.
# Each platform is named twice: the updater asks for `<os>-<arch>-<bundle>` first, then
# `<os>-<arch>`. A missing signature writes nothing and fails.
#
# Usage: updater-manifest.sh <version> <download URL of the release's assets> <folder of the .sig files>
# Optional environment: NOTES (the release notes), PUB_DATE (RFC 3339; default: now).
# Run by the release workflow (`.github/workflows/release.yml`); needs `jq`.
set -eu

version=$1
base=${2%/}
signatures=$3

appimage=tack-ide_${version}_amd64.AppImage
app=tack-ide_${version}_universal.app.tar.gz

manifest=$(jq -n \
	--arg version "$version" \
	--arg notes "${NOTES:-}" \
	--arg pub_date "${PUB_DATE:-$(date -u +%Y-%m-%dT%H:%M:%SZ)}" \
	--arg appimage_url "$base/$appimage" \
	--rawfile appimage_signature "$signatures/$appimage.sig" \
	--arg app_url "$base/$app" \
	--rawfile app_signature "$signatures/$app.sig" \
	'{ url: $appimage_url, signature: $appimage_signature } as $appimage
	| { url: $app_url, signature: $app_signature } as $app
	| {
		version: $version,
		notes: $notes,
		pub_date: $pub_date,
		platforms: {
			"linux-x86_64-appimage": $appimage,
			"linux-x86_64": $appimage,
			"darwin-aarch64-app": $app,
			"darwin-aarch64": $app,
			"darwin-x86_64-app": $app,
			"darwin-x86_64": $app
		}
	}')
printf '%s\n' "$manifest"
