# m12-pr-status — tests

| Scenario | Test file |
|---|---|
| T2 Row badge: one icon (CI color, or state when merged/closed) + `#N` that folds away on a narrow row; review and the rest in the tooltip; not a control | `apps/desktop/ui/src/pulls/components/PullRequestBadge.test.tsx` |
| T2 No badge on the default branch, without a PR or while `gh` is unavailable | `apps/desktop/ui/src/pulls/components/PullRequestBadge.test.tsx` |
| T2 Badges on session and subagent rows; one lookup per worktree; live update on `pull-request-changed` | `apps/desktop/ui/src/worktrees.test.tsx` (M12 block) |
| T2 Row click focuses its terminal and Changes shows its PR on top | `apps/desktop/ui/src/worktrees.test.tsx` (M12 block) |
| T2 Names stay readable: a long name keeps ~16 characters before badges, a short one never shrinks | `apps/desktop/ui/src/worktrees.test.tsx` (M12 block) |
| T2 PR section: state, title link (browser), head → base, review, unresolved threads, conflicts | `apps/desktop/ui/src/pulls/components/PullRequestSection.test.tsx` |
| T2 Checks failing first with durations (live while pending) and links | `apps/desktop/ui/src/pulls/components/PullRequestSection.test.tsx` |
| T2 Refresh on demand; failure message and retry; nothing on the default branch | `apps/desktop/ui/src/pulls/components/PullRequestSection.test.tsx` |
| T2 One availability hint (ghMissing / notAuthenticated / unsupportedRemote) with the fix | `apps/desktop/ui/src/pulls/components/PullRequestSection.test.tsx` |
| T2 Store: dedupe per worktree, branch-shared entries, worktree leaving a branch re-asked, news beats an older lookup, failed lookup not retried by itself | `apps/desktop/ui/src/pulls/store/pullsStore.test.ts` |
| T2 en + es | `PullRequestBadge.test.tsx`, `PullRequestSection.test.tsx` ("speaks Spanish") |
