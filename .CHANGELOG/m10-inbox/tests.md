# m10-inbox — tests

| Scenario | Test file |
|---|---|
| Launch settings subscribe `PermissionRequest` (matcher `*`, long timeout) | `crates/providers/src/domain/services/launch_plan.rs` (inline) |
| Recorded `PermissionRequest` payloads decode (main agent, subagent, question, plan; no tool name) | `crates/providers/tests/infrastructure/claude_hook_contract.rs` |
| Listener: a request waits on its connection; answered once; updated input; released; hook ending → `HookRequestClosed`; other hooks not held; stop releases; only valid ids wait | `crates/providers/tests/infrastructure/hook_decisions.rs` |
| `aiside-hook`: waits for the decision and prints it; no decision / other request / app silent (bounded wait) / app gone / no app → exit 0, no output; other hooks do not wait | `apps/aiside-hook/tests/decisions.rs`, `apps/aiside-hook/src/main.rs` (inline) |
| End to end (real listener + real `aiside-hook`): the app's answer reaches Claude; a killed hook is reported closed; stopping the app releases the hook | `apps/aiside-hook/tests/decisions.rs` |
| Session status: a main agent's `PermissionRequest` waits (permission / question / plan); a subagent's changes nothing | `crates/sessions/tests/infrastructure/activity_mapping.rs` |
| Domain: kind by tool; decisions per kind (allow, allow always, deny, answers, plan sent back only); resolution (call finished incl. question answers, hook closed, turn / subagent / session ended); dedupe; late request after its call | `crates/inbox/src/domain/model/{pending_request,session_requests}.rs` (inline) |
| A waiting request reaches the inbox with tool, summary, typed detail, suggestions, subagent (type + description); a non-waiting one does not | `crates/inbox/tests/application/record_request_activity.rs` |
| Answered in the terminal (call finished, failed, question answered, hook ended, turn / subagent / session ended) → leaves the inbox, hook released | `crates/inbox/tests/application/record_request_activity.rs` |
| Allow / allow always / deny with message / question answers (free text) / plan sent back; never twice; hook gone meanwhile | `crates/inbox/tests/application/answer_pending_request.rs` |
| List across sessions, oldest first | `crates/inbox/tests/application/list_pending_requests.rs` |
| Codex waiting → one `openSession` item until it stops waiting; Claude waiting adds nothing | `crates/inbox/tests/application/track_session_waiting.rs` |
| Closed session drops its requests and releases their hooks | `crates/inbox/tests/application/forget_session_requests.rs` |
| Event handlers dispatch activity, status and closing to the inbox | `crates/inbox/tests/presentation/event_handlers.rs` |
| UI store: list grouped by session (longest waiting first), events replace a session's list (heard-while-listing wins), answer once / drop on `notFound`·`gone` / keep with why on refusal, current item follows, deny messages and question answers kept until answered | `apps/desktop/ui/src/inbox/store/inboxStore.test.ts` |
| UI: status-bar counter + `Ctrl+Shift+A` panel grouped by session with subagent label; live updates; Allow / Allow always (rule + where kept) / Deny with message; answered elsewhere drops silently; refusal shown | `apps/desktop/ui/src/inbox/components/Inbox.test.tsx` |
| UI keyboard first: ↑↓, `A`, `D`, `Enter` (session + subagent selected, terminal focused); letters typed in fields never act; header click goes to the session | `apps/desktop/ui/src/inbox/components/Inbox.test.tsx` |
| UI renderers: command, Edit diff, Write preview, URL, web search, other tool JSON; question form (options, multi-select, own words, kept while closed); plan Markdown, terminal-only approval, "Go to terminal", send back with feedback; Codex item only "Open session" | `apps/desktop/ui/src/inbox/components/Inbox.test.tsx`, `apps/desktop/ui/src/inbox/components/lineDiff.test.ts` |
| UI: notification click opens the session's request; sidebar badge (session and subagent rows) opens it; Spanish | `apps/desktop/ui/src/inbox/components/Inbox.test.tsx` |
| UI in the app: row badge + status-bar counter, `Ctrl+Shift+A` from the terminal, `Enter` → session's terminal | `apps/desktop/ui/src/integration.test.tsx` |
| Registry: `inbox.open` global (§5 rule; `Ctrl+Shift+A`, `Ctrl+Shift+I` left to the WebKitGTK inspector), `inbox` scope keys | `apps/desktop/ui/src/shared/shortcuts/shortcuts.test.tsx` |
