# Fixes from trying the app

## Context
A background subagent waited for a permission for almost an hour: its row said "stalled", its session looked idle and
the terminal showed no prompt. The only sign was the Inbox counter.

## Behavior
See the acceptance lines in `PLAN.md`.

## Acceptance Criteria
S1–S19 of `PLAN.md`.

## Key Decisions
- Remembering subagents across restarts is out of this change.
- Logo and dock (S10): the windows' app id is `tack-ide`, the executable's name, set explicitly. It is what the packages'
  entry already names, so the bundle identifier, the data folders, the single-instance service and the entry's file name
  stay as they were. `enableGTKAppId` was rejected: GTK 3 ignores it for the app id.
- The generic icon of a development run comes from having no desktop entry at all. Installing one is opt-in
  (`pnpm desktop-entry install`): the app never writes in the user's applications folder by itself.
- The logo has a small version (up to 32 px): the same shapes, larger and on whole pixels.
- The login shell runs in a session of its own, without a terminal. An app started from a terminal ran it as a
  background job there, and an interactive bash stops itself then, whatever its start-up files hold. Not a
  pseudo-terminal: a start-up file that asks something would wait for an answer that never comes.
- The session is started by the `setsid` program: the standard library has no stable call for it and the workspace
  forbids `unsafe`. Without that program the shell runs as before.
- The shell may take 15 s, but what the user sees waits at most 3 s, and only when no run ever cached an answer.
  After that, the usual folders of CLIs are added after the app's own `PATH`, never before it.

### When Claude shows the prompt of a held `PermissionRequest` (claude 2.1.348, 2026-12-16)
Real `claude --model haiku --permission-mode default` in a pty, its screen rendered and read; a hook that logs
its payload, waits 45–60 s and ends with no decision; the user's settings not loaded.

| Who asks (Bash) | Prompt on screen | `permission_prompt` notification |
|-----------------|------------------|----------------------------------|
| Main agent | 0.3 s after the hook started | 6 s after the hook started |
| Subagent in the foreground (background tasks turned off) | 0.4 s after the hook started | 6 s after the hook started |
| Background subagent | never while the hook ran; within 0.5 s of its end | 6 s after the hook ended |
| Background fork | never while the hook ran; within 0.5 s of its end | 6 s after the hook ended |

- `run_in_background: false` was still run in the background: that is how subagents run by default.
- With no decision the prompt stays and works: pressing Enter ran the command, `PostToolUse` followed.
- This is the cause of the report above: `tack-hook` held the request for the Inbox, so the terminal had nothing to
  show. Run 4 of `m10-inbox` held the hook for 2 s only and took the prompt after it for one during it.

### Subagents: waiting and working again
- The Inbox tells the Agents module the full set of waiting subagents on every change (not "one more, one less"): a
  lost or repeated message cannot leave a subagent waiting for ever, and the rules that settle a request stay in one place.
- Told directly, under the Inbox's lock, not through an event bus: a subscriber that falls behind loses events.
- A request can be known before its subagent's first hook is applied (two subscribers): it is kept and applied then.
- The tool's start stays apart from the moment its time counts from (`started_at`, `since`): parallel calls are grouped by
  their start, and the time the user took is not the tool's.
- A subagent that works again is `AgentStarted`; it keeps its first start time.
- Late hooks need no rule of their own: the session's reports are already ordered by when they fired.
- The notification reuses the session's (same rules, same texts), from the Inbox, which knows each request. Claude's own
  `permission_prompt` comes after a foreground subagent's and is left out if it is about the same prompt.
- A request nobody answered in the hook's hour keeps its subagent waiting, as an Inbox item that only goes to the
  terminal. A hook that waited in full says so before it ends; a
  killed one cannot, and the app's clock decides nothing (a suspended computer moves it).

### Subagents in the UI
- The session's status stays the main agent's in the backend; only its looks add the subagents (one pure function). The
  notifications and the next-waiting shortcut go by the backend's status, so they do not change.
- The bar lies over the terminal instead of taking room: a row of its own would resize the terminal, and the CLI would
  draw its screen again, each time a request comes and goes. It hides the terminal's first lines meanwhile; the prompt and the
  newest output are at the bottom. Measured in a headless browser: same size with the bar, without it, and with it again.
- Allow in the bar needs the whole request in sight, its folder included. Too long or too rich: only Review and Deny.
- A change to a file is never allowed from the bar: a diff does not fit.
- A row's details wrap to a second line instead of shrinking: rows are taller on a narrow sidebar, but the pull
  request's number, which was the first thing lost, is always there.
- The agents feature cannot import the inbox (the inbox is built on it), so the workbench hands the Subagents tab
  what shows a request.
- S7: an untouched default name is sent as no name, and the worktree name made from it as none, so the backend numbers
  whatever was taken meanwhile instead of refusing.
- S8: Claude's models are its documented aliases (constants, always the latest of each family); Codex's are the ones it lists
  in its own cache. No CLI runs for it: `claude` has no command that lists models, and `codex debug models` would start a
  process per opening for what the cache already holds.
- S8: the text field stays, behind Other…: the list is a suggestion, never a limit.

### Pull requests together
- S11: the order is a rule of the UI's domain, not of the backend: it only arranges what `pull-request-changed` already
  says, so no command, event or table was added.
- S11: a draft with failing checks needs the user too; a draft never is ready to merge. A repository that asks for no
  review has pull requests ready without one.
- S12: an ended subagent's pull request is asked about once as it ends, then every 5 min (60 s while its checks run) until
  merged or closed. Its worktree is no longer watched: ended subagents pile up, and a watch takes a thread and an inotify
  instance.
- S12: a removed worktree keeps the branch it was on, and `gh` runs from the repository with `GIT_DIR`: the restricted git
  takes no bare repository it merely finds itself in.
- S13: only an address the app would open is copied, as the browser reads it.
- S14: the review mark is what gives way in the badge; the row must leave it the width of the icon and the number.
- S15: the features' order turns around: `pulls` uses the changes' public entry (its files are a list of changes), and
  Changes gets the line about the pull request through a slot the workbench fills, as it does the review.
- S16: a push from this repository moves its remote-tracking ref before GitHub is asked again, so the files are out of
  date only when GitHub's last commit is not in what is here, not whenever the two differ.
- S16: out of date files are listed under another title and a warning, not hidden: they are right as of the last fetch.
- S16: a pull request merged with its commits kept has nothing left between its base and its head: it says so.
- The side panel's default width is 392px: five names do not fit in 344px. A width the user chose stays, with icons below
  the width the names need.

### One session saved for later
- S17: it is a session set with one entry and a `kind` (`single`), not a new table: the same entry, the same restore.
  The kind is a new column (migration `20261219120000`), not the rule "one entry": a project with one open session can be
  saved as a set, which keeps its panes, asks, and stays after a restore. Sets saved before are `group`.
- S17: its own command instead of `SaveSessionSet` with one id: the name is the session's, and a session that could not be
  closed takes its saved copy back (parking a set only logs it).
- S18: a restored session is the same session again (same id), for sets too. It was a new one, so the review comments not
  sent, which are kept by session, were lost without a word. A new id only while the saved session is open.
- S18: it leaves the list when its CLI reports the conversation again, or after the 15 s a set already waits to call a
  resume good. Until then its row says "Opening…". A conversation that cannot be resumed leaves it saved.
- Two groups in the sidebar, not one: a click opens a saved session, a set asks first; a saved session leaves the list, a
  set stays. A set and a session with the same name are told apart by their group, the provider's icon and the palette's
  words ("Open “x”, saved for later", "Restore “x”").
- "Saved for later" starts unfolded and "Saved sets" folded; how the user leaves each is remembered, per project.
- Asking first is for what is lost: work under way, a question unanswered, no conversation yet, a comment half written.
  Text typed in the CLI's prompt and not sent is lost too, and the app cannot know there is any.
- Undo is a toast's action, new in the shared toasts: pressing it takes the toast away.
### After the review
- S4: Allow is offered only while the pane shows the whole request, as measured, not as laid out on paper: a short pane cut the
  text under buttons that stayed in sight. Its button keeps its room while hidden, so the measure never depends on the answer.
- S1: a session whose CLI no longer runs has nothing to answer, in its terminal either: its requests leave as when it closes.
- S16: `changes-updated` says why. What was pushed is read again only when a ref or `HEAD` moved or the user asked, one read at a
  time. The line in Changes asks without the files, under its own entry: opening the PRs tab reads them then.
- S16: commits are never fetched by a read, whatever it is for: a partial clone has all of its history, so a commit it lacks is
  somebody else's news. `GIT_NO_LAZY_FETCH` needs git 2.45, so an empty `GIT_ALLOW_PROTOCOL` goes with it.
- S16: pushed files whose content a partial clone lacks are listed without counts instead of downloaded. A file without counts is
  no longer called "binary": it may only not be here, or be too big to compare.
### Programs missing in a session
- S19: `pnpm dev` sets `npm_config_prefix`, and nvm takes `node` off the `PATH` while it is set, so agents looked for `node` by
  hand. The login shell now starts without what pnpm, tauri and cargo add for their own run. Only theirs, and only when they
  left their mark: an environment reduced to a fixed list would lose what the user exported in the terminal.
### A session keeps its pull request
- S20: a session's pull request is the one of the worktree it works in (`work_worktree`): the linked worktree its main agent
  last moved into. Its location stays what its hooks say. In a real run the hooks' `cwd` goes back to the main checkout minutes
  after `EnterWorktree`, back and forth all day, and a session read back is placed at its launch folder: following the
  location, the pull request came and went, and was gone after every restart.
- S20: the main worktree and a folder of no worktree keep it; another linked worktree replaces it. Which one is the main one is
  the Project module's listing (`ProjectWorktrees::kind_of`), not a path rule.
- S20: it is saved (migration `20261220120000_sessions_add_work_worktree`), and a set's entry `worktree` is it, so a restart,
  a set and "Save for later" bring it back without a hook. A restart of the session keeps it (a set's session with no
  conversation comes back that way); closing drops it.
- S20: a worktree removed while the session keeps it is asked about from its repository, as a subagent's is. After an app
  restart a folder already gone is not looked up: nothing knows its branch any more.
- S20: the session still owns the worktree: no worktree row in the sidebar, and its "works in" label, the status bar and the
  context still follow its location.
