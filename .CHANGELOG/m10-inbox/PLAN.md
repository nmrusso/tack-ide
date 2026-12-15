# M10 — Inbox: answer pending requests without switching sessions

Goal: one list of everything waiting for the user — permission requests, questions (AskUserQuestion),
plan approvals — from every session **and every subagent**, answerable from the app.

Doc refs: TECHNICAL.md §3.5 Provider (hooks wire protocol), §3.5 Agents, §4.x activity, §5 (Waiting sessions).

Facts (Claude Code hooks docs, 2026-12-14; verify in the spike):
- `PermissionRequest` hook fires only when a permission prompt is about to appear. Stdin: `tool_name`,
  `tool_input`, `permission_suggestions?`, `session_id`, `transcript_path`, `cwd`, `permission_mode`
  (subagent `agent_id`/`agent_type` not confirmed on this event — PreToolUse/PostToolUse carry them).
- Allow: `{"hookSpecificOutput":{"hookEventName":"PermissionRequest","decision":{"behavior":"allow","updatedInput":{…}?,"updatedPermissions":[…]?}}}`;
  Deny: `…"decision":{"behavior":"deny","message":"…","interrupt":false}`. Exit 0 with no output → normal terminal prompt.
- AskUserQuestion / ExitPlanMode can be answered via allow + `updatedInput` (questions + answers).
- Hook vs terminal race is undocumented. Default hook timeout 600 s.
- Codex: no external approval mechanism known → Codex waits are listed as "open session" only.

## Acceptance
- [x] Spike done and recorded in feature.md: in a real interactive Claude session (PTY), does the terminal prompt show while a PermissionRequest hook is still waiting? Can the user still answer in the terminal, and what happens to the hook's late answer? Same for a request from a subagent (is `agent_id` present?).
- [x] Given a permission request from a session or a subagent, Then it appears in the inbox within 1 s with: session, subagent (type + description) if any, worktree, tool and a readable summary of the input (command, file + diff preview for Edit/Write, URL…), and the suggestions Claude offers ("always allow …").
- [x] Given Allow / Allow always (with the suggested rule) / Deny with a message, Then Claude continues accordingly; the item disappears from the inbox in every window.
- [x] Given the user answers in the terminal instead, Then the item disappears from the inbox (never a double answer, never a stuck terminal).
- [x] Given an AskUserQuestion or a plan approval, Then the inbox shows the questions/options (or the plan, rendered) and the answer is sent; free-text answers are supported.
- [x] Given the app is closed or not answering, Then Claude falls back to the normal terminal prompt (the hook never blocks a session the app can't serve).
- [x] Given Codex waiting, Then it is listed with "Open session" only.
- [x] Inbox UI: status-bar counter + `Ctrl+Shift+A` panel (also in the palette), keyboard first (↑↓, A allow, D deny, Enter open session), notification click opens the item.
- [x] Gate green.

## Tasks
- [x] T1 Backend: pending requests + decisions over the hook socket — agent: rust-feature-builder
  - Scope: spike first (see acceptance; real `claude` allowed only for this spike: model haiku, a scratch dir under the scratchpad, minimal prompts, record findings in feature.md). Then: `PermissionRequest` hook in the launch settings (matcher `*`); `aiside-hook` sends a request frame and waits for a decision frame (request/response over the existing socket, request id), with a bounded wait chosen from the spike (fallback = exit 0 no output → terminal prompt); the app side: `PendingRequest` aggregate (session, subagent, tool, input, suggestions, kind: permission | question | plan), use cases `ListPendingRequests`, `AnswerPendingRequest {allow | allow_always(rule) | deny(message) | answers}`, resolution when the terminal answered first (PostToolUse / next activity for the same tool call, or the hook connection closing), events `pending-requests-changed`; subagent attribution via the agents module (agent_id, or the transcript/tool_use matching found in the spike). Codex waiting → a pending item of kind `open_session` from existing status.
  - Done when: hook wire tests (request/response, timeout fallback, app gone), domain tests (resolution, dedupe), handler tests with fakes, recorded payload fixtures from the spike, bindings regenerated, gate green.
- [x] T2 UI: inbox — agent: ui-feature-builder
  - Depends on: T1 (and the W6 UI work merged into integration first).
  - Scope: per acceptance; tool input renderers (Bash command, Edit/Write diff, Read path, WebFetch URL, generic JSON), AskUserQuestion form, plan viewer (Markdown) with approve / keep planning; i18n en+es.
  - Done when: Vitest under StrictMode; headless screenshots; gate green.
