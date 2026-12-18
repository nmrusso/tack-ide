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
