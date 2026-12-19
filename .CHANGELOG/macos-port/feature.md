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
- Process sessions (T2): the process table is one module of the process kernel,
  `process::process_table` (members of a session, whether a pid runs, its folder, whether it is
  exiting): `/proc` on Linux, `libproc` (`proc_listpids`, `proc_pidinfo`, `sysctl` via
  `kproc_info`) plus `getsid` on macOS. `libproc` (0.15, MIT, a safe API) is the one new crate, a
  macOS-only dependency; T4 can read CPU and memory through it too. A zombie is not running: macOS
  answers `getsid` with `ESRCH` and `kproc_info` with state 5 for one.
- A session of its own without the `setsid` program: macOS has none, and calling `setsid` in the
  child needs `unsafe`, so the session starter is `/usr/bin/perl -e 'POSIX::setsid(); exec …'`
  (shipped with macOS), exiting 127 for a program that cannot run, as `setsid` does.
- PTYs on macOS, measured on the runner: the output is not lost when a program exits at once, but a
  session leader's exit waits until its terminal's output is read (the terminal is drained, then
  revoked; holding the slave open does not change that). So the waiter polls the leader there
  (`waitid` without waiting, every 20 ms) and, once it sees it exiting (`P_WEXIT`, `ps`'s `E`),
  lets the output go as when it has exited. Linux keeps the blocking wait. Under a full output a
  macOS PTY may write a line's `\r` twice; the flood tests ignore trailing `\r`s.
- Relaunch waits for the previous instance on macOS too (`process_table::is_running`).
- Environment of an app opened from Finder (T3): the login shell is `$SHELL`, else the account's
  shell from the user database (`getpwuid`: the directory service on macOS), on every platform; the
  fallback `PATH` gets Homebrew's `/opt/homebrew/{bin,sbin}` and `/usr/local/bin` on macOS, after the
  user's own folders.
- Paths through links (`/var` → `/private/var`, `/tmp` → `/private/tmp` on macOS): watchers keep the
  folder as given and its real spelling (`shared::PathAlias`) and map what FSEvents reports back to
  the given one; Linux reports the given one already, so nothing changes there.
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
- Watchers on macOS (T8): in `notify` 9 each path that no recursive watch covers rebuilds the FSEvents
  stream (its thread stopped and joined, every path again), and paths past a twelfth of `RLIMIT_NOFILE`
  are refused; a watch per folder crashed the test process (SIGSEGV) on a 1,500-folder tree. The Files
  module's watcher keeps the folder set Linux watches (ignore rules, entries, `WatchLimits`) and only
  changes how it is watched (`FolderWatcher`, behind the same `FileWatcher` port): on macOS one recursive
  watch per tree (the root; a folder reached through a link outside it or on another volume) whose
  events are kept only for a watched folder or its entries, spelled at the path each folder was watched
  at. Batching with `update_paths` would still put every folder in the stream, and kqueue takes a file
  descriptor per folder (256 for an app opened from Finder). The other watchers (worktrees, git state,
  transcripts) hold a few paths each and are unchanged.
- FSEvents, measured on the runner (a probe of `notify` 9): it reports changes made just before a
  watch started (its history from the stream's start id), it reports a path again in a later batch
  with the same, sticky, flags (one file written once came twice, 300 ms apart), and file timestamps
  are exact to the microsecond. So in a watch's first 2 s a path whose status time (`ctime`)
  predates the watch is dropped (a removed path, gone from the disk, is always kept); a path whose
  inode and `ctime` have not changed since it was reported with the same kind of change is not
  reported again (a real change always moves its `ctime`); and a watched folder's own creation is
  reported by its parent only, as inotify does (reported as the root itself, it meant "everything"
  and hid the rest of the burst). The tests that relied on exact watch semantics run on macOS.
- The app raises its soft open-files limit at start on macOS (`process::raise_open_files_limit`: up to the
  hard limit, at most `OPEN_MAX`, 10,240; never lowered): an app opened from Finder gets 256, which left
  `notify` 21 FSEvents paths for all the app's watchers. Linux is left alone.
- Menu bar on macOS (T6): the app's own (`app_menu.rs`) instead of Tauri's default: the app menu, Edit
  (AppKit's Undo, Redo, Cut, Copy, Paste, Select All: a WKWebView's `⌘C`/`⌘V`/`⌘Z`/`⌘A` need them) and
  Window (Minimize, Zoom, Full Screen). No Close Window: Tauri's default binds it to `⌘W`, which would end
  every session at a slip (the close button stays). Quit (`⌘Q`) is the app's own item calling
  `AppHandle::exit`, so it ends the event loop as closing the window does; AppKit's `terminate:` exits the
  process from inside the loop (the log may lose its last lines). The menu is data (`macos_sections`),
  tested everywhere; Tauri builds it in a test on Linux only (AppKit makes menus on the main thread). Its
  texts are English: the native menu does not go through the UI's i18n.
- Keys on macOS (T6): one decision, `KeyPlatform` (`mac` | `pc`) in `shared/shortcuts`, set once by
  `main.tsx` from the webview's user agent (`shared/adapters/hostKeyPlatform`); defaults, matching, hints,
  the terminal rule and the Settings warning follow it. Each shortcut keeps its Linux defaults and gets
  their Mac form (`macKeyCombo`: Ctrl → ⌘, Alt+digit → ⌘digit, Ctrl+Tab kept) unless it names its own
  (Settings `⌘,`, tree delete `⌘⌫`, diff comment `⌃M`). User overrides are kept as recorded, whatever the
  platform. Hints use the Mac's symbols in its order with no separator (`⇧⌘T`); storage stays text.
- Session slots are `⌘1…9` on macOS, not `⌥1…9`: Option+digit types `|`, `@`, `#` on Spanish and other
  layouts, and `⌘<digit>` is the Mac's convention for tabs.
- Terminal on macOS (T6): `⌘C` with a selection copies it (the terminal's key handler, through
  `terminal.copy`'s action), as WebKit's Copy item may stay disabled in xterm's empty text field; `⌘V`
  is left to the Edit menu's Paste (the paste filter takes it). Option is not Meta (`macOptionIsMeta`
  off): it must type the layout's characters, as in Terminal and iTerm by default. No `⌘K` to clear the
  terminal: not asked, and `⌘K` is the editor's assistant.
- macOS sends no keyup for a key pressed with ⌘: with ⌘ down a keydown is a fresh press unless flagged a
  repeat (reliable there), and releasing ⌘ forgets the held keys (`keyPress.ts`), so `⇧⌘W` closes one
  session per press.
- Resource monitor on macOS (T4): `LibprocProcessStats` beside `ProcFsProcessStats`, chosen in `wiring`
  (`/proc` is Linux only). CPU from `proc_pidinfo(PROC_PIDTASKALLINFO)` in Mach absolute time units,
  converted with `hw.tbfrequency` (read once with `/usr/sbin/sysctl`; the architecture's usual one if
  that fails), not `mach_timebase_info`, which needs `unsafe`. Times are microseconds since 1970
  (process start times are wall-clock times on macOS); the snapshot's "uptime" is that clock too.
  Memory is the physical footprint (`proc_pid_rusage`, what Activity Monitor shows), where Linux has
  PSS. Another user's process keeps its place in the tree (`sysctl`) with no CPU or memory: macOS gives
  task information only for the user's own processes.
- Threads read in `/proc/self/task` (states by name, counts) in the tests of pulls, runs, storage and the app stay
  Linux-only: their macOS equivalent (`proc_pidinfo` per thread) would be a new test helper in each of
  those crates for a check of concurrency, not of a platform difference.
- Reveal on macOS (T5): `FinderSystemRevealer` runs `/usr/bin/open -R <path>` (Finder selects it) and
  waits for `open` only (Launch Services returns at once); its stderr is the reason when it refuses.
- Trash on macOS (T5): `NSFileManager`'s `trashItemAtURL` (`trash::macos::DeleteMethod::NsFileManager`)
  instead of the crate's default, Finder through AppleScript, which asks for Automation permission and
  plays Finder's sound. The identity check after trashing is unchanged. Its tests use the account's real
  trash, so they are ignored, refuse to run without `TACK_TEST_REAL_TRASH=1`, and CI's macOS job runs
  them (`--ignored`) on the runner's throwaway account.
- Hook peer check (T5): T1's `LOCAL_PEERCRED` is proved by the listener's tests on macOS; no change. A
  hook that shuts only its read side does not make the app's reply fail on macOS (the reply is
  buffered), so that one test stays Linux-only; a real hook never does it, and its own read timeout
  ends it when no answer comes.
- Previews on macOS (T5): no snapshots (WKWebView's `takeSnapshot` is not reached from safe Rust:
  `unsafe_code` is forbidden). The host says so (`PreviewHost::takes_snapshots`), each `PreviewView`
  carries `canCapture` (optional in the bindings, read as `true` when absent: the public demo's fake
  backend builds `PreviewView`s without it), and the UI turns Capture and "Capture the whole view" off with the reason as
  their tooltip (as the catalog's "Use in session: <reason>"); marking an element still works, without
  its image. The response guard (`keep_on_origin`), the IPC switch during navigation, native keys and
  WebKit's navigation signals stay WebKitGTK-only, documented in TECHNICAL.md (§3.5 Preview).

