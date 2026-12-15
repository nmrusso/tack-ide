# Tack IDE

A Tauri 2 desktop app (Rust backend, React UI) to run and supervise many
Claude Code / Codex sessions in embedded terminals. Agents first, code second.

- **Source of truth**: `docs/TECHNICAL.md`. Read the sections you need before designing or coding.
- Branches and worktrees use short kebab-case names (`m1-sessions`).
- **Every feature is implemented by a subagent** (`.claude/agents/`), never inline in the main session.
  The main session plans (`create-plan`), delegates (`execute-plan`), reviews (`arch-reviewer`) and reports.
- **Architecture**: hexagonal + DDD, one crate per module, four layers with fixed sublayers. Skill
  `architecture-guide`; how to build a module or use case: skill `module-guide`.
- **Gate** (must be green before a feature is done): skill `arch-check`.
- Node packages: **pnpm** only.
- Code, comments, tests and commits in English. UI copy in English by default, translated via i18n (Spanish ships as the first
  translation); never hardcode user-facing strings.
