# M3 + M3b — Tests

## Test Scenarios
| Id | Layer | Given / When / Then | Test file |
| -- | ----- | ------------------- | --------- |
| S1 | domain | LaunchPlan with an ActivityHook: Claude gets `--settings` subscribing the subscribed events (10 since T2b) to `'<hook>' claude`, env `AISIDE_HOOK_SOCKET`; Codex unchanged; no hook → no settings | `crates/providers/src/domain/services/launch_plan.rs` |
| S2 | domain | ActivityHook: absolute UTF-8 paths only; command single-quotes the program | `crates/providers/src/domain/model/activity_hook.rs` |
| S3 | application | PlanLaunch `with_activity_hook` plans Claude with the hook settings and socket env | `crates/providers/tests/application/plan_launch.rs` |
| S4 | infra | Listener on a temp socket: frame → `ActivityReported` of its session, in order; dir 0700 / socket 0600; open dir closed; dir of another user refused | `crates/providers/tests/infrastructure/hook_listener.rs` |
| S5 | infra | Bad frames (no/invalid session, other version/provider, no event name, not JSON, oversized, cut short, empty, silent client) dropped; listener keeps serving | `crates/providers/tests/infrastructure/hook_listener.rs` |
| S6 | infra | Stale socket replaced; live socket not taken over (AddrInUse); non-socket file left alone; stop/drop removes the socket | `crates/providers/tests/infrastructure/hook_listener.rs` |
| S7 | contract | Recorded claude 2.1.346 payloads decode into typed hooks; unknown fields ignored, mistyped = missing, unknown event → Other | `crates/providers/tests/infrastructure/claude_hook_contract.rs` |
| S8 | e2e | `aiside-hook` binary: forwards payload + session to the given socket / runtime-dir default; exits 0 silently with no listener, a deaf listener, endless stdin, no session, bad JSON; oversized payload drops `tool_response` | `apps/aiside-hook/tests/forward.rs` |
| S9 | e2e | `aiside-hook` binary → real `HookListener` → typed `ActivityReported` | `apps/aiside-hook/tests/forward.rs` |
| S10 | composition | Activity pipeline: program next to the app, hook only when listening, frames reach `ActivitySource`, stop removes the socket, no program / socket taken → no hook | `apps/desktop/src-tauri/tests/activity.rs` |
| S11 | gate | `arch-check` green | — |
| S12 | domain | Session activity: Working/Waiting/Idle from reports; attention on Waiting and on Idle after ≥ 30 s Working; stale (`at`) reports, starting/exited/failed/closed sessions ignored; `Ended` only for its own CLI session; restart makes old reports stale; output → Working (not over Waiting, not right after a report), quiet 3 s → Idle for Codex and for Claude before its first hook; timings configurable | `crates/sessions/src/domain/model/session.rs` |
| S13 | application | ReportSessionActivity: statuses and attention events in order, stale report, closed/exited ignored, Ended, unknown session | `crates/sessions/tests/application/report_session_activity.rs` |
| S14 | application | TrackSessionOutput: Codex Working while printing, Idle after 3 quiet s, Finished attention after a long turn; Claude follows output only until its first hook; nothing printed stays Running; exited ignored | `crates/sessions/tests/application/track_session_output.rs` |
| S15 | application | NotifySessionAttention: name + reason text, provider name when unnamed, not for the active or a closed session, nothing before the UI sets texts; invalid active id rejected | `crates/sessions/tests/application/notify_session_attention.rs` |
| S16 | application | NextWaitingSession: tab order after the active one, wrap-around, active excluded, no active → first tab, follows reorder; invalid id rejected | `crates/sessions/tests/application/next_waiting_session.rs` |
| S17 | infra (fixtures) | Mapping driven by the recorded claude 2.1.346 payloads (and variants of them) and the Codex payload, through the real socket, Provider decoding and the sessions' feed | `crates/sessions/tests/infrastructure/activity_mapping.rs` |
| S18 | integration | Hook frames through the real `HookListener` → session status (working → waiting permission → working → idle); another CLI session's `SessionEnd` ignored; unknown session ignored; Codex in a real PTY: Working from its output, Idle when quiet | `crates/sessions/tests/infrastructure/activity_status.rs` |
| S19 | contract | Codex `notify` payload → `CodexNotifyEvent`; unknown type kept, mistyped fields missing, no type / not an object dropped | `crates/providers/tests/infrastructure/codex_notify_contract.rs` |
| S20 | domain/app | Codex with an ActivityHook gets `-c notify=["<hook>", "codex"]` (TOML-escaped) + socket env | `crates/providers/src/domain/services/launch_plan.rs`, `crates/providers/tests/application/plan_launch.rs` |
| S21 | e2e | `aiside-hook codex <json>`: forwards the last argument without reading stdin; no/invalid JSON → nothing; reaches the real listener as Codex activity | `apps/aiside-hook/tests/forward.rs` |
| S22 | application | CountTerminalOutput: bytes printed per terminal, still handed to the output, kept after exit, unknown/invalid id errors | `crates/terminals/tests/application/count_terminal_output.rs` |
| S23 | composition | `next_waiting_session`, `set_active_session`, `set_notification_texts` reachable through the invoke handler; typed error | `apps/desktop/src-tauri/tests/session_commands.rs` |
| S24 | domain | Claude with hooks Working and silent (no output, no report) for 10 s → Idle; silence counts from the last hook too; hooks still win; a silent wait stays; configurable | `crates/sessions/src/domain/model/session.rs` |
| S25 | integration | A Claude session Working by hook in a real PTY that prints nothing turns Idle | `crates/sessions/tests/infrastructure/activity_status.rs` |
| S26 | application | The active session is notified while the window is not focused, not once it is focused again | `crates/sessions/tests/application/notify_session_attention.rs` |
| S27 | domain | `SessionStart` (Started) adopts the reported Claude session id; the old id's `SessionEnd` is ignored, the new one's ends it; a start without id keeps the own one | `crates/sessions/src/domain/model/session.rs` |
| S28 | integration / infra | `/clear`'s `SessionStart` with a new id through the socket → the view's provider session id changes and that id's `SessionEnd` exits it; SessionStart startup/resume/clear map to Started | `crates/sessions/tests/infrastructure/activity_status.rs`, `activity_mapping.rs` |
| S29 | contract / infra | `PostToolUseFailure` subscribed (10 events) and decoded (synthetic fixture: tool, error, is_interrupt); main agent → Working, interrupted → Idle, inside a subagent → nothing | `crates/providers/tests/infrastructure/claude_hook_contract.rs`, `crates/sessions/tests/infrastructure/activity_mapping.rs` |

### T3 — Agents (subagents)
Ids `A*` so they never clash with the status task's.

| Id | Layer | Given / When / Then | Test file |
| -- | ----- | ------------------- | --------- |
| A1 | domain | Tool input summary: Bash command on one line, cut to 120 chars (never mid-character); file tools → path; Grep/Glob → pattern (+ `in <path>`); WebFetch/WebSearch/Agent/Skill/TodoWrite; unknown tool → first text input; no object → empty | `crates/agents/src/domain/services/tool_input_summary.rs` |
| A2 | domain | AgentId: Claude ids valid; empty, `/`, `..`, `.`, spaces, non-ASCII, >128 rejected; subagent transcript path derived from the session transcript | `crates/agents/src/domain/model/agent_id.rs`, `…/services/subagent_transcript_path.rs` |
| A3 | domain | Correlation: a starting subagent takes the oldest pending `Agent` launch of its type (untyped = default), parallel launches match in order, another type does not match; launch from a subagent → nested run; launches dropped on `Agent` return / main turn end / session end | `crates/agents/src/domain/model/session_agents.rs` |
| A4 | domain | AgentRun: tool start sets current tool + count; finish by id (or oldest of that name); parallel batch keeps the oldest as current; a new batch drops calls whose finish never came; Done keeps last message; ended runs change no more; label = description › type › id | `crates/agents/src/domain/model/agent_run.rs` |
| A5 | domain | Stall rules with a fixed clock: tool > N (5 min) → Stalled(tool, since), once; a running tool never makes it Silent; no tool + no hook/transcript write > M (3 min) → Silent(since); new activity → Running; ended runs never flagged; a Silent whose `since` moved is not re-reported | `crates/agents/src/domain/model/agent_run.rs`, `…/session_agents.rs`, `…/types/agent_status.rs` |
| A6 | application | RecordAgentActivity from claude 2.1.346-shaped hooks: type/description/parent/transcript; current tool + summary + since; PostToolUse clears it; SubagentStop → done + last message; SessionEnd → failed; nested launch; main-agent hooks, unknown hooks, invalid agent ids and Codex activity change nothing; events in order | `crates/agents/tests/application/record_agent_activity.rs` |
| A7 | application | DetectStalledAgents: stalled at 5 min with the tool (once), silent at 3 min using the transcript's last write, running again on a hook, finished never flagged | `crates/agents/tests/application/detect_stalled_agents.rs` |
| A8 | application | ListSessionAgents in start order; unknown session → empty; bad id → InvalidSessionId | `crates/agents/tests/application/list_session_agents.rs` |
| A9 | application | ReadAgentTranscript: tail by default (200 lines), from a line when given, the `SubagentStop` path wins; unknown agent / bad id rejected | `crates/agents/tests/application/read_agent_transcript.rs` |
| A10 | application | Watch/unwatch: watcher gets the transcript path and line; re-watch replaces (old stopped); unwatch idempotent; unknown agent not watched | `crates/agents/tests/application/watch_agent_transcript.rs` |
| A11 | application | Silent → OS notification with the UI's text (`{minutes}` filled) and the run's label; nothing before the UI sets texts | `crates/agents/tests/application/notify_silent_agent.rs` |
| A12 | infra | JSONL reader on a synthetic claude 2.1.346-shaped transcript: readable entries (user/assistant text, tool use summarized, tool result incl. error and block content, unknown kind and non-JSON → raw; bookkeeping lines and thinking hidden); page from a line; tail; a line without `\n` waits; long result cut at 2000 chars; missing file empty; mtime as last write | `crates/agents/tests/infrastructure/transcript_reader.rs` |
| A13 | infra | `notify` watcher: new lines arrive through notify alone (60 s poll); from a line sends what is there first; a folder created later is followed (poll); a stopped watch sends nothing | `crates/agents/tests/infrastructure/transcript_watcher.rs` |
| A14 | infra | Stall job thread flags a silent subagent on its own; stop is idempotent | `crates/agents/tests/infrastructure/stall_detection_job.rs` |
| A15 | presentation | `ActivitySource` → event handler → subagent recorded | `crates/agents/tests/presentation/event_handlers.rs` |
| A17 | domain | Recorded launch (`.meta.json`) takes exactly its pending launch; a later record corrects the guess and frees it; a record never heard of still describes; a failed `Agent` call fails its run (error / `interrupted`) and drops its pending launch | `crates/agents/src/domain/model/session_agents.rs` |
| A18 | application | Exact correlation through hooks with the recorded launch; late record corrects (`updated`); not read again once known; a failed subagent tool is over; an interrupted `Agent` call fails its subagent | `crates/agents/tests/application/record_agent_activity.rs` |
| A19 | infra | `.meta.json` next to the transcript → `AgentLaunch`; missing, broken, without `toolUseId` or not an object → none | `crates/agents/tests/infrastructure/transcript_reader.rs` |
| A20 | application / presentation | ForgetSessionAgents drops a session's runs and stops its watches (idempotent, other sessions kept, bad id rejected); `SessionClosed` on the sessions bus forgets them | `crates/agents/tests/application/forget_session_agents.rs`, `crates/agents/tests/presentation/event_handlers.rs` |
| A16 | composition | Commands through the app's invoke handler: `list_session_agents`, `read_agent_transcript` (temp transcript), `unwatch_agent_transcript`, `set_agent_notification_texts`; errors carry `kind` (`notFound`, `invalidInput`) | `apps/desktop/src-tauri/tests/agent_commands.rs` |

### T4 — Status and Agents UI
Ids `U*`. Vitest + Testing Library, every backend call mocked at `<module>/api/`.

| Id | Layer | Given / When / Then | Test file |
| -- | ----- | ------------------- | --------- |
| U1 | component | `SessionStatusBadge`: every `SessionStatusView` (starting, running, working, waiting × 4 reasons, idle, exited 0 / non-zero, failed) → its label and tone; dot variant keeps the label as name; follows the language | `apps/desktop/ui/src/sessions/status/components/SessionStatusBadge.test.tsx` |
| U2 | store | Status store: seed; `session-changed` created / statusChanged / closed (renamed ignored); `nextWaitingSession` asks after the active session and requests its focus, null → nothing, IPC error survived; `reportActiveSession` reports each change once; focus requests go to the layout's listeners, or make the session active when none listens | `apps/desktop/ui/src/sessions/status/store/sessionStatusStore.test.ts` |
| U3 | hook | `useSessionActivity`: status from events; `focus-session` → focus request; `Ctrl+Shift+J` (dispatcher) → next waiting session focused; notification texts sent at startup in English and again in Spanish on language change; unlisten + shortcut released on unmount | `apps/desktop/ui/src/sessions/status/components/useSessionActivity.test.tsx` |
| U4 | store | Agents store: load in start order, load once, failed list; live `started` appends / `updated` replaces by id; changes heard while listing win; active vs flagged runs; tree by `parentId` with orphans at the root | `apps/desktop/ui/src/agents/store/agentsStore.test.ts` |
| U5 | component | Agents tab: no session / no subagents messages; tree with type, description, current tool + summary + since, tool count, elapsed; live update from `agents-changed` (other sessions ignored); elapsed ticks every second; stalled / silent rows flagged (`data-alert`, texts with tool and time); done / failed | `apps/desktop/ui/src/agents/components/AgentsPanel.test.tsx` |
| U6 | component | Transcript: last page read then watched from its `nextLine`; entries by kind (prompt, agent, tool use, result, error styled, raw, cut marker); live pages appended without repeats; unwatch on close and on session switch; no watch when closed before the page arrives; no transcript yet; read error; last message of a finished run | `apps/desktop/ui/src/agents/components/AgentsPanel.test.tsx` |
| U7 | component | `SubagentCounter`: hidden with no active run; counts its session's active runs; alert style and label when one is stalled or silent; follows live changes | `apps/desktop/ui/src/agents/components/SubagentCounter.test.tsx` |
| U8 | hook | `useAgents`: `agents-changed` into the store until unmounted; silent text sent at startup and on language change (`{minutes}` kept for the app) | `apps/desktop/ui/src/agents/components/useAgents.test.tsx` |
| U9 | app | Agents tab mounted in the right panel and following the active session; status bar shows the active session's live status and counter; notification texts sent at startup | `apps/desktop/ui/src/App.test.tsx` |

## Coverage Notes
Tests never run the real `claude` or `codex`; the real-CLI behavior was verified once in the spike
(feature.md) and frozen as fixtures. OS notifications (D-Bus) and their clicks are not tested
automatically: the decision to notify is (fake `AttentionNotifier`), the plugin call is not.
