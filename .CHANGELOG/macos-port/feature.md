# Tack IDE on macOS

## Context
Tack IDE is Linux-only: it uses Linux APIs (waitid, SO_PEERCRED, O_PATH, /proc) that do not compile on
macOS, and it is packaged only as .deb and AppImage. macOS is Unix, so the hook socket, the login shell
and process groups carry over; what is missing is the Linux-specific parts and the packaging.

## Behavior
Same app, same features. Data under ~/Library/Application Support (already the case through
`dirs::data_dir()`). Sessions find the user's programs even when the app is opened from Finder, whose
PATH is bare. Cmd is the modifier for the app's shortcuts. Released as a universal .dmg from the same
tag as Linux, with in-app updates.

## Acceptance Criteria
Same lines as PLAN.md (S1–S9).

## Key Decisions
- macOS before Windows: closer to Linux, and the work in T1–T2 (portable wait, process module) is reused
  by the Windows plan.
- No Mac at hand: the gate runs on GitHub's macOS runners; the app itself is tried by the user (or a
  tester) on a Mac before the first macOS release is published.
- Unsigned for now (decided): signing and notarization need an Apple Developer account (99 USD a
  year). The release workflow signs and notarizes when its secrets exist; until then users allow the
  app in System Settings the first time, and in-app updates still work.
- The gate runs on GitHub's runners (`.github/workflows/ci.yml`, ubuntu and macOS) on the
  `desktop-ports` branch of the public repository; a tester with a Mac tries the app before release.
- The gate runs on `macos-15`: GitHub no longer offers `macos-14` runners. The CI job has a 90-minute
  timeout so a hanging test ends the job.
- `waitid` comes from `rustix` (every Unix) instead of `nix` (Linux only), in `crates/process` and the
  PTY host; the peer uid of the hook socket is `SO_PEERCRED` on Linux and `LOCAL_PEERCRED` on macOS.
- `FolderHandle` on macOS: no `O_PATH`, so folders are opened to read (read permission needed, not
  only search), and the path handed to the `trash` crate is `F_GETPATH` (where the folder is when
  asked) instead of `/proc/self/fd/<fd>`.
- A hook frame is read even when the hook already closed: macOS refuses a socket option once both
  ends are shut down (`EINVAL`), and then a read cannot block anyway.
- Tests of what is Linux-only (inotify watch counts, `/proc`, `ulimit -v`, the `setsid` program, the
  freedesktop trash) and of what is not ported yet are ignored off Linux by name with the reason
  (`#[cfg_attr(not(target_os = "linux"), ignore = "..")]`), so `cargo test` lists them; later tasks
  remove the attribute of what they port. A child test bounded by `ulimit -v` runs unbounded on
  macOS and still has to end in time.
- `tack-hook` is the bundles' sidecar (`bundle.externalBin`), so the bundler installs it beside the
  executable everywhere (`Contents/MacOS` in the `.app`) and Tauri signs it with the app. It lives in
  `tauri.bundle.conf.json`, merged by `pnpm -C apps/desktop build` (`tauri build --config`): the app's
  build script copies each sidecar and fails when it is not staged, which would break `cargo test` and
  `tauri dev`. The Linux `files` entries are gone (one source of the hook).
- The stage script names the hook `tack-hook-<triple>`; for `universal-apple-darwin` it stages both
  architectures (the build script, run per architecture, copies them) and their `lipo` union (the
  bundler's).
- Ad hoc signature (`bundle.macOS.signingIdentity: "-"`): Apple Silicon runs no unsigned code.
  `APPLE_SIGNING_IDENTITY` would override it, but the build never gets Apple's secrets: the release's
  `apple-sign` job (Xcode's tools only) signs the built app with the Developer ID, notarizes and
  staples it, and makes the `.dmg` again with `hdiutil`, as the updater key is kept away from the build.
- The updater's archive (`.app.tar.gz`) is made by the workflow (`tar` of the `.app`, no AppleDouble
  files), not by `createUpdaterArtifacts`, which would need the private key during the build; the
  `sign` job signs it beside the AppImage. `latest.json` comes from `scripts/updater-manifest.sh`
  (tested): `darwin-aarch64[-app]` and `darwin-x86_64[-app]` point at the one universal archive.
- The updater is on in a macOS `.app` (`Installation::MacApp`: the executable is in
  `<name>.app/Contents/MacOS/`), as in an AppImage.
- The macOS build is one reusable workflow (`macos-bundle.yml`) called by the release and by
  `macos-preview.yml`, which runs on a push to `desktop-ports` / `desktop-ports-pkg` and keeps the
  unsigned `.dmg` as an artifact (no tag, no release): a branch run proves the release's macOS job.
  The release's gate runs on macOS too.
- The `.icns` is rendered from `tack-ide.svg` by `pnpm icons` (`tauri icon`), every size from that one
  source.
