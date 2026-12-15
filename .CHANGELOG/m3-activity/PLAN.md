# M3 + M3b — Session status and subagents

Goal: every session shows what its agent is doing (working / waiting with reason / idle / exited) and, for Claude, the tree of subagents with their current tool, timings, live transcript and stall detection — with OS notifications when something needs the user.

Doc refs: TECHNICAL.md §1.1 (R10, R17), §3.5 Provider (status) and Agents (subagents), §5, §8.

Scope notes: branched from M1 backend. Hooks are injected with `claude --settings <json>` and must add to, never replace, the user's own hooks (verify once with a real `claude -p` run using a cheap model, in a temp repo, as a spike; tests use fakes).

## Acceptance
- [x] Given a Claude session, Then hook events reach the app through a small `aiside-hook` binary over a Unix socket in `$XDG_RUNTIME_DIR`, tagged with `AISIDE_SESSION_ID`; the user's `~/.claude/settings.json` is untouched and their hooks still run.
- [x] Given `UserPromptSubmit`/tool hooks → Working, `Notification` → Waiting (Permission / Question / PlanApproval / Unknown), `Stop` → Idle, process exit → Exited.
- [x] Given a Codex session, Then `notify` via `-c` drives what it can, and output activity is the fallback for Working/Idle.
- [x] Given a background session turns Waiting, Then an OS notification appears; clicking it activates that session; `Ctrl+Shift+J` jumps to the next waiting session.
- [x] Given a Claude session launches subagents, Then the Agents tab shows the tree (type, description, elapsed, current tool with input summary and since when, tool count) and each subagent's live transcript, readable.
- [x] Given a subagent runs one tool longer than N minutes, Then it is flagged with the tool; given no hooks and no transcript writes for M minutes, Then it is flagged Silent and an OS notification is sent (N, M configurable).
- [x] Tabs show a status dot and an active-subagents counter (alert when one is Silent). (Later: on the sidebar session rows, M1 T6.)
- [x] Gate green.

## Tasks
- [x] T1 Hook pipeline — agent: rust-feature-builder
  - Scope: `aiside-hook` binary (workspace member, tiny, no tokio needed), Unix socket listener (infra) with framing and per-session routing, Claude `--settings` hooks JSON in `LaunchPlan` (all events in TECHNICAL.md §3.5 Agents table + Notification/Stop/SessionStart/SessionEnd/UserPromptSubmit), `ActivitySource` port; recorded payload fixtures from the spike as contract tests.
- [x] T2 Session status — agent: rust-feature-builder
  - Scope: status mapping into `SessionStatus` (Working/Waiting(reason)/Idle), Codex notify + output-activity fallback, OS notifications (`tauri-plugin-notification`), `session-changed` status events.
  - Depends on: T1
- [x] T3 `agents` module (subagents) — agent: rust-feature-builder
  - Scope: `crates/agents` per §3.5 Agents: `AgentRun`, events, transcript reader for `<session>/subagents/agent-<id>.jsonl`, stall detection job, Tauri commands/events.
  - Depends on: T1
  - Parallel with: T2
- [x] T4 Status and Agents UI — agent: ui-feature-builder
  - Depends on: T2, T3
