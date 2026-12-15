---
name: arch-check
description: Run the full quality gate of Tack IDE (fmt, clippy, Rust tests including the architecture tests, TypeScript check, ESLint, Vitest) and explain failures. Use before declaring any task done, when asked "run the gate", "does it pass?", "is it green?".
---

# Arch check

Run from the repo (or worktree) root. `pnpm gate` runs the six steps below in this order and stops at
the first failing one; run a single step by hand to iterate on it. Report the first failing step.

```bash
cargo fmt --all --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace            # includes crates/arch-tests (layer rules)
pnpm -C apps/desktop/ui tsc       # tsc -b: tsconfig.app.json (src, no Node) + tsconfig.node.json (tests, tooling)
pnpm -C apps/desktop/ui lint
pnpm -C apps/desktop/ui test      # vitest run, UI architecture tests included (`test:watch` for watch mode)
```

A fresh worktree has no `node_modules`: run `pnpm install --offline` first (plain `pnpm install` if the
store lacks a package).

Reading failures:
- `arch-tests` names the rule and the offending `use`. The fix is never to loosen the rule: move the
  code to the right layer, or introduce a port (trait in domain, impl in infrastructure, bound in
  `wiring.rs`). See `architecture-guide`.
- The UI's `tests/architecture.test.ts` names the rule (R1–R10, TECHNICAL.md §5) and the import
  (`R6 | <from> → <to>`). It is strict, with no baseline: move the code to its layer or feature, or go
  through the feature's public entry; never loosen the rule. `tests/duplicates.test.ts` names two files
  sharing 8 lines: extract the code.
- clippy warnings are errors (the workspace lint set in the root `Cargo.toml`). Fix them; when a
  suppression is truly justified, use `#[expect(lint, reason = "..")]` (reported when it goes stale),
  never `#[allow]`.
- Stale bindings (the `bindings` test fails, or TS errors about missing commands or types): run
  `pnpm bindings` from the root (`TACK_UPDATE_BINDINGS=1` on the `bindings` test of the `tack-ide`
  crate), which rewrites `apps/desktop/ui/src/bindings.ts` headless, and commit it.

Report: green, or the failing step with the 1–3 lines that matter.
