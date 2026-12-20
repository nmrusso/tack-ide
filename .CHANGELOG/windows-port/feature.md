# Tack IDE on Windows

## Context
Windows lacks what the app is built on: Unix sockets for the hook, a login shell to read the user's
environment, process groups and signals, /proc, openat. Paths have drive letters, backslashes and are
case-insensitive. WebView2 serves the app from http://tauri.localhost, which the app's navigation guard
refuses today.

## Behavior
Same app, same features. Sessions run in ConPTY with the user's shell (PowerShell by default). The hook
talks to the app over a named pipe only the user's processes can open. Processes of a session live in a
job object, so stopping a session ends all of them. Released as an NSIS installer with in-app updates.

## Acceptance Criteria
Same lines as PLAN.md (S1–S8).

## Key Decisions
- After macOS: reuses its portable process module.
- `unsafe_code = "forbid"` stays: job objects and pipe security go through maintained crates; a scoped
  exception only if none exists, decided in T2/T3.
- Whether Claude Code on Windows runs hook commands through Git Bash or cmd is checked for real in T3
  before the command line is chosen.
- No Windows machine at hand: the gate runs on GitHub's Windows runners; the app is tried by hand on
  Windows before the first Windows release is published.
- Code signing (Authenticode) costs money; without it SmartScreen warns on first run.
- T1: what is Unix only is gated by `cfg(unix)` where it is used (`nix` and `rustix` are Unix-only
  dependencies); Windows gets the smallest stand-in that keeps the app honest, never a silent success
  that hides a missing feature:
  - `FolderHandle` on Windows holds every folder from the drive's root open, each opened as itself
    (`FILE_FLAG_OPEN_REPARSE_POINT`, symbolic links and junctions refused) and shared without
    `FILE_SHARE_DELETE`, so no folder of the chain can be renamed, removed or swapped for a link while
    the handle lives; entries are then named by path. Safe `std` only: `windows-sys` gives the flag
    constants and nothing else is called through it.
  - Saving on Windows writes the file in place: a replacement would drop its own access list, hard
    links and alternate streams, and Windows cannot give the file's owner to a new file without
    `unsafe`.
  - `trash` needs a COM apartment model on Windows: the app's threads are not COM's, so the crate
    initializes its own (`coinit_apartmentthreaded`).
  - The hook listener does not exist on Windows until T3: `HookListener::start` fails as unsupported
    (the app logs it and runs without activity from hooks, as when the socket cannot be bound), and
    `tack-hook` sends nothing there.
  - Until T2: a child process is ended alone (no job object yet), a terminal's tree with
    `taskkill /T /F`, and the process table is empty; until T6 every resource sample fails.
  - Files the app keeps private get no Unix modes on Windows: they inherit the access list of the
    user's own data folder.
  - The arch rule that keeps OS I/O out of the application layer also knows `windows_sys`.
- T1: a test that needs Unix (modes, owners, inodes, signals, process groups, Unix sockets, `/bin/sh`)
  is ignored on Windows by name with its reason (`cfg_attr(not(unix), ignore = "…")`); only a test
  that cannot compile there is `cfg(unix)` (the hook socket's, Unix signals'), with the reason in a
  comment. `test_support::unix` gives the Unix test helpers on every platform, panicking on Windows,
  so those tests compile and show up as ignored instead of disappearing.
- T1: text files are checked out with LF on every platform (`.gitattributes`): `rustfmt --check` and
  the fixtures expect them.
- T1: Tauri's mock runtime links Common Controls 6 on Windows; the crates whose tests use it
  (`resources`, `sessions`, `terminals`) embed the manifest that asks for it in their test programs
  (`build.rs`, linker arguments only, no new crate).
- T4: on Windows the user's environment is the app's own (`AppEnvironment`): Explorer starts every
  app with the user's variables, as a new terminal gets them, so no shell is asked and nothing is
  cached; the usual folders of CLIs (Claude Code's `%USERPROFILE%\.local\bin`, npm's
  `%APPDATA%\npm`, the package and version managers', Git's, the GitHub CLI's, nodejs) are added
  after its `Path`. Settings' shell is for terminals only there.
- T4: variable names are compared in any case on Windows (`shared::is_same_variable`,
  `variable_value`): `Path` is `PATH`, in the lookup, the overlays, the launcher traces, the git
  environment and the bounded runs. `HOME` falls back to `USERPROFILE` for Codex's home and git's
  global config.
- T4: `PATHEXT` is kept to `.com`, `.exe`, `.bat` and `.cmd` (in its order): what `CreateProcess`
  and `std` can start without a shell. The lookup goes folder by folder, so the first folder that
  has the program wins, whatever its extension; an extensionless file (npm's `sh` shim) is never
  taken, nor a `.ps1` or `.js`. A name that already has one of those extensions is taken as is.
- T4: batch files and BatBadBut: `std::process::Command` (Rust ≥ 1.77.2, the workspace has 1.95)
  runs a `.cmd`/`.bat` through `cmd.exe` and escapes its arguments for it (refusing what it cannot),
  so the bounded runs (`git`, `gh`, `--version`, assist) need nothing more. `portable-pty` only
  quotes for C programs, so the PTY resolves the program itself on Windows and refuses a batch file
  whose arguments are not plain (`PtyError::UnsafeBatchArgument`). Claude's `--settings <json>`
  and Codex's `-c notify=[…]` held `"`: the follow-up below hands them over without one.
- T4: the terminal's default shell on Windows is PowerShell 7 (`pwsh` on the `Path`), else Windows
  PowerShell, else `%ComSpec%`, else `cmd.exe`. Runs use `powershell.exe -NoLogo -NoProfile
  -Command` there: simple commands (`pnpm run dev`, `exit 3`, `;`) read alike, but a command that
  reads its port writes `$env:PORT` there, not `$PORT`.
- T4: the tests' fake programs are one std-only Rust program (`crates/test-support/fakes`, built by
  test-support's `build.rs` with `$RUSTC`, also a `[[bin]]` so clippy and fmt see it) that plays
  the role it is installed as: on Unix a symlink to a hard link named after its role (a copy could
  be "text file busy" while another test thread writes one), on Windows a copy `name.exe` with a
  `name.role` file next to it. Roles: the CLIs' version and session fakes, the assist CLI, `gh`,
  `git` recorders, a language server (the old `fake_lsp.py`), and `steps`, a tiny script runner
  for what `sh -c` did. No new dependency.
- T4: what stays ignored on Windows and why: shell-typed PTY tests (`/bin/sh` driven by typed
  commands; ConPTY redraws what a program prints, so their byte counts do not hold) are "Unix
  only", and Windows' default shell has a test of its own; a session leader (`setsid`), `exec >&-`
  and the login shell's environment are Unix only; what kills a tree or a background job is T2;
  the raw-input session test is Unix only (the fake would need the console API to read raw, and
  `unsafe` is forbidden). The PTY tests that wait for a process to end (a terminal's program, a
  session's CLI, a run) hung on the Windows runner: fixed by the ConPTY follow-up below.
  `trusting_everything` (test-support) trusts `/` as every folder, also on Windows, where no path
  starts with it.

- T2: a process the app starts on Windows goes in a job object of its own that ends everything in it
  when closed (`win32job`, a safe API over the `windows` crate the tree already links; `process-wrap`
  was set aside: it brings another `windows` version, and its job-aware wait waits for the whole job,
  which changes when a child counts as ended). Started with `CREATE_NO_WINDOW`, so no console window
  flashes. Killing the group kills the child first (its exit status stays "killed") then closes the
  job; reaping it lifts the kill-on-close limit and lets the job go, so a child that ended by itself
  leaves what it started alone, as a Unix process group does.
- T2: the standard library cannot start a process suspended without `unsafe`, so a child joins its job
  just after it started: a process it starts in that instant is not in the job. Accepted (the forbid on
  `unsafe` stays); documented where the job is made.
- T2: a terminal's shell (ConPTY) gets its job the same way; ending the terminal closes the job and
  waits up to the grace for its processes to be gone; the shell exiting by itself closes it too
  (`taskkill /T /F` is gone).
- T2: the process table on Windows is read through `sysinfo` (Toolhelp snapshots, a safe API):
  a session's members are the leader's descendants (a parent recorded before its child started, so a
  reused pid is not taken for a parent), whether a process runs, its folder, and its user's SID.
- T2: `BoundedCommand::in_new_session` needs no starter program on Windows: the job object is the group.
- T2: the terminal tests answer ConPTY's cursor query (`ESC[6n`), which it sends before the shell
  runs and which the app's terminal (xterm.js) answers.
- T3: the hook transport on Windows is a named pipe (`interprocess`: safe, synchronous, overlapped
  underneath, so a pipe is read and written from two threads; `widestring` for the descriptor text it
  takes). Its name is random per start (`\\.\pipe\tack-ide-hooks-<uuid>`), so no other process can
  take it first; `tack-hook` learns it from `TACK_HOOK_SOCKET` only. Its security descriptor
  (`D:P(A;;GA;;;<user SID>)`) lets only the user's account open it, remote clients are refused, and
  the first instance is created exclusively (a pipe of that name that exists is not joined). On top,
  a connection is read only when its client process (`GetNamedPipeClientProcessId`) runs as the
  user's SID (`sysinfo`), as `SO_PEERCRED` does on Linux.
- T3: a pipe read cannot be bounded in time nor cut from another thread without `unsafe`, so the
  listener's reads run on short-lived threads and are waited for; a waiting hook's pipe is read until
  the hook closes it. Hence on Windows the app's end of a waiting hook stays open after the reply until
  the hook (which exits on it) closes, and stopping the listener answers waiting hooks with no
  decision instead of closing on them; `tack-hook` takes both the same way.
- T3: `tack-hook` on Windows writes to the pipe and waits until the app read the frame (the pipe holds
  little, and the hook's process ends right after); the whole run stays within its budget. Its request
  id comes from `getrandom` on every platform (no `/dev/urandom` on Windows).
- T3: how Claude Code runs hooks on Windows, checked in its documentation and changelog: a shell
  command runs in Git Bash, or in PowerShell when Git Bash is not installed (optional since 2.1.120);
  since 2.1.139 a hook can give `args`, and then `command` is the program, run without a shell. No one
  quoting is right for both shells, so on Windows the app's hooks use that form
  (`"command": "<folder>\\tack-hook.exe", "args": ["claude"]`): Claude Code 2.1.139 or later is
  needed on Windows (the tested series, 2.1.x, includes it; older 2.1 releases are not refused).
  Elsewhere the shell form stays (POSIX single quoting, which also keeps a path's backslashes).
- T3: Codex's `notify` is an argv array (`["<folder>\\tack-hook.exe", "codex"]`) to which Codex
  appends the JSON; no shell is involved, so no quoting either. Windows caps a command line at
  32 767 characters: a longer notification is lost (Codex's documentation says nothing of it).
- T3: the hook program is `tack-hook.exe` on Windows (`Activity::HOOK_PROGRAM`); bundling it next to the
  app is T7's.
- T3: the hook tests run on Windows through `test_support::{HookStream, FakeHookApp}` (a Unix socket,
  or a named pipe with reads bounded in time); what only a socket file has (modes, a stale socket, its
  folder) stays Unix only, in a module of its own.
- T6: the app's own webviews stay on the bundle's origin of the platform's webview (`BundleOrigin`):
  `tauri://localhost` with WebKit, `http://tauri.localhost` with WebView2 (`https://` for a window with
  `useHttpsScheme`), the same rule as Tauri's own `protocol::origin`, which it does not export. Each
  platform allows its own and no other's, no other port and no other host (`evil.tauri.localhost` is
  not it). The scheme comes from the main window's configuration; the diff's window, which the UI
  makes, takes the default (`http`), so the bundle's configuration test keeps every window off
  `useHttpsScheme`. A test checks the guard against the URL Tauri itself loads the UI from, and the
  IPC tests send this platform's origin: on Windows Tauri took `tauri://localhost` for a remote page
  ("Plugin not found" in T1).
- T6: WebView2 is degraded as WKWebView is (its API is COM through `webview2-com`, every call `unsafe`):
  no response guard after the navigation hooks (which answer `NavigationStarting`, fired for each
  redirect too), no snapshots (`takes_snapshots` false, Capture off with "not available on this system
  yet", the text no longer naming macOS), no native keys, navigation from the page-load event. A
  WebView2 message carries the URL of the document that sent it, so the IPC switch WebKitGTK needs
  during a navigation is not needed there.
- T6: resources on Windows: `SysinfoProcessStats` (the `sysinfo` the process kernel already uses there;
  no new crate), chosen in `wiring`. CPU is `GetProcessTimes` (user + kernel) in milliseconds, start
  times whole seconds since 1970 (all `sysinfo` gives), so the snapshot's clock is milliseconds since
  1970. Memory is the private bytes (`PrivateUsage`, Task Manager's "Commit size"), read with the
  snapshot and kept until the next: like PSS it counts no shared page, so a session's many processes
  add up. Task Manager's "Memory" column is the private working set, which no safe API reads (only
  `NtQuerySystemInformation` or `QueryWorkingSetEx`, both `unsafe`); private bytes read at or above
  it (they count paged-out private pages). Working set (shared pages in full) is the RSS fallback.
  No process sessions: every process is in session 0, which none leads, so a tree is its parent pid
  links only; a parent that started after its child is a reused pid and no parent. Pid 0 (idle) is
  left out. A fresh `System` per snapshot: one kept between samples would hold a handle on every
  process of the machine.
- T6: reveal on Windows: `explorer.exe /select,"<path>"` (`ExplorerSystemRevealer`), Explorer of the
  Windows folder (`SystemRoot`), never one on the search path. Explorer parses its own command line:
  a comma ends `/select`'s value and a quoted whole argument (`"/select,C:\a b"`, what `Command::arg`
  writes for a path with a space) is not read as `/select`, so the argument is written as it is
  (`raw_arg`), the path alone in quotes (a Windows path cannot hold `"`), without `\\?\`. Explorer
  exits 1 even when it did what was asked: its status is not read, and it is not waited for (where
  it is not the shell it would stay). The command line is tested on Windows with a batch file in its
  place that records `%*` (commas and spaces in the name).
- T6: trash on Windows is the `trash` crate's (Recycle Bin, `RecycleItem`: never a permanent delete
  when an entry cannot be recycled), with the identity check unchanged. Its test uses the account's
  real Recycle Bin: ignored, refuses to run without `TACK_TEST_REAL_TRASH=1`, run by CI's Windows job
  only, and empties from the Recycle Bin what it put there. A held folder cannot be renamed on Windows,
  so the swapped-folder trash test stays Unix only.
- T7: the Windows bundle is an NSIS installer for x86_64 (`--bundles nsis`; `bundle.targets` stays
  Linux's), installing for the current user (`installMode` `currentUser`: `%LOCALAPPDATA%\Tack IDE`,
  `HKCU`, no UAC), so the in-app updater runs the next installer as the same user. No `.msi`: Tauri's
  installs per machine, which needs administrator rights.
- T7: WebView2 through `downloadBootstrapper` (silent), Tauri's default and recommendation for a
  small installer: Windows 11 and an up-to-date Windows 10 have WebView2, and the installer fetches
  Microsoft's bootstrapper only where it is missing (the network is needed then). `embedBootstrapper`
  (+1.8 MB) only helps Windows 7, which WebView2 no longer supports; the offline installer adds 127 MB.
- T7: `tack-hook.exe` is the sidecar: the stage script builds `tack-hook.exe` for a `*-windows-*`
  triple and stages it as `tack-hook-<triple>.exe`, which the bundler installs beside `tack-ide.exe`.
  It runs in Git's `sh` (on the PATH on GitHub's runners and with Git for Windows).
- T7: the app updates itself when the bundler marked its executable as the NSIS installer's
  (`tauri::utils::platform::bundle_type`, the same mark the updater reads to ask for
  `windows-x86_64-nsis`): `Installation::WindowsInstaller`. `latest.json` names `windows-x86_64-nsis`
  and `windows-x86_64`, both the `-setup.exe` (Tauri 2's updater takes the installer itself, no zip).
- T7: the updater plugin's install on Windows starts the installer and calls `process::exit` at once,
  skipping the app's shutdown (sessions saved for restore, terminals and jobs ended, the database
  closed, the log flushed). So on Windows `install_update` keeps the verified installer
  (`AppUpdates::take_installer`); the shutdown hands it to `run` (`AfterShutdown`, `AppExit`), which
  runs it after the log is closed: passive, with `/R` when the user chose "Restart to update" (a
  relaunch of the old executable would race the installer replacing it), without it when the app is
  just closed (the next start is the new version). The UI is unchanged: its copy ("restart to use it;
  if you wait, it applies the next time you open the app") holds. `on_before_exit` was set aside: it
  runs inside the install, on an async worker, where the shutdown (which blocks on the runtime) cannot.
- T7: Authenticode is optional, on the installer only, in a job of its own (`windows-sign`: signtool,
  the `.pfx` imported into the runner account's store in one step and removed at the end), as
  `apple-sign` keeps Apple's secrets from the build. The programs inside stay unsigned: signing them
  would happen while bundling, with the certificate in the build job, and a file an installer writes
  has no download mark for SmartScreen. The updater's minisign signature is made after, over the
  signed installer. Certificates issued since June 2023 cannot be exported as a `.pfx` (hardware or
  cloud keys): with one, that step calls the signing service's tool instead.
- T7: the build is one reusable workflow (`windows-bundle.yml`) called by the release and by
  `windows-preview.yml` (a push to `windows-port` or `desktop-ports`), which installs the installer
  silently on the runner, checks the install folder, the bundle mark and the `HKCU` registration, and
  uninstalls it. The release's gate runs on Windows too.
- T5: canonical paths come from `dunce::canonicalize` (the crate Tauri already links), never
  `std::fs::canonicalize`, whose Windows form (`\\?\C:\…`) git refuses ("could not create leading
  directories", read as a host name), a POSIX `sh` mangles (its `?` is a glob) and the user's own paths
  never equal. `dunce` drops the prefix only when a plain path names the same file (no reserved name, no
  path over `MAX_PATH`).
- T5: `shared::AbsolutePath` is the one key on Windows too: separators made `\`, the drive upper case,
  `\\?\` taken off (`dunce::simplified`, pure), so `c:/work/app`, `\\?\C:\work\app` and
  `C:\work\app\` key alike. Git prints `C:/…`: paths read from it go through it. A `RelativePath` splits
  on `\` too on Windows (`..\x` climbs there and is refused) and refuses a `:` in any component (a drive
  would replace the root when joined, a stream names another file's data); it resolves component by
  component, so built paths have the system's separators.
- T5: case is ignored where folders are compared (`shared::is_within`, `is_same_path`: component by
  component, Unicode lower case on Windows, exact elsewhere): known roots, worktree attribution, folder
  trust, followed worktrees, file roots, session folders, workflow projects, path aliases. What is keyed by
  its exact path (an open file, a watcher's event) keeps the spelling Windows gives, which is the same
  wherever the app canonicalizes.
- T5: the UI's paths go through `shared/lib/paths`, its style decided once at startup from the webview's
  user agent (`hostPathStyle`, as `hostKeyPlatform`): on Windows a drive or a share is the root, `\` and
  `/` separate alike, built paths use `\`, case is ignored. Relative paths stay `/`-separated everywhere,
  as the backend sends them (git does too on Windows).
- T5: document URIs on Windows are VS Code's (`file:///c%3A/a/b.ts`), what most servers expect; a server
  that answers `file:///C:/a/b.ts` (rust-analyzer's `url`) is rewritten to the editor's spelling before
  lsp-client, which keys documents by URI, reads it (`withEditorFileUris`, keys of a workspace edit
  included).
- T5: tests name folders that need not exist with `test_support::abs("/work/app")` (`C:\work\app` on
  Windows); a TOML or JSON fixture writes a Windows path as a literal string or with `/` (`\U` is an
  escape there).
- T5: Windows file semantics met by the tests and handled: a locked file cannot be read by another handle
  (the instance-lock tests read once it is let go); a folder that holds an open file cannot be renamed, so
  the old build's data moves with its lock let go on Windows (an old build starting meanwhile holds its
  files open, and the move is refused then); append-only access cannot grow a file; a folder's times are set
  through a handle opened with backup semantics. FIFOs and endless devices do not exist there: those tests
  are Unix only.
- T5: the 11 language tests that "crashed the test program" on Windows were a test bug: a fake's gate
  asserted while holding its mutex, so a failure (the opens failed on `/work/repo`) poisoned it, and its
  `Drop` panicked while unwinding: an abort (`0xc0000409`). The gate now survives a poisoned lock.
- T5: what stays off on Windows, each with its reason in its label: FIFOs and endless devices
  (Unix only); a repository that commits a link (Git for Windows checks it out as a plain file:
  nothing to refuse); the user's own `gpg` stand-in (Git for Windows runs its bundled one first); the
  catalog's watch settling (a second watch of a folder it already watches hears no marker: to diagnose
  on Windows); the sessions whose fake reads its input raw (Unix only since the merge with the ConPTY
  follow-up, as `send_to_session`). The app's pull request tests, whose sessions end through a PTY
  that hung on the runner, run again with the ConPTY fix. One is a possible trust leak to
  check on a Windows machine first: a partial clone's worktree opened as an untrusted project of its
  own is read on the runner, its missing object obtained (Linux and macOS refuse it).
- Merge of T2/T3/T6 with T4: what each side had labelled for the other is settled. T4's "T2"
  labels (trees, job objects) run on Windows now; the tests T2, T3 and T6 had put under T4 (shell
  script fakes) start the Rust fake program (`claude-args`, `flooding-claude`, `gh-pr-42`, the
  `lsp` role, a new `records-args` for the relaunch's stand-in app; the desktop's shell-script
  fixtures are gone), except what is Unix by nature: the output-flow tests that type POSIX shell
  commands, the account's shell (Windows accounts name none) and the raw-input session.
- ConPTY end (T2 follow-up): the hang was not the end but the start. `portable-pty` opens the
  pseudo console with `PSEUDOCONSOLE_INHERIT_CURSOR`, so ConPTY first sends `ESC[6n` and runs
  nothing of the program until the terminal answers; T2's terminal tests answered it by hand, the
  session, run and app tests did not, so their programs never ran and never ended. The flag cannot
  be dropped without our own ConPTY binding (`unsafe`), and the page cannot be relied on (a session
  starts before its page attaches, a page reloads). So the PTY host answers the first query itself
  (`ESC[1;1R`, a new terminal's) and leaves it out of the output (`StartupCursorQuery`, domain,
  tested everywhere; a query split between reads is found; only the first 4 KiB are looked at, and
  later queries are the program's own, for the page). Then the end: ConPTY's output pipe reaches
  EOF only once the pseudo console is closed (its `conhost` holds the write end), so on Windows the
  waiter closes it (drops the master) right after the program exits and its job is ended, then lets
  the reader drain to that EOF (at most 2 s) before publishing the exit: the last output precedes
  the exit. The reader is released from flow control first (`process_ended`), since closing may
  wait for `conhost` to flush what it painted last.
- `claude.cmd` / `codex.cmd` (T3/T4 follow-up), decided against resolving npm's shim: npm's
  `cmd-shim` (7.x) writes `"%_prog%" <args> "%dp0%\<script>" %*` after an `IF EXIST node.exe`
  choice and a variables block, while pnpm, Yarn, Volta and Scoop write shims of their own;
  reading a batch file to guess what it runs would trade a clear refusal for silent misreads (and
  npm's shim already avoids cmd's "Terminate batch job?"). Instead the app's own arguments are made
  plain for `cmd.exe`:
  - Claude: `--settings <file>`. The file is this run's (`<data>/tack-ide/hooks/claude-<pid>.json`),
    shared by its sessions: the settings name only the hook program (sessions are told apart by
    `TACK_SESSION_ID`), so a file per session would hold the same text; one per run keeps a dev
    build and an installed app (different hook programs, the same data folder) apart. Written by
    `PlanLaunchHandler` through a port (`HookSettingsFile`, `PrivateHookSettingsFile`: `0600`,
    written beside and moved into place, left alone when it holds the settings already, so a
    running Claude never sees it change); removed when the run stops (`Activity::stop`), and the
    files of runs whose process is gone are removed at start. Not removed per session: a resumed or
    restarted session needs it again, and it holds nothing secret. On every platform, so one path
    is tested everywhere (Claude documents `--settings <file-or-json>`).
  - Codex: `-c notify=['<program>','codex']`: TOML literal strings take a Windows path as it is and
    hold no `"`; no space either. A program path holding `'` falls back to a basic string (and a
    batch file then refuses it). Codex's profiles would need the user's own `config.toml` or
    `CODEX_HOME`, which the app does not touch.
  - What stays: a session name, model or extra argument holding what `cmd.exe` reads still makes a
    `.cmd` CLI refuse to start, with the reason; Claude Code's native installer (`claude.exe`) has
    no such limit.
- The tests un-ignored by the ConPTY follow-up that typed POSIX commands now type PowerShell on
  Windows (the run with a child and its URL, the app's shutdown with a background job, the flooded
  terminal quit with the app); a stopped language server's waiter reports code 1 there
  (`TerminateProcess`), not a signal. The fake Codex reads its input, as the real one does: a
  Windows console echoes typed text only while the program reads it. A helper that sends its
  output elsewhere still holds the command's pipe on Windows (a child inherits every inheritable
  handle of its parent, and `std` offers no handle list without `unsafe`), so the marker's
  "helper left running" test is Unix only; the marker serves the login shell, which only Unix reads.
- A batch file started in a PTY on Windows drops the `\\?\` of a canonical path from its folder and
  its own path where the plain form reads the same (`process::start_path`), found by the
  batch-file tests:
  `cmd.exe` cannot use a `\\?\` folder ("UNC paths are not supported"), falls back to the Windows
  folder, and npm's `%~dp0` then names nothing. A text rule like `dunce`'s (drive path under
  `MAX_PATH`, no `.`/`..`, no name ending in a dot or space, no device name), written in the
  `process` kernel rather than taking `dunce` as a dependency. Only batch files: other programs
  keep the session's folder, which is compared with what they report (Codex's rollout `cwd`, the
  hooks' `cwd`); Codex's locator takes the plain form as the same folder (and, with T5, compares
  case-free). The follow-up this left (a Claude started through `claude.cmd` reporting the plain
  form in its hooks, read as a move) is settled by T5: the folders sessions start in are
  canonicalized through `dunce` (projects, worktrees), which drops `\\?\` wherever the plain form
  reads the same (the rule `start_path` follows), so a batch file starts in the session's folder as
  it is and its hooks report that same text. `start_path` stays as the guard for a canonical path
  from anywhere else.
