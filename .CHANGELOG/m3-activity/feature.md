# M3 + M3b — Session status and subagents

## Context
Sessions run agents for long stretches; the user needs to see at a glance which one is working, which
one waits for them and, for Claude, what its subagents are doing. Everything starts with a reliable
signal from the CLI to the app (T1), which status (T2) and subagents (T3) consume.

## Behavior
- Claude sessions are launched with `--settings <json>` that subscribes the hooks SessionStart,
  UserPromptSubmit, PreToolUse, PostToolUse, Notification, Stop, SubagentStart, SubagentStop and
  SessionEnd to `aiside-hook`. The user's `~/.claude/settings.json` is never touched; their hooks keep
  running next to ours.
- `aiside-hook` sends each payload to the app over a private Unix socket, tagged with the session's
  `AISIDE_SESSION_ID`. It never blocks Claude: 1.5 s budget for everything, always exit 0, no output.
- The app decodes each frame into a typed `ActivityReported` (per session) on the activity bus, read
  through the `ActivitySource` port.
- Without `aiside-hook` next to the app, or with the socket taken, the app runs on without hooks.

## Acceptance Criteria
See PLAN.md › Acceptance (same lines).

## Key Decisions
- **Where the listener lives**: Provider module infrastructure (`HookSocketListener`), because §3.5
  gives the `ActivitySource` port to the Provider module and lists the hook listener as an infra
  adapter. Its lifecycle belongs to the process, so the composition root owns it (`activity.rs`:
  start before wiring providers, stop on `RunEvent::Exit`) through `providers::wiring::HookListener`.
- **`aiside-hook` under `apps/`**, not `crates/`: it is an executable, not a layered module, so the
  arch rules are not bent for it. Synchronous, no tokio; depends only on `serde_json` and `nix`.
- **Socket path passed explicitly**: the app sets `AISIDE_HOOK_SOCKET` on the session (via
  `PlannedLaunch.env`), so app and hook never disagree; the hook falls back to the same default
  (`$XDG_RUNTIME_DIR/ai-sessions-ide/hooks.sock`, else `/tmp/ai-sessions-ide-<uid>/hooks.sock`).
- **Security**: socket dir 0700 and owned by us (a dir of another user is refused, an open one is
  closed), socket 0600. A stale socket is removed; a live one (another instance) is left alone and
  this instance runs without hooks.
- **Ordering**: connections are served one at a time on one thread, so activity is published in
  arrival order; each client gets 2 s to send its frame.
- **Tolerant decoding**: unknown fields ignored, mistyped fields = missing, unknown or incomplete
  events become `ClaudeHook::Other`. `tool_input` is kept raw (`serde_json::Value`) for T3's summary.
- `--settings` hooks have no `matcher` (every tool matches) and a 10 s Claude-side timeout backstop.

## Wire protocol (aiside-hook → app)
One frame per connection: `u32` big-endian length N (1 ..= 8 MiB), then N bytes of JSON:
`{"v": 1, "provider": "claude", "session_id": "<AISIDE_SESSION_ID>", "payload": {<hook stdin>}}`.
A payload over the limit loses `tool_response`; if still too big it is dropped. No session id or
non-JSON stdin: nothing is sent.

## Spike (T1, 2026-12-13, claude 2.1.346, `--model haiku`)
Temp git repo, logging hook in `--settings`, `--debug-file` on.
- Run 1 (`claude -p`, one subagent, `--dangerously-skip-permissions`): SessionStart, UserPromptSubmit,
  PreToolUse(Agent), SubagentStart, PreToolUse/PostToolUse(Bash, with `agent_id`/`agent_type`,
  `duration_ms`), SubagentStop (`agent_transcript_path`, `last_assistant_message`),
  PostToolUse(Agent), Stop, SessionEnd(`reason: other`). The §3.5 Agents table holds.
- `AISIDE_SESSION_ID` from the environment reaches the hook processes.
- `-p` mode fires no Notification (a permission denial in `-p` neither). An interactive run in a PTY
  (trust dialog accepted, Bash permission prompt) fired `Notification` with
  `notification_type: "permission_prompt"`, `message: "Claude needs your permission"`.
- **The user's hooks still run**: the debug log shows, in the same run, the user's
  `SessionStart:startup` hooks from `~/.claude/settings.json` (`cbm-session-reminder`,
  `cbm-refresh-bg`) and plugin hooks (memsearch, understand-anything) finishing with status 0 next to
  ours; `cbm-refresh-bg`'s side effect (a line for the spike cwd in `~/.claude/logs/cbm-refresh.log`)
  appeared. The user's `PreToolUse Grep|Glob` hook was not exercised (the subagent had no Glob tool).
  `~/.claude/settings.json` was not modified.
- Claude treats a hook's plain stdout as context ("Hook output does not start with {, treating as
  plain text"): `aiside-hook` must print nothing.
- Final check with the built `aiside-hook` and the exact `--settings` the app builds: frames arrived
  for SessionStart, UserPromptSubmit, Stop, SessionEnd; each hook ran in 3–13 ms with status 0.
- Fixtures (paths anonymized): `crates/providers/tests/fixtures/claude-2.1.346/*.json`.

## Session status (T2)

### Status model
`Starting → Running → Working | Waiting(Permission | Question | PlanApproval | Unknown) | Idle →
Exited(code) | Failed(msg)`. `Running` stays: the CLI runs but has not said what it does yet (a CLI
without hooks that printed nothing). Running/Working/Waiting/Idle all count as "its CLI runs"
(`Session::is_running`). UI: `SessionStatusView` adds `{state:"working"}`,
`{state:"waiting", reason: "permission"|"question"|"planApproval"|"unknown"}`, `{state:"idle"}`.

### Mapping (sessions `ProviderActivityMapper`, over the Provider contract)
| Signal | Activity |
| ------ | -------- |
| `UserPromptSubmit`, `SubagentStart`, main-agent `PreToolUse`/`PostToolUse` | Working |
| `PreToolUse` `AskUserQuestion` / `ExitPlanMode` | Waiting Question / PlanApproval |
| `Notification` `permission_prompt` (recorded) | Waiting Permission |
| `Notification` `elicitation_dialog` / `idle_prompt` / `auth_success` (Claude docs) | Waiting Question / Idle / nothing |
| `Notification` any other type or none | Waiting Unknown |
| `Stop`; main-agent `PostToolUseFailure` with `is_interrupt` (Esc during a tool) | Idle |
| main-agent `PostToolUseFailure` without `is_interrupt` | Working |
| `SessionStart` `startup`/`resume`/`clear` | Started: Idle, and its `session_id` becomes the session's provider session id (new after `/clear`) |
| `SessionEnd` (not `clear`/`logout`/`resume`) | Exited(0), only if it names the session's own Claude session id; the terminal's exit brings the real code |
| tool hooks inside a subagent, `SubagentStop`, `SessionStart compact`, unknown hooks | nothing (still "the CLI reports") |
| Codex `agent-turn-complete` | Idle |

### Rules (`Session`)
- Only a running, open session has activity; reports older than the last applied one are ignored
  (`at` ordering); a restart makes the old CLI's reports stale.
- Output activity (terminal byte counts, never content; `CountTerminalOutput`, polled every 500 ms
  by `SessionOutputJob`) drives the status only while the CLI does not report: always for Codex,
  and for Claude until its first hook (Claude without the hook pipeline would otherwise stay
  Working forever after its banner). Printing → Working, never over a Waiting, and not within
  `quiet_before_idle` of a report (the CLI redrawing after `agent-turn-complete`). Quiet for
  `quiet_before_idle` (3 s) after Working → Idle.
- Claude with hooks: Esc interrupts a turn without any hook, but Claude animates a spinner while it
  works, so Working with no output and no report for `spinner_quiet_before_idle` (10 s) → Idle. The
  next hook still sets the status.
- `/clear` (and `/resume` inside Claude) starts another Claude session id: `SessionStart` adopts the
  reported id in the aggregate (persisting it is M2's), so the later `SessionEnd` matches it and a
  resume uses it. Any `SessionStart` naming another id for the same app session is adopted.
- Attention: turning Waiting, or Idle after Working ≥ `finished_after` (30 s) →
  `SessionAttentionRequested`, right after the `SessionStatusChanged`. Timings:
  `ActivityTimings`, set through `SessionHandlers::with_timings` (no Settings module yet).

### Codex
`codex -c 'notify=["<aiside-hook>", "codex"]'` + `AISIDE_HOOK_SOCKET` (TOML-escaped path). Codex
appends the JSON as the last argument and writes nothing to stdin; `aiside-hook codex <json>`
forwards it with `"provider": "codex"`. The override replaces a `notify` of the user's
`~/.codex/config.toml` for that session (Codex takes one program). Verified: `codex --help`
(`-c` parses TOML) and the 0.169.0 binary (`legacy_notify`, `agent-turn-complete`, `thread-id`,
`turn-id`, `input-messages`, `last-assistant-message`); payload fixture is synthetic
(`crates/providers/tests/fixtures/codex-0.169.0/`). Codex never runs in tests.

### OS notifications
- `tauri-plugin-notification` 2.8 (registered in the composition root's `setup`), sent from Rust
  (`OsAttentionNotifier` gateway): title = session name (provider name when unnamed), body = the
  reason text. The texts come from the UI's i18n through `set_notification_texts`; none are written
  in Rust, so nothing is sent until the UI sets them.
- Not for the session the user looks at (`set_active_session`, called by the UI on tab switch) while
  the app's window has the focus (`WindowFocusGateway` follows `WindowEvent::Focused` of the windows
  open at setup → `SetWindowFocus`; it starts from their current focus), nor closed ones.
- Click: on Linux the plugin adds the freedesktop `default` action and reports it as `tap` over
  D-Bus when the notification server supports actions (GNOME, KDE, dunst…). The app then
  unminimizes/focuses its window and emits `focus-session { sessionId }`. A server without actions
  just shows the notification. Not verified by hand on a desktop (tests never open a window).
- `next_waiting_session({ activeSessionId })` → id or null, tab order after the active one,
  wrapping, the active one excluded (`Ctrl+Shift+J`).

## Agents (T3)
New crate `crates/agents` (TECHNICAL.md §3.5 Agents, R17). It consumes the Provider module's
`ActivitySource`; nothing in `providers` or `sessions` changed.

- **Model**: `SessionAgents` (per session: its `AgentRun`s plus the pending `Agent` launches) is
  where correlation lives; `AgentRun` is the subagent (id = Claude `agent_id`, parent = session or
  the launching subagent, type, description, started/finished, running tools, tool count, last
  hook / transcript write, transcript path, last message, status
  `Running | Stalled{tool, since} | Silent{since} | Done | Failed{reason}`).
- **Correlation**: `SubagentStart` carries no `tool_use_id` (spike payloads). Claude writes
  `agent-<id>.meta.json` next to the subagent's transcript (`toolUseId`, `description`,
  `agentType`; seen on real 2.1.346 sessions), so the subagent takes exactly the pending launch
  with that `toolUseId` (or, if its `Agent` call was not heard, the record's description). The
  file is read through `AgentTranscriptReader::launch_of` on each signal of the subagent until it
  is found. Without it (fallback), a starting subagent takes the oldest pending launch of its
  `agent_type` (a launch without `subagent_type` is the default type), then the oldest untyped
  one; when the record shows up later it corrects the guess (`AgentUpdated`) and the guessed
  launch goes back to the pending ones. Pending launches end when their `Agent` call
  returns, when the main agent's turn ends (`Stop`: denied launches) or with the session. A
  subagent heard of first through a tool hook (app started late) starts then.
- **Nesting**: a `PreToolUse(Agent)` carrying an `agent_id` is a launch by that subagent (and a
  tool of it); the launched run's parent is it.
- **Tools**: a subagent's `PreToolUse`/`PostToolUse` (with `agent_id`) keep its running calls;
  the current tool is the oldest one running; `PostToolUseFailure` (subscribed since T2b) ends a
  failed call like `PostToolUse`. A call whose finish never came is dropped when the next batch
  starts (a call started > 2 s before a new one).
- **Stall rules** (domain, thresholds `StallThresholds`, default N = 5 min, M = 3 min): with a
  tool running only the tool's time counts (`Stalled` after N with that tool); with none,
  `Silent` after M without hooks nor transcript writes (mtime, read by the 15 s job). Each state
  is reported once (`AgentStalled`); new activity → `AgentUpdated` back to running.
- **End**: `SubagentStop` → `Done` with `last_assistant_message` (its `agent_transcript_path`
  replaces the derived one); `SessionEnd` → still-running ones `Failed("session ended")`; a
  failed `Agent` call (`PostToolUseFailure`) → its subagent `Failed` with the error, or
  `"interrupted"` (`is_interrupt`).
- **Closed sessions**: `SessionClosed` (Session module bus) → `ForgetSessionAgents`: its runs are
  dropped and its transcript watches stopped; nothing is published.
- **Transcripts**: `<session transcript without .jsonl>/subagents/agent-<id>.jsonl`. The reader
  pages complete lines only (a line without `\n` is still being written); entries: user text,
  assistant text, tool use (summarized), tool result (cut at 2000 chars, `isError`), anything
  else `raw` (cut at 500); attachments / API request records / thinking are hidden. The watcher
  uses `notify` on the `subagents/` folder plus a 1 s read as a backstop (the folder may not
  exist yet), one thread per watch, pages of ≤ 200 lines.
- **Notifications**: going `Silent` shows an OS notification titled with the run's label
  (description › type › id) and the UI's translated text (`set_agent_notification_texts`,
  `{minutes}` filled); none until the UI sets it (same rule as the status notifications). The
  notification plugin is registered by T2 in `setup`; T3 only uses it.
- **Contract for T4** (`bindings.ts`): `listSessionAgents({sessionId}) → AgentRunView[]`,
  `readAgentTranscript({sessionId, agentId, fromLine?}) → TranscriptPageView`,
  `watchAgentTranscript({sessionId, agentId, fromLine?}, onLines: Channel<TranscriptPageView>)`,
  `unwatchAgentTranscript({sessionId, agentId})`, `setAgentNotificationTexts({silent})`; event
  `agentsChanged` (`agents-changed`): `{ change: "started" | "updated" | "stalled" | "finished",
  sessionId, run: AgentRunView }`. Times are ms since the epoch (numbers).

