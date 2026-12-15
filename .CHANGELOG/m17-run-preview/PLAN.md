# M17 — Run the program, preview its UI, mark it and send it to the session

Goal: run the project's program inside the app, see its output and its UI side by side with the session, and
point at the UI (element, region, annotations) to hand it to the agent as an image plus context — for the
session or for any subagent's worktree, so each one's work can be run and seen.

Decisions (user, 2026-12-14): runs follow the context — selecting a subagent runs/shows its worktree; several
runs can be up at once (one per worktree).

Doc refs: TECHNICAL.md §3.5 Session, Project (context, worktrees), Files, Settings; §5 Layout.

## Acceptance
- [x] Run configurations per project: detected (package.json scripts, Cargo bins, Makefile targets, docker compose) plus user-defined (command, cwd relative to the worktree, env, port var name, URL pattern); stored in the app (per project), editable in Project settings → Run.
- [x] Run follows the context: Run starts the configuration in the current context's worktree (session or selected subagent); each run is keyed by (configuration, worktree); several can run at once; the sidebar session/subagent row shows a running indicator.
- [x] Ports: if the configuration declares a port var (e.g. `PORT`), a free port is assigned per worktree when the default is taken; the URL is detected from the output (first `http://localhost:<port>` or the pattern) and shown.
- [x] Run panel: a terminal pane per run (plain PTY, read/write), with Start / Stop (process group) / Restart, exit status, and "Open preview" when a URL is known.
- [x] Preview panel: embedded browser (URL bar, back/forward/reload, devices width presets) opened as a pane next to the session; it follows the context's run (switching to a subagent shows its run's URL, or offers to start it).
- [x] Element mode: hover highlights an element with its selector, classes and size; click marks it; Esc returns to navigation. Capture mode: drag a region. Each mark becomes an annotation (screenshot + selector/size/URL + optional note); a counter shows annotations.
- [x] "Send to session": saves the screenshot(s) as files under the app's data dir and pastes into the context's session prompt (bracketed paste, not submitted) the image paths (Claude Code attaches them as images) plus a short context block per annotation (URL, selector, size, note, source file if known). For a subagent context, the message goes to the parent session naming the subagent. Codex: verify how it takes images; fallback = paths + text.
- [x] Source location (best effort): in dev builds, map the marked element to its component file/line when the framework exposes it; otherwise selector only.
- [x] Sidebar "Running" section (all projects): every live run with its configuration, the session/subagent (worktree) it belongs to, port/URL, uptime and status; click focuses its run pane (and preview); Stop / Restart per run and "Stop all"; a count badge on the section header so you see how many are up when switching sessions.
- [x] Runs stop when the app closes (optional "keep running" later); runs are not restored on startup.
- [x] Gate green.

## Tasks
- [x] T0 Spike: embedded preview on Tauri 2 / Linux (WebKitGTK) — agent: rust-feature-builder
  - Child webview in the main window (or a dedicated pane window) loading `http://localhost:<port>`; inject an initialization script for element picking + messaging back; native snapshot of the webview (webkit2gtk `get_snapshot` via `with_webview`) for element/region capture; cookie/storage isolation; record findings in feature.md. Decide: child webview vs separate window vs iframe+proxy.
- [x] T1 Backend: runs module (configs, detection, run lifecycle per (config, worktree), port allocation, URL detection, snapshots, send-to-session via the sessions `type_into_session`/SendToSession contract) — agent: rust-feature-builder
  - Depends on: T0.
- [x] T2 UI: Run panel, Preview pane with Element/Capture/Annotations, Project settings → Run, sidebar indicators — agent: ui-feature-builder
  - Depends on: T1.
