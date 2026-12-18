# Releasing

How Tack IDE is packaged, signed and released (TECHNICAL.md §6.1, App updates).

## What a release contains

| Artifact                 | Installs                                              | Updates                                        |
| ------------------------ | ----------------------------------------------------- | ---------------------------------------------- |
| AppImage                 | Runs from anywhere (`chmod +x`, then run it)          | In-app: signed releases, user confirms         |
| `.deb`                   | `/usr/bin/tack-ide`, menu entry, icons                | Through the package (`apt`/`dpkg`), no in-app  |
| `.dmg` (macOS universal) | `Tack IDE.app`, dragged to Applications               | In-app (`.app.tar.gz`): signed, user confirms  |

Each carries `tack-hook` next to the app's executable, which is where the app looks for it (in a
debug build it also looks in the cargo target dir): `/usr/bin/tack-hook` in the `.deb` and the
AppImage, `Contents/MacOS/tack-hook` in the `.app`. Without it the app runs without hooks. It is the
bundles' sidecar (`bundle.externalBin`), which `tauri.bundle.conf.json` adds to `tauri.conf.json`
for a bundle build only (`pnpm -C apps/desktop build`): the app's build script copies each sidecar
and fails when it is not staged, so `cargo build`, `cargo test` and `tauri dev` run without it.

The macOS app is universal (Apple Silicon and Intel: both the app and `tack-hook`). Without the
Apple secrets it is signed **ad hoc** (`bundle.macOS.signingIdentity` is `-`), which Apple Silicon
needs to run it at all, and not notarized: users allow it once (see "Trying a macOS build"). With
them, the release signs it with the Developer ID and notarizes it.

Both carry the desktop entry `usr/share/applications/Tack IDE.desktop` (named after `productName`) with
`StartupWMClass=tack-ide`, which is the app id of the app's windows (TECHNICAL.md §6.1, Window
identity), and the icon in every usual size (`usr/share/icons/hicolor/<size>/apps/tack-ide.png`). An
AppImage installs nothing: the dock shows its icon only once a tool such as Gear Lever or
AppImageLauncher has added its entry.

The in-app updater is compiled in only when the build has **both** an updater public key and an
endpoint (`TACK_UPDATER_PUBKEY`, `TACK_UPDATER_ENDPOINT`, read at compile time), and it runs
only from an AppImage or a macOS `.app` (its executable in `<name>.app/Contents/MacOS/`). A local
build, or the `.deb`, never checks for updates. An update is
downloaded and installed only after the user confirms; it takes effect on the next start, and open
sessions come back through the normal restore flow.

## One-time setup

1. Generate the updater signing key pair, **outside the repository**:

   ```bash
   pnpm -C apps/desktop tauri signer generate -w ~/.tauri/tack-ide.key
   ```

   It writes the private key (`tack-ide.key`) and the public key (`tack-ide.key.pub`).
   Keep the private key and its password in a password manager: an AppImage or a macOS app only
   accepts updates signed with the key its public key matches, so losing it means users must reinstall by hand.
   Never commit either the key or its password.

2. In the GitHub repository settings (Secrets and variables → Actions):

   | Kind     | Name                                 | Value                                         |
   | -------- | ------------------------------------ | --------------------------------------------- |
   | Secret   | `TAURI_SIGNING_PRIVATE_KEY`          | contents of `tack-ide.key`                    |
   | Secret   | `TAURI_SIGNING_PRIVATE_KEY_PASSWORD` | its password (empty if none)                  |
   | Variable | `TACK_UPDATER_PUBKEY`                | contents of `tack-ide.key.pub`                |
   | Variable | `TACK_UPDATER_ENDPOINT`              | optional; default: this repository's `https://github.com/<owner>/<repo>/releases/latest/download/latest.json` |

   With the GitHub CLI:

   ```bash
   gh secret set TAURI_SIGNING_PRIVATE_KEY < ~/.tauri/tack-ide.key
   gh secret set TAURI_SIGNING_PRIVATE_KEY_PASSWORD
   gh variable set TACK_UPDATER_PUBKEY < ~/.tauri/tack-ide.key.pub
   ```

   Without the private key (or the public key) the workflow still builds, but unsigned, without the
   updater and without `latest.json`.

3. Optional, for a macOS app that opens without a warning: an Apple Developer account (paid), its
   **Developer ID Application** certificate exported with its key as a `.p12`, and an app-specific
   password for the Apple ID (appleid.apple.com → Sign-In and Security). Set all five secrets, or
   none (the `plan` job fails on a partial set):

   | Secret                       | Value                                               |
   | ---------------------------- | --------------------------------------------------- |
   | `APPLE_CERTIFICATE`          | the `.p12`, in base64 (`base64 -i cert.p12`)        |
   | `APPLE_CERTIFICATE_PASSWORD` | the `.p12`'s password                               |
   | `APPLE_ID`                   | the Apple ID's email                                |
   | `APPLE_PASSWORD`             | the app-specific password                           |
   | `APPLE_TEAM_ID`              | the team id (developer.apple.com → Membership)      |

   Without them the macOS app is signed ad hoc and not notarized; in-app updates still work.

### Recommended: protect the tags and the key

The workflow runs without these settings; only the repository's owner can turn them on. Without them,
whoever can push a `v*` tag can run a workflow file of their own with the signing key.

1. **Protect the tags.** Settings → Rules → Rulesets → New tag ruleset: target `v*`, restrict creations,
   updates and deletions, and leave only the maintainers who release in the bypass list.
2. **Keep the key in an environment.** Settings → Environments → New environment `release`:
   - Deployment branches and tags → Selected → add the tag rule `v*`.
   - Optionally, required reviewers (the run then waits for an approval in each job that names it).
   - Add `TAURI_SIGNING_PRIVATE_KEY` and `TAURI_SIGNING_PRIVATE_KEY_PASSWORD` as environment secrets.
   - In `release.yml`, add `environment: release` to the `sign` job (it uses the key) and to the `plan`
     job (it checks that there is one), and merge that. The Apple secrets can move there too: then
     add it to `apple-sign` as well.
   - Then delete the two repository secrets. In another order, a release in between is unsigned.

## Cutting a release

1. Bump the version in `apps/desktop/src-tauri/tauri.conf.json` (the one the bundles and the
   updater compare), the workspace `Cargo.toml` (`[workspace.package] version`) and
   `apps/desktop/package.json`, and commit.
2. Tag it with the release notes as the tag message, and push the tag:

   ```bash
   git tag -a v0.2.0 -m "What changed, for users"
   git push origin v0.2.0
   ```

3. The `Release` workflow (`.github/workflows/release.yml`) checks that the tag matches
   `tauri.conf.json`, runs the gate on Linux and macOS, builds the Linux bundles and the macOS app
   (`macos-bundle.yml`), signs and notarizes the macOS app when the Apple secrets exist
   (`apple-sign`), signs the updates in a job of its own and **drafts** a release with:
   - `tack-ide_<version>_amd64.AppImage` (+ `.sig` when signed)
   - `tack-ide_<version>_amd64.deb`
   - `tack-ide_<version>_universal.dmg`
   - `tack-ide_<version>_universal.app.tar.gz` (+ `.sig` when signed): the macOS app for the updater
   - `latest.json` (when signed): the updater's manifest (`apps/desktop/scripts/updater-manifest.sh`),
     pointing `linux-x86_64` at the AppImage and `darwin-aarch64` and `darwin-x86_64` at the
     `.app.tar.gz`, each with its signature.
   Before drafting, it checks that every bundle carries the hook: `dpkg -c` on the `.deb` must list
   `./usr/bin/tack-hook`, and the AppImage, extracted (`--appimage-extract`), must have an
   executable `squashfs-root/usr/bin/tack-hook`. The desktop entry of each must name the app's windows
   and its icon. The `.app` must have `Contents/MacOS/tack-hook`, it and the app universal
   (`lipo -archs`: `x86_64 arm64`), signed (`codesign --verify`), with the bundle id and the version
   in `Info.plist`; the `.dmg` must hold that app and the `.app.tar.gz` must unpack to it. It also
   checks that each signature is of `TACK_UPDATER_PUBKEY`'s key and names the version: the app
   refuses an update whose signature does not name the version `latest.json` announces, so an older
   release cannot be offered as a newer one.
4. Review the draft with the manual checks below, then publish it. Running AppImages find the
   update only once it is published: the default endpoint resolves to the latest published release.

## Manual checks before publishing

Automated tests cannot cover these; run them on a clean Linux desktop session (no dev tree on
`PATH`) for every release:

- **The tag drafts the release**: pushing the `v*` tag ran the `Release` workflow to the end and
  left a **draft** (not published) release with the AppImage, the `.deb`, the `.dmg`, the
  `.app.tar.gz` and, when signed, their `.sig` files and `latest.json`. `latest.json` names the tag's
  version, and its URLs point at this release's AppImage and `.app.tar.gz`.
- **The `.deb` installs and runs from the menu**: `sudo apt install ./tack-ide_<version>_amd64.deb`,
  then start "Tack IDE" from the desktop menu (not a terminal). It opens, finds `claude` /
  `codex` from the login shell's `PATH`, and a session starts.
- **The dock shows the app's icon** (the sail), not a generic one, while that installed app is open on a
  Wayland desktop, and the menu shows it too.
- **Hooks reach the app**: in that installed app, start a Claude session and send a prompt; its
  status goes `working` then `idle`/`waiting` (the hook runs `/usr/bin/tack-hook` and reaches the
  app's socket). A Codex session goes `idle` after a turn.
- **The AppImage runs** (`chmod +x`, run it) with the same two checks, and, when signed, an older
  signed AppImage offers this version as an update after the draft is published.
- `sudo apt remove tack-ide` removes `/usr/bin/tack-ide` and `/usr/bin/tack-hook`.

On a Mac (Apple Silicon, and Intel when one is at hand), from the draft's `.dmg`:

- **It installs and opens**: drag the app to Applications and open it from the Dock or Finder
  (unsigned: allow it as in "Trying a macOS build"). It finds `claude` / `codex` from the login
  shell's `PATH`, and a session starts.
- **Hooks reach the app**: a Claude session goes `working` then `idle`/`waiting`.
- **It updates**, when signed: an installed older signed release offers this version after the draft
  is published, installs it after you confirm, and the next start runs the new version.

## Trying a macOS build

A push to the `desktop-ports` or `desktop-ports-pkg` branch runs `macOS preview`
(`.github/workflows/macos-preview.yml`), which builds the universal app as the release does
(ad hoc signed, no updater) and keeps it for 14 days as the run's artifact `macos-bundles`, with no
tag and no release. Download it from the run's page (Summary → Artifacts), or:

```bash
gh run download <run id> -R <owner>/<repo> -n macos-bundles
```

To install it, open the `.dmg` and drag Tack IDE to Applications. The app is not signed by Apple,
so macOS 15 refuses the first launch ("Apple could not verify…"). Either:

- open it once, choose **Done**, then System Settings → Privacy & Security → "Tack IDE was blocked…"
  → **Open Anyway**, and confirm; or
- remove the quarantine flag the download set:

  ```bash
  xattr -dr com.apple.quarantine "/Applications/Tack IDE.app"
  ```

After that it opens as any app.

## Workflow hygiene

- Third-party actions are pinned to a commit SHA (the tag it was taken from is in a comment). To
  update one, resolve the new tag's commit (`git ls-remote https://github.com/<owner>/<action>
  'refs/tags/<tag>' 'refs/tags/<tag>^{}'`; for an annotated tag take the `^{}` line) and replace
  the SHA and the comment.
- The workflow's token has no permission by default and each job asks for its own: `contents: read`,
  but for the job that drafts the release (`contents: write`), which runs no dependency's code. No
  checkout leaves the token in `.git/config`.
- The signing key and its password are in the environment of one step only, which runs the Tauri CLI
  on the finished AppImage and `.app.tar.gz`. It is in a job of its own: what runs while building
  (build scripts, macros, Vite plugins) never shares a machine with the key.
- The same holds for the Apple secrets: the macOS app is built signed ad hoc, and `apple-sign`, a job
  that runs only Xcode's tools, signs it with the Developer ID (the certificate in one step, in a
  keychain of its own, deleted at the end) and notarizes it (the Apple ID in another step).
- Rust, Node and pnpm are pinned to exact versions at the top of the workflow (`RUST_VERSION`,
  `NODE_VERSION`, `PNPM_VERSION`); the Tauri CLI and every package come from the lockfiles. Not
  pinned: the runner image and its `apt` packages, and what the AppImage bundler downloads
  (`linuxdeploy`).

## Building locally

```bash
pnpm install --frozen-lockfile
pnpm -C apps/desktop build
```

`pnpm -C apps/desktop build` is `tauri build` with `tauri.bundle.conf.json` (the `tack-hook`
sidecar); a bare `tauri build` would bundle without the hook. `beforeBuildCommand` builds
`tack-hook` in release and stages it at `apps/desktop/src-tauri/binaries/tack-hook-<target triple>`
(git-ignored) for the bundler, then builds the UI.
The bundles land in `target/release/bundle/deb/` and `target/release/bundle/appimage/`. The AppImage
bundler downloads `linuxdeploy` and its plugins on first use.

On a Mac (both Rust targets installed: `rustup target add aarch64-apple-darwin x86_64-apple-darwin`):

```bash
pnpm -C apps/desktop build --target universal-apple-darwin --bundles app,dmg
```

The stage script builds `tack-hook` for both architectures and joins them with `lipo`
(`tack-hook-universal-apple-darwin`). The app and the `.dmg` land in
`target/universal-apple-darwin/release/bundle/{macos,dmg}/`.

A local build has no updater. To try the updater end to end, build signed against a test key pair
(kept outside the repository) and a test endpoint:

```bash
export TAURI_SIGNING_PRIVATE_KEY_PATH=/path/to/test.key
export TAURI_SIGNING_PRIVATE_KEY_PASSWORD=""
export TACK_UPDATER_PUBKEY="$(cat /path/to/test.key.pub)"
export TACK_UPDATER_ENDPOINT="https://example.test/latest.json"
pnpm -C apps/desktop build
appimage=$(ls "$PWD"/target/release/bundle/appimage/*.AppImage)
pnpm -C apps/desktop tauri signer sign \
  --app-version "$(jq -r .version apps/desktop/src-tauri/tauri.conf.json)" "$appimage"
```

As in the workflow, the build only needs the public key and the endpoint, and the AppImage is signed
afterwards (`*.AppImage.sig`). The app writes `plugins.updater` itself when the updater is on, so
`tauri.conf.json` does not have it.

To check what a bundle carries:

```bash
dpkg -c target/release/bundle/deb/*.deb | grep -E 'bin/(tack-ide|tack-hook)'
(cd /tmp && "$OLDPWD"/target/release/bundle/appimage/*.AppImage --appimage-extract >/dev/null \
  && ls squashfs-root/usr/bin)
# macOS
app="target/universal-apple-darwin/release/bundle/macos/Tack IDE.app"
lipo -archs "$app/Contents/MacOS/tack-hook" && codesign --verify --deep --strict "$app"
```
