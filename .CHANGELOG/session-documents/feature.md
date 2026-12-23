# Documents tab

## Context
An agent made screenshots and gave their paths. There was no quick way to open them: the recent files list worked for
Codex only and sat inside Artifacts, files outside the project were refused, and a long path cut in two lines was not a
link.

## Behavior
See the acceptance lines in `PLAN.md`.

## Acceptance Criteria
D1–D11 of `PLAN.md`.

## Key Decisions
- **A document is a file for reading**, by extension: images, Markdown, text, CSV/TSV, PDF, office, HTML, zip. Source code
  and configuration are not listed (the tree and Changes have them), or the list would be noise.
- **The session is what gives access outside the project**: only a file it wrote, named in an answer or printed in its
  terminal and the user clicked can be read, and only read. The path is resolved when it is recorded.
  For a clicked path the backend trusts the UI: it keeps no terminal output to check it against. The terminal's text is
  not trusted: what would open in another program is shown with its real path first.
- What comes from: Claude's hooks (written files, the last answer of the agent and its subagents), Codex's `notify` (its
  last answer) and, for Codex, the changes in its folder: it reports no writes.
- An image a command generates and nobody names is not listed for Claude: no hook says it.
