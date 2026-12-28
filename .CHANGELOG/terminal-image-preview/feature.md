# Image preview over the terminal

## Context
An agent that makes images prints their paths (`[image] /tmp/…/ambulance_4k.jpg`). A click opens one in a pane, which is
a lot for a look at three of them.

## Behavior
Resting the mouse on the path of an image shows it, floating beside the mouse; moving away hides it. A click still opens
it in its pane. See the acceptance lines in `PLAN.md`.

## Acceptance Criteria
P1–P8 of `PLAN.md`.

## Key Decisions
- **Floating, not between the lines**: the CLI prints only the path and redraws its screen counting its own rows. A picture
  put in the grid would cover text or stay behind when the CLI moves it.
- **A hover gives no access**: a click is what makes a printed path a document of the session (`RecordPrintedPath`), and the
  mouse passes over paths without meaning to. So the preview is a query of its own that records nothing.
- **The query gives pictures only**: like the click, it takes the UI's word that the path was printed. What bounds it is
  that nothing but an image (by the name it resolves to and by its first bytes) comes back.
- **Silent when there is nothing to show**: the user asked for nothing, so no message; the click says what is wrong.
- **No setting**: 300 ms of rest keep it out of the way. One is added if it bothers.
- Only sessions' terminals: a plain terminal has no session to resolve paths or to read through.
- **The same file as the click**: a path under the session's folder is resolved there first (`localLink`), as the click does,
  so a session in a worktree never shows the main checkout's image.
- **It counts as an overlay**: a native run preview it crosses hides while it shows, or it would cover the image.
- **One read at a time** in the whole app, waiting 10 s at most for one that does not end.

## Known Limits
- A CLI that erases a path in one drawn frame and writes it again in the next would hide the image until the mouse moves
  (read in xterm's source, not seen).
