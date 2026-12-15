# M12 — Pull request and CI status per session

Goal: next to each session and subagent, see whether its branch has a PR, its CI state and review state;
open the details in the right panel.

Doc refs: TECHNICAL.md §3.5 Changes, §3.5 Project ("The session owns the worktree", "Subagents in the sidebar"), §5.

Scope notes: GitHub through the `gh` CLI the user already has (no tokens stored by the app). Other hosts:
"not supported" state. Read-only: the app never merges, comments or pushes.

## Acceptance
- [x] Given a session (or subagent) whose active worktree is on a branch with a PR, Then its row shows `#N` with a CI icon (passing / failing / pending / none) and a review mark (approved / changes requested / review required).
- [x] Given the right panel, Then a "PR" section (in Changes, above the lists) shows title, state (open/draft/merged/closed), checks grouped by state with failing ones first (name, duration, link), review decision and unresolved review threads count; links open in the browser.
- [x] Given a push or a new PR, Then the status updates within ~10 s (refs watch triggers a refresh); otherwise it refreshes every 60 s while some session is on that branch, and on demand.
- [x] Given `gh` missing, not authenticated, or a non-GitHub remote, Then a single clear hint is shown (with the command to fix) and nothing else fails.
- [x] Given many sessions, Then `gh` calls are deduplicated per (repo, branch), at most 4 in flight, backing off on rate limit.
- [x] Gate green.

## Tasks
- [x] T1 Backend: pull request status — agent: rust-feature-builder
  - Scope: new `pulls` module (crate): `PullRequestStatus {number, title, url, state, is_draft, head_branch, base_branch, checks: [{name, state, conclusion, url, started_at, completed_at}], checks_summary, review_decision, unresolved_threads, mergeable, updated_at}`; `HostAvailability` (ok | gh_missing | not_authenticated | unsupported_remote); port `CodeHost` with a `gh` CLI adapter (`gh pr view <branch> --json …` / `gh pr list --head`, `gh api graphql` for unresolved threads if needed; run in the worktree; timeouts; env cleared of GIT_DIR etc.; parse tolerantly with recorded JSON fixtures); a tracker keyed by (repo, branch) fed by the sessions' and subagents' active worktrees (through contracts), refreshed on the changes module's refs events, every 60 s while tracked, and by a `refresh_pull_request` command; dedupe, ≤4 concurrent, backoff on rate limit. Query `pullRequestFor({worktreePath})`, event `pull-request-changed {repo, branch, status|null, availability}`.
  - Done when: domain/mapper tests with fixtures (open+passing, failing, pending, draft, merged, no PR, no checks), handler tests with a fake host (dedupe, concurrency cap, backoff, availability), bindings regenerated, gate green. Never call the real GitHub in tests.
- [x] T2 UI: badges and PR section — agent: ui-feature-builder
  - Depends on: T1 (and the W6 UI work merged into integration first).
  - Scope: compact PR badge (#N + CI icon + review mark) on session and subagent rows; PR section in Changes; availability hint; i18n en+es.
  - Done when: Vitest under StrictMode; headless screenshots; gate green.
