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
