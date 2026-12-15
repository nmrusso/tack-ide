# Releasing

How Tack IDE is packaged, signed and released (TECHNICAL.md §6.1, App updates).

## What a release contains

| Artifact   | Installs                                              | Updates                                        |
| ---------- | ----------------------------------------------------- | ---------------------------------------------- |
| AppImage   | Runs from anywhere (`chmod +x`, then run it)          | In-app: signed releases, user confirms         |
| `.deb`     | `/usr/bin/tack-ide`, menu entry, icons                | Through the package (`apt`/`dpkg`), no in-app  |

Both carry `tack-hook` as `/usr/bin/tack-hook`, next to the app's executable, which is where the
app looks for it (in a debug build it also looks in the cargo target dir). Without it the app runs
without hooks.

Both carry the desktop entry `usr/share/applications/Tack IDE.desktop` (named after `productName`) with
`StartupWMClass=tack-ide`, which is the app id of the app's windows (TECHNICAL.md §6.1, Window
identity), and the icon in every usual size (`usr/share/icons/hicolor/<size>/apps/tack-ide.png`). An
AppImage installs nothing: the dock shows its icon only once a tool such as Gear Lever or
AppImageLauncher has added its entry.

The in-app updater is compiled in only when the build has **both** an updater public key and an
endpoint (`TACK_UPDATER_PUBKEY`, `TACK_UPDATER_ENDPOINT`, read at compile time), and it runs
only from an AppImage. A local build, or the `.deb`, never checks for updates. An update is
downloaded and installed only after the user confirms; it takes effect on the next start, and open
sessions come back through the normal restore flow.

## One-time setup

1. Generate the updater signing key pair, **outside the repository**:

   ```bash
   pnpm -C apps/desktop tauri signer generate -w ~/.tauri/tack-ide.key
   ```

   It writes the private key (`tack-ide.key`) and the public key (`tack-ide.key.pub`).
   Keep the private key and its password in a password manager: an AppImage only accepts updates
   signed with the key its public key matches, so losing it means users must reinstall by hand.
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
     job (it checks that there is one), and merge that.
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
   `tauri.conf.json`, runs the gate, builds both bundles, signs the AppImage in a job of its own and
   **drafts** a release with:
   - `tack-ide_<version>_amd64.AppImage` (+ `.sig` when signed)
   - `tack-ide_<version>_amd64.deb`
   - `latest.json` (when signed): the updater's manifest, pointing at the AppImage and its signature.
   Before drafting, it checks that both bundles carry the hook: `dpkg -c` on the `.deb` must list
   `./usr/bin/tack-hook`, and the AppImage, extracted (`--appimage-extract`), must have an
   executable `squashfs-root/usr/bin/tack-hook`. The desktop entry of each must name the app's windows
   and its icon. It also checks that the signature is of
   `TACK_UPDATER_PUBKEY`'s key and names the version: the app refuses an update whose signature does
   not name the version `latest.json` announces, so an older release cannot be offered as a newer one.
4. Review the draft with the manual checks below, then publish it. Running AppImages find the
   update only once it is published: the default endpoint resolves to the latest published release.

## Manual checks before publishing

Automated tests cannot cover these; run them on a clean Linux desktop session (no dev tree on
`PATH`) for every release:

- **The tag drafts the release**: pushing the `v*` tag ran the `Release` workflow to the end and
  left a **draft** (not published) release with the AppImage, the `.deb` and, when signed, the
  `.AppImage.sig` and `latest.json`. `latest.json` names the tag's version, and its URL points at
  this release's AppImage.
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

## Workflow hygiene

- Third-party actions are pinned to a commit SHA (the tag it was taken from is in a comment). To
  update one, resolve the new tag's commit (`git ls-remote https://github.com/<owner>/<action>
  'refs/tags/<tag>' 'refs/tags/<tag>^{}'`; for an annotated tag take the `^{}` line) and replace
  the SHA and the comment.
- The workflow's token has no permission by default and each job asks for its own: `contents: read`,
  but for the job that drafts the release (`contents: write`), which runs no dependency's code. No
  checkout leaves the token in `.git/config`.
- The signing key and its password are in the environment of one step only, which runs the Tauri CLI
  on the finished AppImage. It is in a job of its own: what runs while building (build scripts,
  macros, Vite plugins) never shares a machine with the key.
- Rust, Node and pnpm are pinned to exact versions at the top of the workflow (`RUST_VERSION`,
  `NODE_VERSION`, `PNPM_VERSION`); the Tauri CLI and every package come from the lockfiles. Not
  pinned: the runner image and its `apt` packages, and what the AppImage bundler downloads
  (`linuxdeploy`).

## Building locally

```bash
pnpm install --frozen-lockfile
pnpm -C apps/desktop tauri build
```

`beforeBuildCommand` builds `tack-hook` in release and stages it at
`apps/desktop/src-tauri/binaries/tack-hook` (git-ignored) for the bundler, then builds the UI.
The bundles land in `target/release/bundle/deb/` and `target/release/bundle/appimage/`. The AppImage
bundler downloads `linuxdeploy` and its plugins on first use.

A local build has no updater. To try the updater end to end, build signed against a test key pair
(kept outside the repository) and a test endpoint:

```bash
export TAURI_SIGNING_PRIVATE_KEY_PATH=/path/to/test.key
export TAURI_SIGNING_PRIVATE_KEY_PASSWORD=""
export TACK_UPDATER_PUBKEY="$(cat /path/to/test.key.pub)"
export TACK_UPDATER_ENDPOINT="https://example.test/latest.json"
pnpm -C apps/desktop tauri build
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
```
