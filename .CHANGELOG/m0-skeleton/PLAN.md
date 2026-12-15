# M0 — Skeleton

Goal: the app opens with one tab running the user's default shell in an embedded terminal, on the
final architecture, with the gate green.

Doc refs: TECHNICAL.md §2, §3 (all), §3.5 Terminal, §5, §9 M0.

## Acceptance
- [x] Given the repo, When I run `pnpm -C apps/desktop tauri dev`, Then a window opens with one tab running `$SHELL` (in the home dir; the project dir comes with M1). (Later: sessions replace the single shell tab, M1.)
- [x] Given that tab, When I click it or the app starts, Then I can type immediately (focus on the terminal).
- [x] Given the window, When I resize it, Then the terminal reflows (PTY gets the new cols/rows).
- [x] Given a running shell, When I close the app, Then the PTY process is terminated (no orphans).
- [x] Given a file in `domain/` that imports `sqlx` (test fixture), When arch-tests run, Then `domain-is-pure` fails naming the file.
- [x] Given the whole repo, When `arch-check` runs, Then every step is green.

Lines 1–3 are covered by unit tests on each side (UI focus/resize, backend spawn/resize) but still need a
manual run on a real display (`pnpm -C apps/desktop tauri dev`).

## Tasks
- [x] T1 Create the Cargo workspace, `crates/shared` kernel and `crates/arch-tests` — agent: rust-feature-builder
  - Scope: `Cargo.toml` (workspace), `crates/shared` (ids, base error, `EventBus` over tokio broadcast, `Clock`), `crates/arch-tests` (all rules of TECHNICAL.md §3.6, with fixtures proving each rule fails), `rustfmt.toml`, clippy config.
  - Depends on: —
  - Parallel with: T2
  - Done when: arch-tests pass on the real tree and fail on each fixture; gate (Rust part) green.
- [x] T2 Scaffold the React UI — agent: ui-feature-builder
  - Scope: `apps/desktop/ui` with Vite + React 19 + TS strict, Tailwind, shadcn/ui base, Zustand, i18n (`i18next` + `react-i18next`, `en` default + `es`, language from settings/OS), ESLint (`--max-warnings 0`), Vitest + Testing Library, folders per §5 (`shared/shortcuts` registry stub included).
  - Depends on: —
  - Parallel with: T1
  - Done when: `tsc`, lint and tests green; dev server renders an empty shell layout (sidebar / tabs / main / status bar placeholders).
- [x] T3 Add the Tauri app and the bindings pipeline — agent: rust-feature-builder
  - Scope: `apps/desktop/src-tauri` (Tauri 2, composition root, managed state), `@tauri-apps/cli` as devDependency in `apps/desktop` with `tauri dev/build` scripts, `tauri-specta` exporting `ui/src/bindings.ts` on debug builds, logging with `tracing` to `~/.local/share/ai-sessions-ide/logs`.
  - Depends on: T1, T2
  - Done when: `tauri dev` opens the UI from T2; a `ping` command round-trips through generated bindings; gate green.
- [x] T4 Build the `terminals` module (backend) — agent: rust-feature-builder
  - Scope: `crates/terminals`: domain `Terminal`, port `PtyHost`, impl `PortablePtyHost`; handlers `SpawnTerminal`, `WriteTerminal`, `ResizeTerminal`, `KillTerminal`; output via `tauri::ipc::Channel<Vec<u8>>` gateway; event `TerminalExited`; kill all PTYs on app exit. Env `AISIDE_SESSION_ID` placeholder.
  - Depends on: T3
  - Done when: integration test spawns a real shell, writes `echo hi`, reads `hi`, resizes, kills; no orphan after app exit; gate green.
- [x] T5 Render the terminal tab (UI) — agent: ui-feature-builder
  - Scope: `terminals/` TerminalView with xterm (+ fit, webgl with canvas fallback, unicode11, web-links), wired to T4 via bindings; one tab; focus on mount and on tab click; resize → `ResizeTerminal`.
  - Depends on: T4
  - Done when: acceptance lines 1–3 hold manually; Vitest covers focus-on-activate and resize dispatch; gate green.
