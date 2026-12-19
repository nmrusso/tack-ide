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
  whose arguments are not plain (`PtyError::UnsafeBatchArgument`). For T3: Claude's
  `--settings <json>` and Codex's `-c notify=[…]` hold `"`, so with `claude.cmd`/`codex.cmd` the
  hook settings must reach the CLI through a file, or the session will not start.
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
  the raw-input session test stays T4 (the fake would need the console API to read raw, and
  `unsafe` is forbidden). The PTY tests that wait for a process to end (a terminal's program, a
  session's CLI, a run) are ported to the fake programs but hung on the Windows runner (ConPTY's
  end, the terminals' session end): T2's, labelled so. `trusting_everything` (test-support)
  trusts `/` as every folder, also on Windows, where no path starts with it.

