# Claude hook payloads (claude 2.1.346)

Recorded from real `claude 2.1.346` sessions (the hook events of TECHNICAL.md §3.5 Provider and
Agents), paths and ids anonymized, except:

- `post_tool_use_failure_in_subagent.json`: **synthetic**. `PostToolUseFailure` was not seen in
  those runs; the event name is in the 2.1.346 binary and the fields (`tool_name`, `tool_input`,
  `tool_use_id`, `error`, `is_interrupt`) follow Claude Code's hooks documentation, on the shape
  of `post_tool_use_in_subagent.json`.

`PermissionRequest` payloads and the `PostToolUse` that follows them were recorded from real
sessions too (TECHNICAL.md §3.5 Inbox), paths and ids anonymized, except:

- `permission_request_exit_plan_mode.json`: an `ExitPlanMode` request as logged (event,
  tool, input, mode and model verbatim); its envelope fields (`cwd`, `effort`, `context_window`…)
  follow `permission_request.json`, from the same run.

Written for the session location (TECHNICAL.md §3.5 Project), **synthetic**:

- `pre_tool_use_in_fork.json`: a tool hook of a background **fork** (`Agent` without
  `subagent_type`) that names no `agent_id`. Claude 2.1.346 documents `agent_id` on every hook
  fired inside a subagent, and a real fork's transcript (`<session>/subagents/agent-<id>.jsonl`,
  its `.meta.json` with `"agentType": "fork", "isFork": true`) carries its `agentId` and the
  parent's `sessionId`; this payload is the worst case the app must still tell apart: no
  `agent_id`, the parent's `session_id`, its own transcript under `subagents/`.
- `post_tool_use_enter_worktree.json`: the main agent's `EnterWorktree` (its `cwd` is the new
  worktree), on the shape of `post_tool_use_agent.json`; the `cwd` change at `EnterWorktree` was
  seen in a real run (TECHNICAL.md §3.5 Project).
