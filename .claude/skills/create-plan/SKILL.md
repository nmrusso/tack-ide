---
name: create-plan
description: Turn a feature or milestone of Tack IDE into the SDD documents `.CHANGELOG/<slug>/{PLAN.md,feature.md,tests.md}` — tasks split so each one is a self-contained brief for one subagent, with acceptance criteria and tests. Use when the user asks to plan a feature or a milestone, "write the plan", "plan this", or before execute-plan.
---

# Create plan

1. Read the relevant parts of `docs/TECHNICAL.md` and `architecture-guide`.
2. Pick a short kebab-case slug (`m1-sessions`). No tickets.
3. Write the three SDD documents in `.CHANGELOG/<slug>/` (same standard the app's Workflows panel reads, TECHNICAL.md §3.5).

`PLAN.md`:

```markdown
# <Title>

Goal: <one sentence, verifiable>
Doc refs: TECHNICAL.md §…

## Acceptance
- [ ] Given … When … Then …   (one line per observable behavior)

## Tasks
- [ ] T1 <imperative title> — agent: rust-feature-builder | ui-feature-builder
  - Scope: crates/files touched
  - Depends on: —
  - Done when: tests …, gate green
```

Rules for tasks:
- One task = one subagent run. It must make sense alone: scope, contract it consumes/produces, tests.
- Backend and UI of the same use case are separate tasks; the UI task depends on the backend one
  (it needs the generated bindings).
- Independent tasks are marked so they can run in parallel.
- At most ~8 tasks; if more, split the plan.
- Every acceptance line maps to at least one test in some task.

`feature.md` — what the feature does and why: `## Context`, `## Behavior`, `## Acceptance Criteria`
(same lines as PLAN), `## Key Decisions`.

`tests.md` — `## Test Scenarios` (one per acceptance line: id `S1…`, layer, given/when/then, test file
once it exists), `## Coverage Notes`.

Task statuses in PLAN: `[ ]` pending, `[>]` in progress, `[x]` done, `[!]` blocked.

4. Show the plan to the user in a few lines and wait for OK before `execute-plan`.
