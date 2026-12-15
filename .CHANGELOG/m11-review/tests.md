# m11-review — tests

| Scenario | Test file |
|---|---|
| Lines of a diff take comments from the gutter "+" (click, drag over a range, or inside the selection) and from `Ctrl+M`; snippet = the picked lines | `apps/desktop/ui/src/changes/components/diffAnnotations.test.ts`, `apps/desktop/ui/src/reviews/components/diffReview.test.tsx` |
| Comments show inline under their last line (both sides; outdated ones with their original lines); edit, delete; a sent one is not editable | `apps/desktop/ui/src/reviews/components/diffReview.test.tsx` |
| The comment box takes the keyboard; `Ctrl+Enter` saves for the session + worktree root (+ selected subagent); `Esc` cancels back to the diff, not the terminal; refusals are shown | `apps/desktop/ui/src/reviews/components/diffReview.test.tsx`, `apps/desktop/ui/src/reviews/store/reviewsStore.test.ts` |
| No active session: no "+" (nobody to send to); unified layout counts old-side comments and offers side by side | `apps/desktop/ui/src/reviews/components/diffReview.test.tsx` |
| "Review (N)" bar: unsent list, jump to the line (opens the diff), edit/delete, sent history by review | `apps/desktop/ui/src/reviews/components/ReviewBar.test.tsx`, `apps/desktop/ui/src/reviews/store/reviewsStore.test.ts` |
| Send dialog: note, backend preview, target (session or "subagent X via session Y"); sent → toast (delivered/queued) and the session's terminal takes the keyboard; refusal kept in the dialog | `apps/desktop/ui/src/reviews/components/ReviewBar.test.tsx` |
| Send disabled with the reason while the session is starting/exited/failed/interrupted/waiting; queued hint while working | `apps/desktop/ui/src/reviews/components/ReviewBar.test.tsx`, `apps/desktop/ui/src/reviews/store/reviewsStore.test.ts` |
| `review-comments-changed` relists only the scopes shown | `apps/desktop/ui/src/reviews/store/reviewsStore.test.ts` |
| Review shortcuts registered (`Ctrl+M`, `Ctrl+Enter`, `Esc` in the diff scope) | `apps/desktop/ui/src/shared/shortcuts/shortcuts.test.tsx` |
| en + es | `diffReview.test.tsx`, `ReviewBar.test.tsx` ("is translated") |
