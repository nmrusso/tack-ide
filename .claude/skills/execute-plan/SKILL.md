---
name: execute-plan
description: Execute `.CHANGELOG/<slug>/PLAN.md` of Tack IDE by delegating every task to a subagent (rust-feature-builder / ui-feature-builder), then reviewing with arch-reviewer. Use when the user says "execute the plan", "implement it", "start", "continue with the tasks", or approves a plan.
---

# Execute plan

The main session **does not write feature code**. It orchestrates.

1. Read `.CHANGELOG/<slug>/{PLAN.md,feature.md,tests.md}` (living documents: keep them current). List pending tasks (`[ ]`), in progress (`[>]`), done (`[x]`).
2. Prepare the worktree for the plan. The main checkout stays on `main`; work happens in git
   worktrees under `.claude/worktrees/` (git-ignored), branch = short kebab-case name, no ticket id:
   ```bash
   git switch main && git pull --ff-only          # skip the pull if there is no remote
   git worktree add .claude/worktrees/<slug> -b <slug> main
   ```
   Builders that run in parallel and touch overlapping files each get their own worktree branched from
   the plan branch (`git worktree add .claude/worktrees/<slug>-<part> -b <slug>-<part> <slug>`), merged
   back into `<slug>` when they return. A new worktree has no `node_modules` (`pnpm install --offline`)
   and its own `target/`.
3. For each ready task (dependencies done), mark it `[>]` and launch its agent with a brief containing:
   - the task text verbatim, the plan's goal and acceptance lines it covers;
   - the absolute path of the worktree to work in;
   - the contracts it consumes (types/commands from earlier tasks) and must produce;
   - "follow `architecture-guide` and `module-guide`; tests first; run `arch-check` before returning".
   Independent tasks: launch in parallel in one message.
4. When a builder returns: check its report (files, gate result, open items). If the gate is red or the
   report is vague, send it back (SendMessage) with what is missing. Do not fix it yourself.
5. After all tasks: launch `arch-reviewer` on the full diff. Findings go back to the builder that owns
   the files.
6. Mark tasks `[x]` (or `[!]` blocked), tick acceptance lines, update `feature.md` with decisions taken
   and `tests.md` with the test files that cover each scenario, and report to the user: verdict line, one line per open
   item. No process narration.
7. Commit only if the user asks. Once `<slug>` is merged into `main`, clean up from the main checkout:
   `git worktree remove .claude/worktrees/<slug>` (and any `<slug>-<part>`), `git branch -d <slug>`,
   then `git pull --ff-only` on `main`.
