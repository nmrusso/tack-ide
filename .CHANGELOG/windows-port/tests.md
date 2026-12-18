# Tests: Tack IDE on Windows

## Test Scenarios
- S1 CI — the gate on windows-2022 and ubuntu; Unix-only tests gated by name; shell-script fakes replaced by small Rust fake binaries.
- S2 infrastructure (crates/process, crates/terminals) — a session with a grandchild: after stop, the job object holds no process; spawns use CREATE_NO_WINDOW.
- S3 infrastructure (hook) — a frame over the pipe from the same user is accepted; another user's is refused; tack-hook.exe found next to the app.
- S4 infrastructure (environment) — `claude` resolves to claude.cmd through PATHEXT; `Path` and `PATH` read alike.
- S5 domain + UI — paths differing only by case or separator compare equal; documentUri for C:\ is file:///c%3A/… as language servers expect.
- S6 app — the main window's origin http://tauri.localhost is allowed, any other refused.
- S7 infrastructure (resources) — the Windows adapter reports a child's CPU and memory.
- S8 CI (release.yml) — the Windows job checks the installer holds tack-hook.exe and latest.json has windows-x86_64.

## Coverage Notes
The real app on Windows (installer, SmartScreen, Claude Code hooks) is checked by hand before release.
