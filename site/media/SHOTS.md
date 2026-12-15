# Site media

Screenshots and short recordings of Tack IDE for the project page. Everything here is
generated from the app's **demo mode** (the real UI over a scripted fake backend with an invented
sample project, `acme-shop`); no real data, people or projects appear.

Regenerate everything with `pnpm capture` at the repo root (or `pnpm capture <name>` for some).
See `apps/desktop/ui/scripts/capture/` (scenarios in `shots.ts`) and `apps/desktop/ui/demo/`.

The page (`site/index.html`) takes its "Download for Linux" link from the `RELEASES_URL` constant at
the top of the file (see `site/README.md`).

Stills are PNG (with a WebP copy for the page) at 1600×1000 CSS px and 2× scale, or 1280×800 at 2.5×
(the UI reads larger) for the hero and the panel close-ups. Flows are MP4 (H.264) and WebM (VP9) at
the recorded size, and GIF: 1200 px wide at 12 fps for the key flows, 960 px at 10 fps for the short ones.
The hero loop is recorded at 1280×800 and 1.5× scale, fades in and out, has a WebP poster and no GIF.

## Flows

| File | Shows | Size |
| --- | --- | --- |
| `hero-loop.webm` | **Agents at work (the page's hero).** Four sessions of one project in a grid, all working at once: one finishes, one asks a question, one needs permission to run the tests and one keeps waiting for its subagents, while the sidebar's status dots and the Inbox count follow. | 1298 KB |
| `hero-loop.mp4` | Same flow, MP4. | 1533 KB |
| `hero-loop.webp` | Its poster (the last moment before the fade). | 229 KB |
| `flow-new-session.webm` | **Create a session.** Ctrl+Shift+T → pick the agent and a name → the session starts in a pane with its terminal focused; the first prompt is typed straight in. | 374 KB |
| `flow-new-session.mp4` | Same flow, MP4. | 315 KB |
| `flow-new-session.gif` | Same flow, GIF. | 798 KB |
| `flow-multi-agent.webm` | **Many agents side by side.** Sessions dragged from the list onto the pane grid's edges; the Inbox shows what is waiting; clicking a pane types into its agent, which is allowed to go on with a key. | 980 KB |
| `flow-multi-agent.mp4` | Same flow, MP4. | 979 KB |
| `flow-multi-agent.gif` | Same flow, GIF. | 3239 KB |
| `flow-diff-review.webm` | **Review the diff and send it to the agent.** Changes → open a file's diff → click + beside a line and write a comment → send the review: it is typed into the agent's prompt. | 938 KB |
| `flow-diff-review.mp4` | Same flow, MP4. | 730 KB |
| `flow-diff-review.gif` | Same flow, GIF. | 2587 KB |
| `flow-session-sets.webm` | **Save and restore a session set.** The project's sessions and pane layout saved as a named set (they close), then brought back from Saved sets with the same arrangement. | 834 KB |
| `flow-session-sets.mp4` | Same flow, MP4. | 563 KB |
| `flow-session-sets.gif` | Same flow, GIF. | 1666 KB |
| `flow-restore.webm` | **Restore after a restart.** The app starts again and offers the sessions that were open; restoring brings each back in its conversation. | 358 KB |
| `flow-restore.mp4` | Same flow, MP4. | 241 KB |
| `flow-restore.gif` | Same flow, GIF. | 479 KB |
| `flow-preview-annotate.webm` | **Point at the page, tell the agent.** The dev server runs from the session (F5) and its page opens in a Preview pane; Element mode marks a button, a note is added and the annotation is sent to the session's prompt. | 633 KB |
| `flow-preview-annotate.mp4` | Same flow, MP4. | 666 KB |
| `flow-preview-annotate.gif` | Same flow, GIF. | 1180 KB |
| `flow-inbox.webm` | **Answer an agent from the inbox.** An agent stops with a question; the Inbox (Ctrl+Shift+A) gathers it with everything else waiting, it is answered there and the agent goes on. | 273 KB |
| `flow-inbox.mp4` | Same flow, MP4. | 250 KB |
| `flow-inbox.gif` | Same flow, GIF. | 786 KB |
| `flow-palette.webm` | **Jump anywhere with the palette.** Ctrl+Shift+K: type a few letters of a session, subagent, action or skill and press Enter; the session opens with its terminal focused, in any open project. | 358 KB |
| `flow-palette.mp4` | Same flow, MP4. | 386 KB |
| `flow-palette.gif` | Same flow, GIF. | 983 KB |
| `flow-worktree-session.webm` | **A session in its own worktree.** New session with Create a worktree checked: the agent starts in `.claude/worktrees/<name>` on a new branch, so it never touches the main checkout; Files, Changes and the status bar follow it. | 304 KB |
| `flow-worktree-session.mp4` | Same flow, MP4. | 316 KB |
| `flow-worktree-session.gif` | Same flow, GIF. | 656 KB |

## Stills

| File | Shows | Size |
| --- | --- | --- |
| `hero.png` | **Two agents, side by side.** A calm view for the page's top: one project, two sessions in their own worktrees (one working, one asking for permission), each in its real terminal. | 550 KB |
| `hero.webp` | Same still, WebP (what the page uses). | 368 KB |
| `overview.png` | **Many agents side by side.** Four sessions (Claude and Codex) in a 2×2 pane grid with their statuses, the sessions list with subagents, and the Changes tab of the active session. | 652 KB |
| `overview.webp` | Same still, WebP (what the page uses). | 384 KB |
| `new-session-dialog.png` | **New session.** The new-session dialog: provider (with detected CLI versions), name, project, opt-in worktree and launch options. | 526 KB |
| `new-session-dialog.webp` | Same still, WebP (what the page uses). | 216 KB |
| `new-session-running.png` | **A new session at work.** A session just created: its terminal is focused (click = type), the first prompt was typed in it and the agent is working. | 329 KB |
| `new-session-running.webp` | Same still, WebP (what the page uses). | 185 KB |
| `subagents.png` | **Subagents.** The Subagents tab: what each subagent of the session is doing (type, task, current tool, time), next to the session's terminal. | 560 KB |
| `subagents.webp` | Same still, WebP (what the page uses). | 331 KB |
| `diff-comment.png` | **Comment on a diff line.** A side-by-side diff of an agent's change opened from the Changes tab, with a review comment being written on a line. | 636 KB |
| `diff-comment.webp` | Same still, WebP (what the page uses). | 384 KB |
| `review-send.png` | **Send the review.** The review's comments collected into one message, about to be typed into the session's prompt. | 616 KB |
| `review-send.webp` | Same still, WebP (what the page uses). | 286 KB |
| `review-sent.png` | **The review lands in the agent's prompt.** After sending, the review is typed into the session's terminal (not submitted) and the comment is marked as sent. | 621 KB |
| `review-sent.webp` | Same still, WebP (what the page uses). | 379 KB |
| `restore-dialog.png` | **Restore after a restart.** On startup the app offers the sessions that were open when it closed, by project; each comes back in its own conversation. | 215 KB |
| `restore-dialog.webp` | Same still, WebP (what the page uses). | 86 KB |
| `save-set-dialog.png` | **Save a session set.** Saving the project's open sessions (and the pane layout) as a named set, closing them until it is restored. | 609 KB |
| `save-set-dialog.webp` | Same still, WebP (what the page uses). | 272 KB |
| `saved-sets.png` | **Saved sets.** The project's saved sets in the sidebar, each with its session count and when it was saved, ready to restore. | 258 KB |
| `saved-sets.webp` | Same still, WebP (what the page uses). | 138 KB |
| `inbox.png` | **Inbox.** Every pending permission request and question from every session in one place, answered from the keyboard. | 631 KB |
| `inbox.webp` | Same still, WebP (what the page uses). | 296 KB |
| `command-palette.png` | **Command palette.** Jump to any session or subagent (waiting ones first), run an action or open a file. | 575 KB |
| `command-palette.webp` | Same still, WebP (what the page uses). | 252 KB |
| `all-worktrees.png` | **Changes across worktrees.** The Changes tab across all of the project's worktrees, with the files two agents are both changing flagged as at risk. | 643 KB |
| `all-worktrees.webp` | Same still, WebP (what the page uses). | 362 KB |
| `artifacts.png` | **Plan and artifacts.** The Artifacts tab: the session's ticket, its plan's tasks with progress, and the spec documents, live as the agent edits them. | 624 KB |
| `artifacts.webp` | Same still, WebP (what the page uses). | 363 KB |
| `plans-index.png` | **Plans index.** Every plan in the repository and its worktrees with its progress; picking one jumps to the session working on it. | 577 KB |
| `plans-index.webp` | Same still, WebP (what the page uses). | 253 KB |
| `skills.png` | **Skills.** The Skills tab: the project's and the user's skills, commands and agents, by source. | 607 KB |
| `skills.webp` | Same still, WebP (what the page uses). | 354 KB |
| `preview-pick.png` | **Run and preview.** The project's dev server running from the session's Run control, its page in a Preview pane, and Element mode outlining what is under the pointer. | 541 KB |
| `preview-pick.webp` | Same still, WebP (what the page uses). | 235 KB |
| `preview-annotation.png` | **Annotate the page for the agent.** An element marked in the preview becomes an annotation (snapshot, selector, source location) with a note for the agent. | 568 KB |
| `preview-annotation.webp` | Same still, WebP (what the page uses). | 246 KB |
| `resources.png` | **Resources.** CPU and memory per session (and the app itself), sampled while the popover is open. | 434 KB |
| `resources.webp` | Same still, WebP (what the page uses). | 224 KB |
| `shortcuts.png` | **Keyboard shortcuts.** The shortcut sheet (F1), filtered to the pane shortcuts: every action and its binding, the same registry the menus, tooltips and palette read. | 496 KB |
| `shortcuts.webp` | Same still, WebP (what the page uses). | 208 KB |
| `settings.png` | **Settings.** Settings → Terminal: font, cursor, scrollback and colors of the embedded terminals, with a live preview. | 461 KB |
| `settings.webp` | Same still, WebP (what the page uses). | 191 KB |
