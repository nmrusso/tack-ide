# Security fixes before publication

## Context
A source review found paths where the content of an opened repository reaches process execution, files outside its root or unbounded memory without the user asking for it.

## Behavior
Opening a folder is not trusting it. Read-only git calls never run commands from the repository's config. Language servers that run workspace code, and the assistant's project context, need a per-folder trust decision. Everything read automatically from a repository is contained and bounded.

## Acceptance Criteria
See PLAN.md, A1 to A26.

## Key Decisions
- Trust belongs to a project and covers its worktrees. New projects start untrusted; projects that already exist when the migration runs stay trusted.
- fsmonitor and embedded bare repositories are off for every folder, trusted or not: the app does not need them.
- Until a folder is trusted, servers that run workspace code do not start; the others do.
- The assistant uses safe mode in an untrusted folder, whatever the project-context setting says.
