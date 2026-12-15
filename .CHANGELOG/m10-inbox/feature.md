# m10-inbox — feature notes

## Spike findings (claude 2.1.346, 2026-12-14)

Setup: real `claude --model haiku --permission-mode default` (plan mode for `ExitPlanMode`) in a
scratch git repo, driven through a PTY; `--settings` subscribing a logging hook to every event and
a `PermissionRequest` hook (matcher `*`, timeout 600 s) that waits N s and then answers allow,
deny or nothing. The user's own settings were left untouched (note: their default permission mode
is `auto`, so `--permission-mode default` is needed for prompts to appear at all).

| # | Run | What happened |
|---|-----|---------------|
| 1 | Hook waits 3 s, then allows | The terminal shows the permission dialog **at the same moment** the hook starts (no wait for the hook). At 3 s the dialog closes, the terminal prints "Allowed by PermissionRequest hook", the tool runs, `PostToolUse` fires. |
| 2 | Hook waits 8–15 s; user presses Enter (Yes) in the terminal at 2–3 s | The tool runs at once (`PostToolUse` within 70 ms of the key). **The hook is not killed**: it keeps running until its own wait ends; its late `deny` is **ignored** (nothing printed, nothing changes). Claude's turn even ends (`Stop`) with the hook still running. On CLI exit the hook gets SIGTERM. |
| 3 | Hook waits 6 s; user presses Esc in the terminal at 2 s | Esc cancels the turn: the hook gets **SIGTERM immediately** (its connection closes). No `PostToolUse`, no `PostToolUseFailure`, no `Stop`. |
| 4 | Subagent (`Agent` tool) runs Bash; hook allows after 2 s | `PermissionRequest` **carries `agent_id` and `agent_type`** inside a subagent. The prompt shows in the session's terminal. The subagent ran in the background: the main agent's `Stop` fired **while the subagent's request was still pending**; a background subagent finishing fires `UserPromptSubmit` on the main agent. |
| 5 | `AskUserQuestion`; hook allows with `updatedInput = {questions, answers: {"<question>": "<label>"}}` | Works: the question is answered from the hook, `PostToolUse.tool_input` carries the same `answers`; Claude used the answer. |
| 6 | `ExitPlanMode` (plan mode); hook denies with a message | Works: Claude gets the message, revises the plan and calls `ExitPlanMode` again ("keep planning"). No `PostToolUse(Failure)` for the denied call. |
| 7 | `ExitPlanMode`; hook allows (with and without `updatedPermissions: [{type: setMode, mode: default, destination: session}]`) | **Ignored**: the plan dialog ("Ready to code? … Would you like to proceed?") stays in the terminal; a `Notification` `permission_prompt` ("Claude Code needs your approval for the plan") follows ~6 s later. Approving a plan is only possible in the terminal. |
| 8 | Bash; hook allows with `updatedPermissions = permission_suggestions` | Works: the rule is written to the project's `.claude/settings.local.json` (`Bash(python3 -c 'print\(6*7\)')`, destination `localSettings`). |

Payload (`PermissionRequest`): `session_id`, `transcript_path`, `cwd`, `scratchpad_dir`, `prompt_id`,
`permission_mode`, `effort`, `model`, `context_window`, `hook_event_name`, `tool_name`, `tool_input`,
`permission_suggestions` (absent for `AskUserQuestion` / `ExitPlanMode`), plus `agent_id` /
`agent_type` inside a subagent. **No `tool_use_id`.** `ExitPlanMode`'s input is
`{plan, planFilePath}`. Each `permission_suggestions` entry seen: `{type: "addRules", rules:
[{toolName, ruleContent}], behavior: "allow", destination: "localSettings"}`.

Fixtures (sanitized): `crates/providers/tests/fixtures/claude-2.1.346/permission_request*.json`,
`post_tool_use_after_permission.json`, `post_tool_use_ask_user_question.json`.

### Consequences for the design

- **Race**: there is none to win. The terminal dialog and the hook run in parallel; whichever
  answers first wins and the other is ignored by Claude. So the app may hold a request open for a
  long time without ever blocking the terminal; a late answer from the app after a terminal answer
  is harmless (but the app must not *offer* it: the item has to disappear).
- **Terminal answered Yes** → the hook stays alive and silent → the app resolves the item on the
  `PostToolUse` / `PostToolUseFailure` of the same agent with the same tool and input (the request
  has no `tool_use_id`; for `AskUserQuestion` the finished input also carries `answers`, so the
  request's input must be *contained* in it), then releases the hook (empty decision) so it exits.
- **Terminal Esc / CLI exit** → the hook is killed → its connection closes → the app resolves the
  item (`HookRequestClosed`).
- **Turn ends**: `Stop` settles only the **main agent's** requests (a background subagent can still
  be waiting); `SubagentStop` settles that subagent's; `SessionEnd` all of them.
- **Plan approval** can only be *rejected with feedback* (keep planning) from the app; approving it
  needs the terminal ("Open session").
- **Bounded wait**: since the hook never blocks the terminal, `aiside-hook` waits up to 1 h for the
  app's decision (Claude's timeout for this hook: 1 h + 60 s); without the app (no socket, app quit,
  connection lost, wait over) it exits 0 with no output and the terminal dialog — already on screen
  — is the fallback.
