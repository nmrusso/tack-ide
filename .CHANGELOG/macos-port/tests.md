# Tests: Tack IDE on macOS

## Test Scenarios
- S1 CI — the gate on macos-14 and ubuntu; Linux-only adapter tests carry `#[cfg(target_os = "linux")]` and a macOS counterpart where one exists.
- S2 infrastructure (crates/process, crates/terminals) — a session with a background job and a grandchild: after stop, no process of it is alive (macOS and Linux).
- S3 infrastructure (login_environment) — with a bare PATH and a fake zsh, the resolved PATH has the user's folders; fallback has /opt/homebrew/bin and /usr/local/bin.
- S4 infrastructure (crates/resources) — the macOS adapter reports a child's CPU and memory for a busy test process.
- S5 infrastructure (providers hook socket) — a frame from the same uid is accepted; the peer check uses LocalPeerCred on macOS.
- S6 UI (shortcuts) + app — shortcut labels render ⌘ on macOS; the Edit menu exists on macOS.
- S7 infrastructure (files) — reveal runs `open -R <path>`; trash moves a scratch file to the trash (macOS only).
- S8 CI (release.yml) — the macOS job checks the .app holds tack-hook and latest.json has the darwin entries.
- S9 app (updater) — the updater picks the .app.tar.gz for darwin and refuses one whose signature is not the app's key.

## Coverage Notes
The real app on a Mac (dock, Finder launch, notarization prompts) is checked by hand before release.
