# Tack IDE — Technical design

> Status: **living design**, kept in sync with the code (last synced 2026-12-14).
> Implemented: milestones M0–M17 and the work tracks W1–W18 (§9). In progress: the integrity
> cleanup (`.CHANGELOG/integrity-cleanup/`). Known limitations: §8.

## 1. What it is

A desktop app to run many coding-agent sessions (Claude Code, Codex) in parallel, each in a **real
embedded terminal**, with a name, visible status and restore on reopen.

It is not a chat that hides the CLI: the CLI runs as is in a PTY, and the app adds what the terminal
lacks (named tabs, status, projects, persistence, shortcuts).

### 1.0 Vision

**Agents first, code second.** With agents, the classic IDE (VS Code, WebStorm) stops being the
center: the work is directing and supervising agents. Code is read to **understand what the agent is
doing**, not to write it by hand. Every UI decision is measured against that: the agent's terminal
leads; files and viewers are context tools.

**Project = root folder; worktree ≠ project.** You open a project (a repo or any folder) and inside it
you open as many sessions as you want. You can have **several projects open in parallel** in the same
app. What does not exist is having to open a worktree as if it were another project: in a classic IDE,
touching the code of another worktree means opening another window; here the file context **is the
session's**: you switch tabs and the tree, the open files and the editor move to that session's
worktree, instantly. Fixing something in an agent's worktree is one click.

### 1.1 Product requirements (fixed)

| #   | Requirement                                                                                                       |
| --- | ----------------------------------------------------------------------------------------------------------------- |
| R1  | Detects which CLIs are installed (Claude, Codex) and their versions.                                              |
| R2  | Many open sessions, in tabs, with an embedded terminal (does not launch external terminals).                     |
| R3  | React UI.                                                                                                         |
| R4  | Persists sessions; on reopen the app offers to restore them.                                                      |
| R5  | Configurable shell and terminal appearance (font/theme).                                                          |
| R6  | **A new session opens in the repo, on `main`, without a worktree.** Creating a worktree is opt-in per project.   |
| R7  | **Every session has a name**, editable (double click / F2), shown in the tab, the sidebar and the restore dialog. |
| R8  | **Click = type.** Selecting a tab or session focuses its terminal. There is no "attach" mode.                    |
| R9  | Smooth session switching with visible shortcuts (menus, tooltips, shortcut sheet). No learning curve.            |
| R10 | Status per session: working / waiting (with reason) / idle / exited / error.                                      |
| R11 | **File explorer** of the directory the session is working in (follows the worktree if the skill moves it), with **fixed icons per file type**, and **full management from the app**: create, rename, move (drag & drop), duplicate and delete files and folders. |
| R12 | **Lightweight code editor** (view, fix and save) with syntax highlighting for the usual languages (TS/JS, SQL, PHP, Rust, Python, JSON, YAML, Markdown, HTML/CSS, shell…). |
| R17 | **Visible subagents**: per session, the tree of subagents it launched (type, description, time, current tool, last activity) and **stalled-subagent detection** with an alert. |
| R13 | **Rendered Markdown viewer** (tables, task lists, highlighted code blocks), with a toggle to view the source.    |
| R14 | **Workflow artifacts panel (SDD)**: per session it shows the ticket, the tasks with their progress and the documents the skills create (`PLAN.md`, `feature.md`, `tests.md`…), live. **Configurable and enabled per project**, because it depends on each project's skills. |
| R15 | **Diff viewer**: what changed in the session (its worktree or the repo) against the base branch and what is uncommitted, file by file, side by side or unified. It is the main way to understand what the agent did. **Also across sessions**: see the changes of all the project's sessions together and compare one worktree against another. |
| R16 | **Basic LSP** in the editor: go to definition, find references, type/documentation on hover, marked errors and autocompletion. With open source servers that start on their own when a file of that language is opened; those that run code of the workspace wait until the user trusts the folder (§3.5 Project, Folder trust). |

### 1.2 Out of scope (for now)

- Keeping processes alive with the app closed (daemon). The MVP **resumes the conversation**, not the process.
- **Linux first.** macOS is being ported (the workspace builds and passes the gate on macOS; the app is
  not released there yet). Windows is being ported after it: the workspace builds and passes the gate
  on Windows, with what is not ported yet off there (§8).
- Kanban and canvas.
- Replacing the terminal with a custom chat (bubbles, like opcode or the Claude desktop app): the
  agent's CLI runs as is in the terminal.
- Heavy IDE features: refactors, debugger, running tests from the editor. The editor is for reading,
  navigating and quick fixes (with basic LSP).

## 2. Stack

| Layer                 | Choice                                                          | Why                                                                     |
| --------------------- | --------------------------------------------------------------- | ----------------------------------------------------------------------- |
| App shell             | **Tauri 2**                                                     | Small binary, Rust backend, system webview.                             |
| Async runtime         | `tokio`                                                         | Used by Tauri; the event bus (`tokio::sync::broadcast`); Tauri commands run their (synchronous) handlers on its blocking pool. |
| PTY                   | `portable-pty` (from WezTerm)                                   | Proven, cross-platform.                                                 |
| Persistence           | SQLite with `sqlx` (migrations in `migrations/`)                | Local, transactional, one writer at a time.                             |
| Rust ↔ TS contract    | `tauri-specta` (+ `specta`)                                     | Generates TS types for commands, payloads and events: a single contract. |
| Errors                | `thiserror` per module, mapped in presentation to one `{ kind, message }` shape (`shared::command_error!`) | Typed errors per layer; causes travel through `Error::source` and are rendered once (`shared::error_chain`). |
| Logs                  | `tracing` + `tracing-subscriber` + `tracing-appender`           | Structured, to a daily-rolling file.                                    |
| Frontend              | React 19 + TypeScript + Vite, **pnpm**                          |                                                                         |
| Terminal in UI        | `@xterm/xterm` + addons `fit`, `webgl`, `unicode11`, `web-links` | No in-terminal search yet.                                             |
| UI state              | Zustand                                                         | Simple, no boilerplate.                                                 |
| Components            | Tailwind + shadcn/ui-style components on `radix-ui`, `cmdk` for the palette, `lucide-react` icons | Accessible menus, dialogs and palette.             |
| Pane grid             | `dockview-react`                                                | Split, tabbed and dockable panes (sessions, editors, diffs, runs, previews). |
| i18n                  | `i18next` + `react-i18next`                                     | English by default, Spanish as the first translation; language chosen in Settings (defaults to the OS locale). No hardcoded UI strings. |
| Code editor           | **CodeMirror 6** + `@codemirror/language-data`      | Light and modular, loads languages on demand, handles large files, search, folding and line numbers; can become editable without changing engines. Monaco is too heavy for this. |
| LSP in the editor     | `@codemirror/lsp-client` (CodeMirror's official LSP client); `dompurify` for the servers' HTML | Definition, references, hover, diagnostics and autocompletion on the same editor. |
| Diff viewer           | `@codemirror/merge` (same engine as the editor)                 | Side by side and unified, language highlighting, no extra engine.      |
| Markdown viewer       | `react-markdown` + `remark-gfm` + `rehype-sanitize`; code blocks highlighted with `@lezer/highlight` (same theme as CodeMirror) | Renders GFM without dangerous HTML; a single color scheme across the app. Mermaid comes later. |
| File icons            | **Material Icon Theme** SVG set (MIT), bundled and fixed        | Stable mapping by extension and name (`package.json`, `Dockerfile`, `.env`…); does not depend on themes. |
| File tree             | Custom virtualized tree with `@tanstack/react-virtual`          | Thousands of nodes without stutter; lazy loading per folder.            |
| Filesystem (Rust)     | `ignore` (respects `.gitignore`), `notify` (watcher), `trash` (delete to the trash), `rustix` (operations relative to open folders, Unix), `windows-sys` (the Win32 open flags `FolderHandle` uses on Windows; constants only) | Fast listing, live changes.                       |
| Git and GitHub        | The `git` CLI only (no libgit2), `gh` for pull requests and CI  | The user's own git config and credentials; one adapter per tool.        |
| Child processes       | `crates/process` (PATH lookup, with `PATHEXT` on Windows, bounded runs with a deadline, process groups via `nix`, a session of its own via the `setsid` program on Linux and `perl`'s `POSIX::setsid` on macOS, the process table via `/proc` on Linux and `libproc` on macOS; on Windows a job object per child (`win32job`: closing it ends every process in it) started without a console window, and the process table through `sysinfo`) | A short CLI call ends by its deadline; a long-lived child is stopped with everything it started. |
| Tests                 | `cargo test` (+ `tokio::test`, dev-only helpers in `crates/test-support`; one Rust fake program, `tack-fake`, plays the CLIs, `git`, `gh` and a language server on every OS), Vitest + Testing Library |                                     |

## 3. Architecture

Hexagonal architecture + DDD, expressed in Rust.

### 3.1 Principles

1. **Four layers per module**: `domain`, `application`, `infrastructure`, `presentation`, each with
   **fixed sublayers** (3.3). A file lives directly in a sublayer, never loose or in an invented
   folder. A feature that asks for its own folder is a new module or gets dissolved.
2. **Dependencies point inward**: Presentation → Application → Domain ← Infrastructure.
   The domain imports nothing from the other three.
3. **Ports**: everything that touches the outside world (PTY, SQLite, filesystem, git, processes, hooks) is a
   trait in `domain` (or in `application/ports` if the domain does not know about it), implemented in
   `infrastructure`, and connected in the module's **wiring**.
4. **Every repository has its port in Domain**; Application never names the SQLite implementation.
5. **CQRS**: every use case is a `Command` or `Query` (its payload) with its `Handler`.
6. **Only entry points dispatch**: Tauri commands (≈ controllers), event handlers, jobs, and the
   `module_*` adapters through which another module calls this one (3.2).
   A handler never calls another handler; if it needs shared logic, it uses an Application service.
7. **A module talks to another only through its contract**: events, ports and payloads. Nothing else.
8. **Named conditions**: `session.is_waiting_for_user()`, not `status == Status::Waiting`.
9. **The repository loads and saves; it does not decide.** Rules are entity methods.

### 3.2 Rust conventions

| Convention               | Rule                                                                                                                 |
| ------------------------ | -------------------------------------------------------------------------------------------------------------------- |
| Crate per module         | **One crate per module** in `crates/<module>` → module boundaries are enforced by Cargo.                            |
| Ports as traits          | **Trait**, standard Rust naming (no `I` prefix): `SessionRepository`, `PtyHost`. The impl carries the technology: `SqliteSessionRepository`, `PortablePtyHost`. |
| Wiring                   | The crate's `wiring.rs` is the module's only public module and its **entry for the composition root**. `<Module>Ports` holds every port the module runs on (`SessionPorts`, `FilePorts`…); `<Module>Ports::new(..)` fills the real adapters (from the pool, other modules' handlers, the kernel) and `<Module>Handlers::build(ports)` builds every handler once on them (`<Module>Handlers::new(..)` = `build(<Module>Ports::new(..))`). Tests build the same handlers on fakes. |
| Test doubles             | Doubles that other crates' tests need (in-memory repositories, `<Module>Ports::in_memory`…) are compiled only `#[cfg(any(test, feature = "test-support"))]`; each crate turns the feature on for itself and its users in `[dev-dependencies]`, never in a normal dependency, so release builds carry none. |
| Module lifecycle         | Besides its handlers, `wiring.rs` exposes what the module does over the app's life: `start_event_handlers(..)`, `start_*` jobs, `forward_events_to_ui(app, handlers)`, `release_page()` (the page reloaded) and `shutdown()`. The composition root binds them in one `AppModule` impl per module (`module_lifecycles.rs`) and drives them from one ordered list, `AppModules::of_this_app()`: start after setup, release on a page (re)load, shutdown at exit, each in list order. A new module is one entry there. |
| Event buses              | **Each module owns its buses** (built by its `wiring.rs`) and publishes on them. Other modules get them through accessors on its handlers that return `&dyn EventBus<E>` (`TerminalHandlers::exits()`, `SessionHandlers::events()`…) and subscribe. |
| Module contract          | **Visibility**: the crate's `lib.rs` only re-exports as `pub` what belongs to the contract (events, ports, payloads, views, wiring). Everything else is `pub(crate)`. |
| Cross-module adapters    | A port of this module that another module answers is implemented in `infrastructure/services/module_<name>.rs` (`ModuleProjectRoots`, `ModuleSessionTerminals`…) on that module's handlers. These adapters and `wiring.rs` are the only places that use another module's `wiring`: the adapter is the entry point into the other module, as a Tauri command is into this one. |
| Layer rules              | Architecture test `crates/arch-tests` that parses every file with `syn` and fails on a forbidden import, a misplaced file or a misnamed type (see 3.6). |
| Dispatch                 | **No dynamic bus**: the entry point calls the handler directly (`handlers.create_session.handle(cmd)`). Handlers are **synchronous** (they may block on the disk, git, a PTY or the database); an async Tauri command runs them with `shared::run_blocking` (the blocking pool). |
| Command errors           | Each module's presentation declares its `{ kind, message }` error with `shared::command_error!` (`SessionCommandError`, `SessionErrorKind`). A module error's `Display` describes only itself; its cause travels through `source()`, and the message renders the whole chain once (`shared::error_chain`). A failed command is logged once, at its boundary (`.report_failure()` on its result). |
| Transactions             | Local SQLite, a single writer: explicit transaction in the repository when an operation touches more than one table. No generic unit of work. |
| Validation               | Validation in value object constructors (`SessionName::new`) + `application/validations` for input rules.      |
| Paths                    | Inputs are parsed into `shared::AbsolutePath` (the one key of a folder or file: `.`, repeated and trailing separators dropped; on Windows also `\\` separators, the drive upper case and `\\?\` taken off when a plain path names the same file) or `shared::RelativePath` (inside a root, never `..`, kept `/`-separated; on Windows `\\` separates too and a `:` is refused, a drive or a file's alternate stream). A relative path is joined component by component (`RelativePath::resolve`), so a built path has the system's separators. Canonical paths come from `dunce::canonicalize`, never `std::fs::canonicalize`, whose Windows form (`\\?\C:\\…`) git, Explorer and the user's own paths do not compare with. Whether a path is a folder or inside it is `shared::is_within` (`is_same_path` for one file): component by component, without case on Windows. Tests name folders that need not exist with `test_support::abs("/work/app")` (`C:\\work\\app` on Windows). |
| Tests location           | Integration tests in `crates/<module>/tests/` mirroring the layers; **inline unit tests** (`#[cfg(test)]`) allowed only in `domain` (Rust idiom, can access `pub(crate)`), inline or, when they outgrow the file, in a sibling `<name>/tests.rs` that `<name>.rs` declares as `#[cfg(test)] mod tests;`. Shared test helpers (scratch dirs, waiting without fixed sleeps, isolated git, migrated databases) live in `crates/test-support`. A test of something that exists on Linux only (inotify, `/proc`) is ignored elsewhere by name, `#[cfg_attr(not(target_os = "linux"), ignore = "<why>")]`, never passed silently. |
| Free functions           | A file holds one main type named after it, **or** the module-level functions of one stateless concept (pure rules, a parser, an event handler, a gateway); never a unit struct used as a namespace. Callers name the module: `port_allocator::choose(..)`, `on_terminal_exited::start(..)`. |
| Event handlers           | `presentation/event_handlers/on_<event>.rs`: a module-level `start(subscription, handler…)` that subscribes (`EventSubscription::spawn_subscriber`, the handler runs on the blocking pool) and, per event, builds **one** command and calls its handler. |
| Gateways                 | `presentation/gateways`: `<name>_gateway::start(app, subscription)` forwards a bus to the UI as a typed Tauri event; terminal output goes through `Channel`s, which only queue: what a process prints without end waits for the page (`shared::OutputFlow`, §3.5 Terminal). |
| Lints                    | The workspace lint set (`[workspace.lints]` in the root `Cargo.toml`, every crate opts in with `[lints] workspace = true`): `unsafe_code` forbidden, `clippy::all` plus a pedantic subset (no `unwrap` in production code, no lossy casts, no needless clones…); the gate runs clippy with `-D warnings`. A suppression needs a reason (`allow_attributes_without_reason`); prefer `#[expect(lint, reason = "..")]`, which is reported once stale. Tests may `unwrap`/`expect`/`panic` (`clippy.toml`). |

### 3.3 Fixed sublayers

| Layer            | Sublayer          | What goes there                                                         |
| ---------------- | ----------------- | ----------------------------------------------------------------------- |
| `domain`         | `model`           | Entities, value objects, pure rules                                     |
|                  | `repositories`    | Repository traits                                                       |
|                  | `services`        | Domain services and ports the domain knows about                        |
|                  | `types`           | Enums, types without behavior, constants                                |
|                  | `events`          | Domain events (`SessionRenamed`)                                        |
| `application`    | `commands`        | `<Action><Name>Command` (the use case payload)                          |
|                  | `queries`         | `<Action><Name>Query`                                                   |
|                  | `handlers`        | `<Action><Name>Handler`                                                 |
|                  | `services`        | Logic shared between handlers                                           |
|                  | `ports`           | Ports the domain does not know about                                    |
|                  | `mappers`         | Entity → view for the UI (`SessionView`)                                |
|                  | `validations`     | Input rules                                                             |
| `infrastructure` | `repositories`    | `Sqlite<Name>Repository`                                                |
|                  | `services`        | Adapters: PTY, processes, git, filesystem, hook listener                |
|                  | `mappers`         | Row / external response → domain                                        |
|                  | `jobs`            | Periodic tasks (cwd/branch polling)                                     |
| `presentation`   | `commands`        | `#[tauri::command]` = controllers: validate, call the handler, respond  |
|                  | `event_handlers`  | React to an event by dispatching a command                              |
|                  | `gateways`        | Emitting events/streams to the UI                                       |

File names in `snake_case` (Rust), one main type per file, named the same as the file.

### 3.4 Repo structure

```
tack-ide/
├── Cargo.toml                  # workspace, shared dependency versions, the lint set (3.2)
├── package.json                # root scripts: `pnpm gate` (3.6), `pnpm bindings`, `pnpm dev`, `pnpm icons`, `pnpm desktop-entry` (6.1)
├── apps/
│   ├── tack-hook/              # the hook program Claude and Codex run (§3.5 Provider)
│   └── desktop/
│       ├── scripts/            # staging the hook for the bundler, rendering the icons, the development desktop entry
│       ├── src-tauri/          # Tauri crate `tack-ide`: the composition root (below)
│       │   ├── src/
│       │   └── tests/          # app/ (one test binary) + signals, logging, watchers_shutdown, instance_lock
│       └── ui/                 # React (see §5)
├── crates/
│   ├── shared/                 # kernel: ids, base errors, EventBus, Clock, command errors, paths, shared concurrency helpers
│   ├── storage/                # storage kernel: SQLite file, embedded migrations, startup backup/migrate (§6.1)
│   ├── process/                # process kernel: PATH lookup, bounded child processes, process groups
│   ├── test-support/           # dev-only test helpers (scratch dirs, waiting, isolated git, migrated databases)
│   ├── sessions/               # Session module (and session sets)
│   ├── terminals/              # Terminal module
│   ├── providers/              # Provider module (CLI detection, launch plans, the hook listener)
│   ├── projects/               # Project module (and its worktrees)
│   ├── settings/               # Settings module
│   ├── files/                  # Files module (explorer + file reading)
│   ├── agents/                 # Agents module (subagents and their activity)
│   ├── changes/                # Changes module (the session's git diffs)
│   ├── language/               # Language module (LSP servers)
│   ├── workflows/              # Workflows module (SDD profiles, ticket, tasks, artifacts)
│   ├── inbox/                  # Inbox module (pending permission requests, questions, plans)
│   ├── catalog/                # Catalog module (skills, commands, agents, Codex prompts)
│   ├── reviews/                # Reviews module (diff comments sent back to the agent)
│   ├── pulls/                  # Pulls module (pull request, CI and review state per branch, via `gh`)
│   ├── assist/                 # Assist module (the editor's code assistant on `claude -p` / `codex exec`)
│   ├── resources/              # Resources module (CPU and memory per session, terminal and the app, from /proc)
│   ├── runs/                   # Runs module (run configurations, runs per worktree, the embedded preview)
│   ├── documents/              # Documents module (the files a session wrote, named or printed, read outside a project too)
│   └── arch-tests/             # the architecture "gate" (3.6)
├── migrations/                 # SQLite (sqlx), embedded in the binary
├── docs/
├── .github/workflows/          # release.yml: on a `v*` tag, the gate, both bundles and a draft release (docs/RELEASING.md)
├── .CHANGELOG/<slug>/          # plans (PLAN.md, feature.md, tests.md), one folder per milestone or track (§9)
└── .claude/
    ├── skills/
    └── agents/
```

**Composition root** (`apps/desktop/src-tauri/src`): `lib.rs` builds the kernel and every module
through its `wiring` (in dependency order), manages each module's handlers as Tauri state and runs the
app; `bindings.rs` registers every command and typed event once (tauri-specta) and exports
`apps/desktop/ui/src/bindings.ts`; `app_module.rs` / `app_modules.rs` / `module_lifecycles.rs` drive
every module's start, page release and shutdown from one ordered list (3.2, Module lifecycle). The
rest are the app's own OS adapters (instance lock, logging, login-shell environment, the hook
pipeline in `activity.rs`, run previews, relaunch, the windows' background in `window_theme.rs`, updater)
and app-level commands. It holds no use
case and no domain type (`composition-root-only-wires`, 3.6).

**Desktop tests**: every test file under `tests/` would be a binary linking the whole app, so the
app's integration tests share one binary (`tests/app/main.rs` declares each file as a module). Four
stay separate because they need a process of their own: `signals.rs` (process-wide signal handlers,
signals sent to the test process), `logging.rs` (the process-global logger, installed once),
`watchers_shutdown.rs` (counts the process's threads by name) and `instance_lock.rs` (a child forked
by another test would inherit the lock until it execs). Shell scripts the tests launch live in
`tests/fixtures/`.

Each module crate:

```
crates/sessions/src/
├── lib.rs                      # only re-exports the contract
├── wiring.rs                   # builds impls and handlers
├── domain/{model,repositories,services,types,events}/
├── application/{commands,queries,handlers,services,ports,mappers,validations}/
├── infrastructure/{repositories,services,mappers,jobs}/
└── presentation/{commands,event_handlers,gateways}/
```

### 3.5 Modules (bounded contexts)

#### Session (core)

- **`Session` aggregate**: `id: SessionId` (the kernel's: every module names a session with the same
  type, so ids cross module boundaries typed; text only at the UI and storage edges),
  `name: SessionName`, `provider: ProviderKind`, `project_id`, `cwd`,
  `provider_session_id: Option<ProviderSessionId>`, `status: SessionStatus`, `tab_order`,
  `created_at`, `last_active_at`, `closed_at`, `work_worktree` (below, "Location").
- **`SessionStatus`**: `Starting | Working | Waiting(WaitReason) | Idle | Exited(code) | Failed(msg) | Interrupted`;
  `WaitReason = Permission | Question | PlanApproval | Unknown`. `Interrupted`: its CLI was running
  (or starting) when the app quit; the session is still open (not closed by the user) and restorable.
- **Rules**: the name is not empty and has a maximum length; a closed session does not change status;
  a session without `provider_session_id` cannot be restored.
- **Location** (in memory, never saved; see §3.5 Project, "Following the session"): where its main
  agent works now (`current_cwd`, its launch `cwd` until its CLI reports another), its `active_worktree`,
  and **what placed it there and when** (`LocationSource`: `Launched` | `Restored` |
  `Agent { tool }` | `ProcessDirectory`, with `located_at`). Created or restarted → `Launched` at its
  launch folder (a restart also forgets its worktree); read back from a previous run or a set →
  `Restored` at its launch folder, whatever an older build had attributed to it (a set's entry
  `worktree` never places the restored session); resumed in the same run → keeps a location its own
  agent set (its CLI's first hook places it again).
  `SessionLocation` (query and `session-changed` `locationChanged`) answers `{cwd, branch, source,
  since}`; the UI's tooltips say it ("Moved by the session's agent: cd into ABC-123 · 10:42",
  "Restored location: where the session was launched").
- **The worktree it works in** (`work_worktree`, `SessionView.workWorktree`; decided 2026-12-17): the
  **linked** worktree of its project its main agent last moved into, by folder. It is what the session's
  pull request is looked up by (Pull requests, "What is tracked"), not where it is: its location, the
  status bar, the tooltips, the sidebar's "works in" label and the Files / Changes context still follow
  `current_cwd` and `active_worktree`. Why: a location does not say what a session works on. In a real run
  the hooks' `cwd` goes back to the main checkout minutes after `EnterWorktree`, and forth again, all day
  (the main agent runs commands from the repository's root); and a session read back from a previous run,
  a set or "Save for later" is `Restored` at its launch folder, the main checkout, maybe never to report the
  worktree again while its work only waits for a merge. Following the location, its pull request came and
  went with every move and was gone after every restart. Rules (`Session::attribute_work`, told the
  worktree's kind by `ProjectWorktrees::kind_of`, the Project module's listing): moving to the project's
  **main** worktree or to a folder of no worktree keeps it; moving into another linked worktree replaces it;
  a restart or a resume keeps it; closing the session drops it. It is **saved** (`sessions.work_worktree`),
  so it survives a restart; a set entry's `worktree` is it, and the session the entry brings back works in
  it again. A `workContextChanged` carries it (`workWorktree`). The session still owns the worktree: no
  worktree row comes back to the sidebar.
- **Default name**: a session created without a name gets its provider and the smallest number no open
  session of its project has ("Claude 1", "Codex 2"). `SuggestSessionName {projectId, provider}`
  (command `suggest_session_name`) answers the one it would get now; it holds nothing.
- **New session dialog** (decided 2026-12-22): it asks only what is needed to start. There is **no name
  field**: it always sends `name: null` and the session is renamed later, from its row or pane. Opened
  from a project (its "+" or menu) it does not ask for the project either, its title names it ("New
  session in tack-ide"); opened from anywhere else (the shortcut, the sidebar's button, an empty pane), or
  if that project is no longer open, it asks, with the active project chosen. The worktree name field (projects
  that create one) shows the project's template filled in with the suggested default name, and is sent only
  when the user typed it, so a name or worktree taken meanwhile gives the next free one instead of a
  refusal. The keyboard starts on the chosen provider, from where Enter creates; while the providers are
  still being detected it waits on the dialog and moves there with the answer, unless the user moved it.
- **Use cases**: `CreateSession`, `SuggestSessionName`, `RenameSession`, `CloseSession`, `ReorderSessions`,
  `ChangeSessionStatus`, `BindProviderSession`, `ListOpenSessions`, `ListRestorableSessions`,
  `RestoreSession` (one per session, each with its output channel), `SendToSession` (other modules
  only; see Reviews), `ListSessionProcesses` (other modules only: each open session's project name
  and the pid its CLI runs as; see Resources), `FindSessionProject` and `FindSessionProvider`
  (other modules only: lookups by id).
- **Events**: `SessionCreated`, `SessionRenamed`, `SessionStatusChanged`, `SessionClosed`.

#### Session sets (M15, in the Session module)

Park a project's open sessions under a name, work on something else, and bring the whole set back
later — every session resumed in its own conversation, where it ran, with the panes as they were.
Decided 2026-12-14: sets are per project, a project has any number of them, and parking stops the
processes (frees resources) but keeps each conversation resumable. One session can be put away on its
own too ("Save for later"): a set of kind `single`.

- **`SessionSet` aggregate**: `id`, `project_id`, `kind` (below), `name: SessionSetName` (trimmed, 1–60 characters;
  names may repeat), `created_at`, `updated_at`, `entries`, `layout` (the UI's pane arrangement,
  opaque JSON the backend never reads).
- **`SessionSetEntry`** (one per session, in tab order): `name`, `provider`, `launch_options`,
  `cwd` (where its CLI was launched: where it resumes), `worktree` (the worktree it works in, if any:
  the session brought back works in it again, Session "Location"),
  `conversation_id` (its `provider_session_id`: Claude `--resume <id>`, Codex `resume <id>`; none
  for a Codex session never bound), `conversation_seen` (whether the app saw a conversation in it, as the
  session knew it: §3.5 Provider), `layout_slot` (the id the session had when the set was saved,
  the key `layout` names it by) and `session_id` (the session holding the entry now: the one it was
  saved from, then the one its last restore brought back; closed, it is the one the next restore
  brings back).
- **`SessionSetKind`**: `group` (a project's sessions put away together) or `single` (one session saved
  for later, under its own name, with no layout). It is stored, not told from the number of entries: a
  project with one open session can be saved as a group, which keeps its panes and stays after a restore.
  Renaming a single one renames the session it brings back; updating it makes it a group.
- **Rules**: a set holds at least one session, all open and of its project; renaming to the same
  name changes nothing.
- **Use cases**:
  - `SaveSessionSet {projectId, name, sessionIds?, layoutJson, closeSessions}`: the project's open
    sessions (or the ones named) become a new set; with `closeSessions` they are then closed
    (`CloseSession`'s rule: terminal stopped, `SessionClosed`) — parking.
  - `SaveSessionForLater {sessionId}`: that session becomes a `single` set under its name, then it alone
    closes. Saved first; if it cannot be closed the set is taken back, so a session is never closed
    without its saved copy nor left open with one.
  - `UpdateSessionSet {setId, sessionIds?, layoutJson, closeSessions}`: the same, replacing the
    entries and layout of an existing set ("save current set" while a restored set is active).
  - `ListSessionSets {projectId}` (most recently saved first), `RenameSessionSet`, `DeleteSessionSet`.
  - `RestoreSessionSet {setId, forget}`: one session per entry, open and awaiting restore
    (`Interrupted`, like one a previous run left). It is the closed session the entry was saved from,
    with its id, so what is kept by session (its review comments) is still its own; a new one only while
    that one is open. It comes back at the entry's `cwd` — or the project root when
    that folder is gone (`cwdMissing`) — with its launch options and conversation id. Nothing is
    launched here (no process code): per entry the result says `resume` (the UI calls
    `RestoreSession`, one per session with its output channel) or `fresh` (no conversation id: the
    UI calls `RestartSession`, a new CLI session), or `failed` with the error kind. A resume whose
    CLI fails is restarted fresh by the UI with a notice (a Claude session nobody wrote to does not fail:
    it opens empty under the same id, §3.5 Provider). Without
    `forget` the set stays, its entries pointing at those sessions; with `forget` it is deleted.
    Open sessions are not touched: the UI asks first (save them as a set / close them / keep them).
- **Saved for later in the UI**: "Save for later" (the session's menu beside Close, its pane's header, the
  palette) saves at once and offers Undo in its toast. It asks first when the session or a subagent
  works or waits for the user, when there is no conversation to resume yet, or when a review comment on
  its work is being written. The project's "Saved for later" group in the sidebar lists them above
  "Saved sets" (each group's fold is remembered); a click opens one beside the open sessions, without
  questions. The UI deletes it once the session is back: its CLI reports the same conversation, or 15 s
  pass without an error. When the conversation cannot be resumed it starts fresh, with a notice, and stays
  saved; when nothing starts, what was opened is closed and it stays saved. One whose conversation is
  already open is shown, not opened twice.
- **What a saved session keeps**: name, provider, launch options, folder, worktree, conversation, review
  comments. It does not keep: text typed in the CLI's prompt and not sent, the terminal's scrollback, its
  place among the tabs (it comes back last) and, for a `single` one, its pane.
- **Event**: `SessionSetsChanged {project_id}` on the Session bus → UI `session-sets-changed`
  `{ projectId }` (saved, updated, renamed, deleted, restored).

#### Terminal

- Manages PTYs: spawn, write input, resize, read output, kill.
- **`PtyHost` port**; impl `PortablePtyHost`.
- Output is **not** a domain event: it goes through a `tauri::ipc::Channel<TerminalBytes>` straight to
  xterm (performance), as raw bytes (an `ArrayBuffer` in the page, never a JSON array of numbers). The
  process exit is an event: `TerminalExited`.
- **Flow control**: a Tauri channel only queues, and a program can print faster than the page reads, so
  a process waits for the page. Each output channel (a terminal's, a session's, a run's) has a
  `shared::OutputFlow`:
  - The PTY's reader thread waits while 512 KiB (`UNREAD_OUTPUT_LIMIT`) are sent and not taken; the PTY
    fills and the process blocks on its own writes. A message counts its bytes plus 512 (what queuing it
    costs), so many tiny ones are limited too. The limit is per channel, with no total: one terminal's
    flood never holds back what is typed in another, and dozens of them flooding are tens of MiB.
  - The page says what it took with `acknowledge_output {channelId, taken}` (a running total of
    messages), each 64 KiB or 32 messages, from xterm's write callback: output is taken once parsed. Output
    nothing shows any more (its terminal closed, its process restarted) is taken at once.
  - Every wait ends: the page takes something; the process ends (`TerminalOutput::process_ended`: what it
    left in the PTY still goes, up to the limit again, before `TerminalExited`); or nobody reads any more
    (another view attached, the page reloaded, its window closed, the channel failed).
  - On macOS a shell's exit itself waits until its output is read (its terminal is drained, then
    revoked): a shell seen exiting (`process::process_table::is_exiting`) counts as ended, so what
    it left still goes and its exit is not held back by a page that does not read.
  - A terminal that waits counts as printing (`CountTerminalOutput`), so its session does not look idle.
- **Windows' pseudo console** (ConPTY, as `portable-pty` opens it, inheriting the cursor) first
  asks the terminal where its cursor is (`ESC[6n`) and runs nothing of the program until it is
  answered. The PTY host answers that first query itself, as a new terminal would (`ESC[1;1R`),
  and leaves it out of the output (`StartupCursorQuery`): a terminal no page shows yet would
  otherwise never start, and a page's own answer would reach the program as typed input. Later
  queries are the program's and go to the page. The pseudo console's output reaches its end only
  once the console is closed, so when the program exits the waiter closes it first and then lets
  the reader drain (up to 2 s), and the exit still comes after the last output.
- Every terminal belongs to a session (`session_id`), and the PTY receives
  `TACK_SESSION_ID` in its env to correlate hooks. Other modules start terminals with
  `StartTerminal` (a typed session id and a launch); the UI's `SpawnTerminal` is its text form,
  always the user's shell.
- Other modules (not the UI) ask `FindTerminalProcess` (the pid of a terminal's process, its
  process session's leader) and `ListTerminalProcesses` (every running terminal's): see Resources.
- Ending a terminal ends its process session: the shell and every job it started, background
  ones in their own process groups included, found in the process table
  (`process::process_table::session_members`: `/proc` on Linux, `libproc` and `getsid` on macOS)
  and signalled while the shell is a zombie (its pid still reserved). Windows has no sessions: the
  shell is put in a job object of its own as soon as ConPTY started it (what it starts joins it);
  ending the terminal closes the job, which ends every process in it, and waits up to the grace for
  them to be gone. Its process exiting by itself closes the job too, so nothing it left behind
  outlives it. A process it started in the instant before joining the job is not in it (the
  standard library cannot start a process suspended without `unsafe`).
- The user's shell (`process::user_shell`): `$SHELL`, else the account's; on Windows PowerShell
  7 (`pwsh` on the `Path`), else Windows PowerShell (`%SystemRoot%\System32\WindowsPowerShell\
  v1.0\powershell.exe`), else `%ComSpec%` (`cmd.exe`). Settings' shell, when set, comes first.
  On Windows a program is looked up on the base environment's `Path` with `PATHEXT` before it is
  given to the PTY (see Provider).

#### Provider

- **`Provider` entity**: `kind (Claude|Codex)`, `binary_path`, `version`, `available`.
- **Detection**: `BinaryLocator` port (PATH + version with `--version`). The `PATH` is the one the
  user's login shell sets up, read in the background at startup (`login_shell_environment.rs`): an
  interactive login shell (`$SHELL`, else the account's shell from the user database: the directory
  service on macOS, where an app opened from Finder or the Dock may have no `$SHELL`) in a session of
  its own, without a terminal (through the `setsid` program on Linux, `perl` on macOS), read
  up to an end marker, at most 15 s. It starts from the app's own environment without what the tools that
  started the app left there (`launcher_traces.rs`: under `pnpm dev`, `npm_config_prefix` makes nvm refuse to
  set `node` up, and `npm_*`, `CARGO_*`… would reach every session; in an AppImage, see below). Until it answers, or when it fails, the one cached by the last run is
  used; with none cached, a process waits for it at most 3 s from startup, then gets the app's own `PATH`
  with the folders CLIs are usually installed in added after it (`process::usual_bin_folders`:
  `~/.local/bin`, the package managers' and the version managers', and on macOS Homebrew's
  `/opt/homebrew/{bin,sbin}` and `/usr/local/bin`, which an app opened from Finder lacks).
- **In an AppImage** its `AppRun` and GTK hook point the app at what is mounted at `$APPDIR`
  (`/tmp/.mount_<name>`): a program of the user's that got that environment would load the AppImage's
  libraries (`python3` does not start, `git fetch` fails in `libcurl`). The rule is
  `process::without_app_image`: with an `APPDIR`, `APPDIR`, `APPIMAGE`, `ARGV0` and `OWD` go; the
  entries under it (or under another AppImage's mount) leave every list, with the empty entry `AppRun`
  ends one with (the current folder, in `PATH` and `LD_LIBRARY_PATH`); a variable with nothing left is
  unset; so are `PYTHONDONTWRITEBYTECODE=1` and `GTK_THEME=Adwaita:dark|light`, which they set whatever
  the user had. The user's entries stay, in their order. It applies to the environment the login shell starts from
  and to the fallback (`launcher_traces.rs`), so to every session, terminal, run, language server and
  headless `claude`; to the environment cached by an older version (`without_mounted_app_images`); and,
  through `process::leave_app_image_out`, to each child that inherits the app's own: every
  `BoundedCommand` (git, `gh`, `--version`), the file manager, the browser (`open_web_page`: the opener
  plugin would hand it the AppImage's libraries, so the UI never calls it) and the relaunched
  `.AppImage`. Those start where the user started the app (`$OWD`), not in the mount, where `AppRun` starts it.
  The app's own process keeps it all: WebKit's helper processes need the libraries, the
  updater and the relaunch read `APPIMAGE`.
- **On Windows** no login shell sets the environment up: Explorer starts every app with the
  user's variables, so the user's environment is the app's own, without the launcher traces, with
  the usual folders added after its `Path` (`AppEnvironment`, read at once and never cached):
  `%USERPROFILE%\.local\bin` (Claude Code's native installer), `%APPDATA%\npm`, pnpm's, Bun's,
  Cargo's, Deno's, Volta's, Scoop's, mise's, WinGet's links, Git's `cmd` and the GitHub CLI's
  folder, nodejs (or nvm's link). Settings' shell is for terminals only there. Variable names are
  matched in any case (`Path` is `PATH`: `shared::variable_value`). A bare name is looked up with
  `PATHEXT`, kept to what can be started without a shell (`.com`, `.exe`, `.bat`, `.cmd`, in its
  order): folder by folder, so `claude` is `claude.cmd` in npm's folder; never the extensionless
  `sh` shim npm writes next to it, a `.ps1` or a `.js`. A `.cmd` is run through `cmd.exe` by
  `std::process::Command`, which escapes its arguments for it (Rust ≥ 1.77.2); a PTY cannot
  (`portable-pty` quotes for C programs only), so a batch file is started there only when every
  argument is plain (letters, digits and `-_.,:;=/\+@#$*?~'[]{}`, no `%`, `!`, `^`, `&`, `|`, `<`,
  `>`, `"`, `(`, `)` nor control characters); otherwise the terminal fails to start, naming the
  argument (`PtyError::UnsafeBatchArgument`). The app's own arguments are plain for it (Claude's
  hook settings go through a file, Codex's `notify` as TOML literal strings; see Status); a
  session name, model or extra argument that is not makes a session of npm's `claude.cmd` or
  `codex.cmd` fail to start, with that reason. npm's shim is not resolved to the `node` and script
  it runs: npm's, pnpm's, Yarn's, Volta's and Scoop's shims each have their own shape, and
  guessing what a batch file runs from its text is not safer than refusing; Claude Code's own
  installer gives `claude.exe`, which has no such limit. Canonical paths are already plain where
  they can be (`dunce`, see Paths); as a guard, a batch file and its PTY's folder still lose the
  `\\?\` of a canonical path where Win32 reads the plain form the same way
  (`process::start_path`: a drive path under `MAX_PATH`, no `.`/`..`, no name ending in a dot or
  a space, no device name): `cmd.exe` cannot use a `\\?\` folder and would fall back to the Windows
  folder, its batch file's own folder (`%~dp0`) then naming nothing. Other programs keep the
  folder as given; Codex's rollout locator takes a `cwd` that is the session's folder without
  case, or its plain form, as the session's (on Windows).
- **`launch_plan`** (domain service): builds the command for *new* or *resume*:

| Provider | New                                                                  | Resume                     |
| -------- | -------------------------------------------------------------------- | -------------------------- |
| Claude   | `claude --session-id <uuid> --name <name> --settings <hooks file>`  | `claude --resume <uuid> …` |
| Codex    | `codex -c notify=['…','codex']`                                      | `codex resume <id>`        |

- **A conversation that does not exist**: Claude writes a conversation's file with its first message, so a
  session nobody wrote to has none, and `--resume` of its id exits with "No conversation found with session
  ID" (checked with `claude 2.1.356`: no file is left, and `--session-id` with the same id starts normally).
  The opposite fails too: `--session-id` with the id of an existing conversation exits with "already in use".
  - **A session the app saw a conversation in is always resumed** (`Session::conversation_seen`, saved; passed
    to `PlanLaunch`): Claude may keep it where the app does not look (a `claude` wrapper that sets
    `CLAUDE_CONFIG_DIR`, a login shell that failed). It is seen when a hook that names the session's own
    provider session id says a turn started (Working: `UserPromptSubmit`, tools) or that the CLI resumed it
    (`SessionStart` of `resume`; a `--resume` that finds nothing fires none). It belongs to that id: another
    one (`/clear`, a restart) starts without it. A `Stop`, a wait or terminal output is no proof: Claude also
    says it is idle at an empty prompt.
  - Without that (nobody wrote to it, hooks that never reached the app, a row or set entry of an older app: the
    rest of what they saved proves nothing about that id), resuming asks the `ClaudeConversationLocator` port
    (`ConversationPresence`: exists / missing / unknown). *Missing* → it is planned as a new session with the
    **same id**, and its name, folder, options and hook, so it opens empty. *Exists* and *unknown* → `--resume`.
  - `ClaudeProjectsConversationLocator` looks for `<id>.jsonl` in every folder under
    `$CLAUDE_CONFIG_DIR/projects` (`~/.claude/projects` by default), with the variables the session is about
    to start with (the login environment, read at each lookup). Names only: no conversation is opened.
  - Missing too: Claude's folder exists but has no `projects` yet (a new user: no conversation was ever written).
  - Unknown: Claude's folder itself is absent, `projects` cannot be listed, a project's folder cannot be looked
    into (a link to an unmounted disk included) and no other has the file, `CLAUDE_CONFIG_DIR` is not absolute,
    or the id is not a UUID (it becomes a file name).
  - A conversation that was seen and that Claude deleted since is resumed, and fails with Claude's own error.
    Codex is never asked about.
- **`LaunchOptions`** (per session, chosen in the New session dialog, persisted, reused on restart and
  resume; the last choice is remembered per project and provider):
  - Claude: permission mode (default / accept edits / plan / auto / don't ask / **bypass permissions**) →
    `--permission-mode`; model → `--model`; effort → `--effort`.
  - Codex: sandbox (read-only / workspace-write / **danger-full-access**) → `-s`; approval (on-request / never)
    → `-a`; model → `-m`; **bypass** preset → `--dangerously-bypass-approvals-and-sandbox`.
  - Advanced: extra arguments, passed as separate argv entries (never through a shell).
  - Dangerous modes are shown in red in the dialog and flagged on the session (sidebar and pane header).

  Verified on `claude 2.1.346`: `--session-id <uuid>`, `-n/--name`, `--settings <file-or-json>`
  and `--resume` exist. On `codex 0.169.0`: `codex resume [SESSION_ID]` (accepts id or name) and `-c key=value`.
- **Models to choose from** (`ListProviderModels {provider}`, command `list_provider_models` →
  `[{id, name}]`; `ModelCatalog` port). A suggestion, never a limit: any model name can be typed. No CLI
  runs and nothing goes to the network, so the dialog never waits for it.
  - Claude: the aliases its documentation names, each the latest of its family, so they stay right
    without an app update: `opus`, `sonnet`, `fable` (`claude --help`, 2.1.348), `haiku`, `opusplan`
    (<https://code.claude.com/docs/en/model-config>). `default` is the list's own Default; `best` (the
    same as `opus`) and the `[1m]` variants (no effect on the current models) are left out.
  - Codex: the list it keeps itself in `$CODEX_HOME/models_cache.json` (`slug` is what `-m` takes,
    `display_name` is shown; only `visibility: "list"`, by `priority`, as its own picker), read at each
    call. Not a contract of Codex's: the file is untrusted (regular file, at most 4 MiB, plain-word ids
    and printable names only, at most 50 models), and one that is missing or odd means fewer models,
    never an error.
- **Id discovery** (`ProviderSessionLocator` port):
  - Claude: we generate it (`--session-id`), there is nothing to discover.
  - Codex: it cannot be set at launch → its `notify` names it (`thread-id`), and the session binds
    it; as the fallback, the new rollout file in `~/.codex/sessions/` (or `$CODEX_HOME/sessions`) is
    matched by cwd and start time and `BindProviderSession` is executed. What the CLI reports always
    wins over discovery.
- **Status** (`ActivitySource` port):
  - Claude: hooks (`UserPromptSubmit` → Working, `Notification` → Waiting with reason, `Stop` → Idle,
    `SessionStart` → Idle and its `session_id` becomes the session's provider session id (new after
    `/clear`), `PostToolUseFailure` with `is_interrupt` → Idle, `SessionEnd`) injected with `--settings`,
    **without touching `~/.claude/settings.json`**. `--settings` names a file of this run of the app,
    `<data>/tack-ide/hooks/claude-<pid>.json` (written before each Claude launch when it does not hold
    the settings already, `0600`, moved into place whole; `HookSettingsFile`), not the JSON itself:
    no `"` on the command line, which npm's `claude.cmd` on Windows could not take. Every session of
    the run shares it (it names the hook program only; `TACK_HOOK_SOCKET` tells sessions apart); the
    run removes it when it stops, and the next start removes those of runs that are gone. A failed
    write fails the launch (`ProviderError::HookSettings`). The hook runs a small binary (`tack-hook`) that
    sends the event to the app over a Unix socket (a named pipe on Windows). On Windows the hook
    runs without a shell (`"command": "<folder>\\tack-hook.exe"`, `"args": ["claude"]`; Claude Code
    2.1.139 and later): a shell command runs there in Git Bash, or in PowerShell when Git Bash is
    missing, and no one quoting suits both. Esc interrupts a turn without any hook: a Claude
    session Working whose terminal prints nothing (its spinner stopped) for 10 s is Idle.
  - Codex: `notify` via `-c` (`notify=['<tack-hook>','codex']`, TOML literal strings, no space: no
    `"`, for npm's `codex.cmd`; a basic string for a path holding a `'`; Codex appends the JSON as
    the last argument). Fallback: heuristic based on output activity. On Windows a command line holds at most
    32 767 characters, so a notification longer than that cannot reach `tack-hook.exe`.
  - A `presentation/event_handlers` translates each signal into `ReportSessionActivity`.
- **`tack-hook`** (`apps/tack-hook`, a separate binary): built with the app and found **next to the
  app's executable** (in development, the cargo target dir); without it the app runs without hooks.
  `tack-hook claude` reads the hook payload on stdin; `tack-hook codex <json>` takes it from its
  last argument. It always exits 0 and gives up after 1.5 s (it must never get in the CLI's way); it
  prints nothing, except the app's decision on a `PermissionRequest` (below).
- **Decisions** (`PermissionRequest`, the Inbox): the hook is subscribed with matcher `*` and a
  timeout of 1 h + 60 s. `tack-hook` sends its frame with a `request_id` and keeps the connection
  open, waiting **up to 1 h** for the app's reply. When Claude shows its own terminal prompt depends
  on who asks (verified on the screen of a real `2.1.348`, 2026-12-16, with the hook held 45–60 s):
  - the **main agent**, or a subagent it runs in the foreground: at the same moment the hook starts;
  - a **background subagent** (how Claude runs `Agent` calls by default) and a **fork**: only **once
    the hook ended without a decision**. While `tack-hook` waits, the terminal shows nothing of the
    request, so the app must (the subagent waits for the user, a system notification; §3.5 Agents,
    Inbox).
  With a decision it prints
  `{"hookSpecificOutput": {"hookEventName": "PermissionRequest", "decision": {…}}}`; with none (app
  absent or gone, reply `null` or for another request, wait over) it exits 0 silently and the
  terminal prompt, already on screen or shown then, answers.
- **Wire protocol** (hook → app): one frame per connection on the app's Unix socket —
  `$TACK_HOOK_SOCKET` (set on every session's environment), else
  `$XDG_RUNTIME_DIR/tack-ide/hooks.sock`, else `/tmp/tack-ide-<uid>/hooks.sock` (folder
  `0700`, socket `0600`). Only connections of the user's own processes are read (`SO_PEERCRED` on Linux, `LOCAL_PEERCRED` on macOS).
  On Windows it is a named pipe, `\\.\pipe\tack-ide-hooks-<random>`, a new name each time the app
  starts (nobody can take it first) and only from `$TACK_HOOK_SOCKET`: its security descriptor allows
  the user's account alone (one entry, the user's SID), remote clients are refused, a pipe of that
  name that exists already is not joined, and a connection is read only when the process at its other
  end (`GetNamedPipeClientProcessId`) runs as the user (`interprocess`, `sysinfo`; no `unsafe`).
  A pipe read cannot be bounded in time nor cut without `unsafe`, so the listener's reads run on
  threads of their own; a waiting hook's end therefore closes after the reply only once the hook
  closes its own (`tack-hook` exits on the reply), and stopping the listener sends the waiting hooks
  the reply without a decision instead of closing on them. A frame is a `u32` big-endian length N (1 ..= 8 MiB) and N bytes of JSON:
  `{"v": 1, "provider": "claude" | "codex", "session_id": "<TACK_SESSION_ID>", "payload": {…}}`.
  The listener (`HookListener`) decodes it and publishes `ActivityReported`.
  **Two-way for decisions**: a `PermissionRequest` frame also carries `"request_id": "<id>"` (ASCII
  letters, digits, `-`, `_`; ≤ 64) and its connection stays open. The app answers at most once on
  that connection with one frame of the same framing,
  `{"v": 1, "request_id": "<id>", "decision": {"behavior": "allow", "updatedInput"?: {…},
  "updatedPermissions"?: […]} | {"behavior": "deny", "message": "…", "interrupt": false} | null}`,
  and closes it (`null` releases the hook). The hook closing its end first is published as
  `ProviderActivity::HookRequestClosed`, with how its wait ended: **ran out** when the hook said so just
  before, with one more frame, `{"v": 1, "request_id": "<id>", "wait_over": true}`; **cut** otherwise (Claude
  killed it, or a `tack-hook` of an older version, which closes without a word; an older app ignores the
  frame). Port: `HookDecisions` (`HookListener::decisions`);
  stopping the listener releases every waiting hook.
  `tack-hook` makes the id of 128 random bits; the app takes any valid one (during an update, the old
  `tack-hook` may still be running). A frame that repeats an id that waits, whatever session it names,
  is closed and published as a request that does not wait: the original keeps its connection and
  its answer. So is one over 128 hooks waiting at once; the CLI's own prompt answers them.
  The frame's `session_id` is what the sender says: a process of the same user can report for another
  session (settle its requests, never answer them).

#### Agents (subagents)

Problem: skills launch many subagents and sometimes they get stuck; an hour goes by and you do not know
what is going on. Verified with `claude 2.1.346` (2026-12-13), Claude emits everything needed through hooks:

| Signal                                | What it carries                                                                          |
| ------------------------------------- | ---------------------------------------------------------------------------------------- |
| `PreToolUse` with `tool_name = Agent` | `tool_use_id`, `description` and `prompt` of the subagent about to be launched           |
| `SubagentStart`                       | `agent_id`, `agent_type`                                                                  |
| Internal `PreToolUse` / `PostToolUse` | the same fields **plus `agent_id` and `agent_type`**: you know which tool each subagent uses, with what input and how long it took (`duration_ms`) |
| `PostToolUse` with `tool_name = Agent` | `tool_response` with `status` and `agentId`: `completed` ends its subagent (without an `agentId`, only the one whose recorded launch it is); `async_launched`, `forked` or any other status (it goes on in the background) ends nothing |
| `PostToolUseFailure`                  | the same fields as `PostToolUse` plus `error` and `is_interrupt`: a failed tool is over; a failed `Agent` call fails its subagent (one whose launch is only a guess, when it can be no other or the user interrupted) |
| `SubagentStop`                        | `agent_id`, `last_assistant_message`, `agent_transcript_path`                            |
| Subagent transcript                   | `~/.claude/projects/<project>/<session>/subagents/agent-<id>.jsonl`                      |
| `agent-<id>.meta.json` (next to it)   | `toolUseId`, `description`, `agentType` of the `Agent` call that launched it; `finished: true` once it ended (not there while it runs) |

- **Correlation**: `SubagentStart` does not name the `Agent` call that launched it; the subagent takes the
  launch whose `toolUseId` its `.meta.json` names (read until it is there). Without it, the oldest
  pending launch of its type is a guess, corrected when the `.meta.json` shows up.
- **Claude's own runs are not subagents** (verified 2026-12-14 on real `2.1.346` sessions): a conversation
  compaction runs like a subagent and ends with a `SubagentStop` that no `SubagentStart` preceded, with a
  blank `agent_type`, no `agent-<id>.meta.json` and the compaction summary as `last_assistant_message`
  (its model call is only recorded in `<session>/subagents/model-calls/`, `"source": "compact"`). Every
  subagent launched with `Agent` has its `.meta.json` and its `SubagentStart` names its type. So a
  `SubagentStop` for a subagent never heard of, with no type and no `.meta.json` launch, is ignored. A blank
  type or description counts as none.
- **Model**: `SessionAgents` aggregate per session (its `AgentRun`s and pending launches); `AgentRun` per
  subagent: `agent_id`, `parent` (session or subagent), `agent_type`, `description`, `started_at`,
  `finished_at`, `current_tool` (+ summarized input and since when), `tool_count`, `last_activity_at`,
  `status: Running | Waiting | Stalled | Silent | Done | Failed`, `dismissed_at`. A closed session drops its subagents
  (`ForgetSessionAgents`, on `SessionClosed`). State is in memory (only while the app runs).
- **Waiting for the user** (`Waiting { since }`): a request of the subagent (a `PermissionRequest`:
  permission, question, plan) has no answer yet. It wins over `Stalled` and `Silent`, and while it lasts
  neither is reported: its tool takes as long as the user does. With several requests it waits since the
  first until the last is settled; then its time (its tool's, its silence) counts from that moment. The
  Inbox module knows the requests and when each is settled, and tells this one on every change which
  subagents of the session wait (its port `SubagentWaits` → `MarkWaitingAgents`); no rule is repeated here.
  A request nobody answered for the hook's whole hour still waits, in the terminal (below, Inbox).
- **Working again**: Claude can resume a subagent that ended, with the same `agent_id`. A `SubagentStart`
  or a tool start of an ended subagent makes it `Running` again (`AgentStarted`), listed even if the user had
  cleared it, without its end (`finished_at`, last message); it keeps its start, its tool count and its
  worktree until it works in another. Hooks are separate processes and arrive in any order: a report fired
  before the last one applied is stale (`HookStamp::is_stale_after`), so a late tool call never brings
  back a subagent that stopped after it, and neither does a tool that only finished.
- **How it ends** (2026-12-22: three foreground `web-fetch` subagents of `2.1.356` ended and no `SubagentStop`
  was applied; not known whether Claude sent it): with its `SubagentStop`, with the answer of its `Agent` call
  when it says `completed` (matched by `agentId`, else by the call's `tool_use_id`), or with its `.meta.json`
  (below, stall detection). The first one ends it and is reported; a `SubagentStop` after that only adds its
  last message, when it was missing (`AgentUpdated`). Each of them is told once, so unlike any other stale report
  an end that arrives late still counts, unless the subagent worked after it fired (`SessionAgents::record_late`).
- **Stall detection** (domain rule, configurable thresholds):
  - A tool running for more than N min → `Stalled` → "47 min in `Bash: pnpm test`" (you know what it is
    waiting on).
  - No tool running, no hooks **and** no writes to its transcript for more than M min → `Silent` → "no
    activity for 12 min", highlighted + system notification.
  - One that would turn, or is, stalled or silent (only then is its `.meta.json` read again) and has
    `finished: true` there is `Done` instead, since its transcript's last write. A record older than the last
    time it started or started a tool is about an earlier round of it, and ends nothing.
- **UI**: in the session's row and the status bar, a counter of active subagents (in the waiting color when one
  waits for the user, else an alert if any is `Stalled` or `Silent`).
  Each state has its own mark, told apart by shape and not only by color (`AgentStatusMark`): working = a blue
  pulsing dot, waiting = a waiting session's dot with its ring, stalled, silent, done and failed = an icon each.
  The waiting ones (and the branch that holds one) come first, in the sidebar and in the Subagents tab, and say
  what they ask for ("Waiting for you: Bash: pnpm test"), with **Review** in the tab (opens the Inbox on it; "Go
  to terminal" when only the terminal takes it). A waiting one never carries the stalled warning.
  Subagents are listed under their session in the sidebar (status, time, current tool, worktree).
  Selecting one (decided 2026-12-14) **never changes the center**, which always shows the session's terminal:
  Files, Changes, Artifacts and the status bar move to the subagent's worktree/directory, and the right panel
  opens the **Subagents** tab with its live view — prompt, messages, tool calls with their results (readable,
  not raw JSON), its last message when it finishes. Selecting the session row goes back to the session's own
  directory. A subagent working somewhere (even in a worktree it just created) never moves the context by
  itself: only the click does (decided 2026-12-14, see §3.5 Project, "Context").
- **Its session shows it too** (`sessionStatusTone(status, subagents)`, one rule for the sidebar, the pane header,
  the status bar and the palette, which lists waiting sessions first): a waiting subagent makes the session look
  like it waits, whatever its main agent does; one at work while the main agent is not shows as "Working in the
  background" (a blue ring, not the main agent's dot). A session that starts, ended or failed, or waits for a
  request of its own, shows its own status. Only the looks: `SessionStatus` stays the main agent's, and so
  `Ctrl+Shift+J` (next waiting session) does not stop at a waiting subagent.
- **Names**: a row shows the subagent's description, else its type, else "Subagent".
- **Clearing finished subagents** (decided 2026-12-14): finished subagents stay under their session (their
  transcript stays readable) until the user clears them: an × on each finished row (on hover or keyboard
  focus), "Clear finished" next to the "N finished" group and in the session row's context menu
  (`DismissAgent`, `DismissFinishedAgents`). `DismissAgent` also clears a stalled or silent one (2026-12-22), which
  then counts in no alert; `DismissFinishedAgents` takes only the ended ones. A subagent that runs or waits
  for the user cannot be cleared (`AgentStillRunning`).
  A cleared one is no longer listed (sidebar, Subagents tab) nor reported by later hooks, unless it works
  again (for a stalled or silent one: a hook or a transcript write that makes it run, or a request that
  waits); the flag lives with the subagent in the backend, so a UI reload (or another window) lists it cleared too. Subagents are not
  persisted, so nothing survives a restart to hide. Clearing the selected subagent gives the selection back
  to its session.
  - **In the UI** (`ClearSubagentButton`): the × is on the rows of the sidebar and of the Subagents tab, and
    "Clear" in the live view's header. A stalled or silent one has it too, always in sight, and its name and
    tooltip say that it only leaves the list: the subagent is not stopped, and is back if it works again. It
    leaves the counter and its session's alert with the row. "Clear finished" takes only the ended ones.
- **Actions**: interrupt the session (sends `Esc` to the PTY). Claude does not allow killing an individual
  subagent from outside; if that changes, it gets added.
- **Codex**: no verified equivalent; the panel shows only the session.
- **Transcript reads**: the path comes from a hook frame, so nobody vouches for it. Only a regular file
  is opened (links followed, never waiting on a FIFO or a device), of 1 GiB at most; a line over 16 MiB
  is shown cut, and a page ends early once its lines hold 32 MiB (reading on continues after it). The
  folder is not restricted to `~/.claude/projects`: Claude keeps it where the environment of each CLI
  says (`CLAUDE_CONFIG_DIR`, a wrapper), which the app does not know for certain.
- **Ports**: the Provider module's `ActivitySource` (hooks), `AgentTranscriptReader` (jsonl and
  `.meta.json`), `AgentTranscriptWatcher`, `SilenceNotifier`. Use cases: `RecordAgentActivity`,
  `FindSessionAgents` (other modules; the UI sends it as `ListSessionAgents`),
  `ReadAgentTranscript`, `WatchAgentTranscript`, `UnwatchAgentTranscript`,
  `DetectStalledAgents` (job), `MarkWaitingAgents` (sent by the Inbox module), `NotifySilentAgent`,
  `ForgetSessionAgents`, `DismissAgent`,
  `DismissFinishedAgents`.
- **Events**: `AgentStarted` (also when it works again), `AgentUpdated` (tool started or finished,
  launch corrected, back to running, its last message told after its end), `AgentWaiting` (it started to wait for the user), `AgentStalled` (stalled or silent), `AgentFinished` (done or failed), `AgentDismissed`
  (cleared by the user); the UI gets them as `agents-changed` (`change: "dismissed"` drops the row).

#### Inbox

One list of everything waiting for the user, from every session **and every subagent**, answerable
from the app. Verified with `claude 2.1.346` (2026-12-14, `.CHANGELOG/m10-inbox/feature.md`) and, for when
the terminal prompt shows, `2.1.348` (2026-12-16, `.CHANGELOG/tryout-fixes/feature.md`).

- **Kinds** (`PendingRequest`, by tool of the `PermissionRequest`): `Permission` (any tool),
  `Question` (`AskUserQuestion`), `Plan` (`ExitPlanMode`), and `OpenSession`, which can only be opened: a
  Codex session whose status is Waiting (Codex has no external approval), or a subagent's request that only
  the terminal takes any more (Terminal first).
- **What it shows**: session, subagent (`agent_id`, `agent_type` — the request carries them — and
  the description of the `Agent` call that launched it, from the Agents module), cwd, tool, a
  one-line summary and a typed detail (command, with whether it leaves the CLI's sandbox or runs in
  the background; Edit/Write diff; notebook edit: cell, mode and new source; file, URL, questions,
  plan), and Claude's `permission_suggestions` ("always allow …").
- **Nothing is approved unseen**: an allow approves the whole tool input, so every field the typed
  detail does not show (no place for it, or a value of another type) is named in `unshownFields`, by
  path (`timeout`, `questions[0].options[1].preview`), next to the full input (`toolInputJson`). The
  names come from the input's own keys (`InputFields`), so a newer CLI's field is reported without a
  code change. A tool without a typed detail shows its full input. In the item:
  - The fields left out are named in a notice, except the common harmless ones with a plain number (Bash
    `timeout`; Read `offset` and `limit`), shown as plain details. Either way the full input opens in place.
  - A Bash call outside the sandbox carries a warning, one in the background a label; a notebook deletion
    stands apart from a replacement. A long file opens past its first 200 lines. Paths, URLs and "always
    allow" rules wrap instead of being cut, and each rule says where it is kept.
  - Characters that do not show (bidirectional, zero-width, tags, control) are drawn as a mark with their
    code, `U+202E` (`VisibleText`, `shared/lib/invisibleCharacters`; the ranges of the Reviews module's
    `invisible_characters.rs`, plus control characters). `InlineDiff` and the review preview use it too.
- **Answers** (`PendingRequest::decide`):

| Kind       | Allow | Allow always (suggestion n)                        | Deny (message)             | Answers                                   |
| ---------- | ----- | -------------------------------------------------- | -------------------------- | ----------------------------------------- |
| Permission | yes   | allow + `updatedPermissions: [suggestion n]` (Claude writes the rule, e.g. to `.claude/settings.local.json`) | yes | — |
| Question   | —     | —                                                  | yes                        | allow + `updatedInput` = input + `answers` (by question text; free text allowed) |
| Plan       | —     | —                                                  | yes: "keep planning" + feedback | —                                    |
| OpenSession| —     | —                                                  | —                          | —                                         |

- **Plans are only sent back from the app**: Claude ignores an allow on `ExitPlanMode`; approving a
  plan needs the terminal.
- **Terminal first**: for the main agent (and a foreground subagent) the terminal prompt and the hook run
  in parallel; the first answer wins and Claude ignores the other. A background subagent's or a fork's
  request has no terminal prompt while its hook waits (§3.5 Provider, Decisions): the app is the only
  place to answer it. The app never offers an answer for a request already settled:
  - The same agent's `PostToolUse` / `PostToolUseFailure` with the same tool and an input that
    contains the request's (there is no `tool_use_id`; a question's finished input adds
    `answers`) → settled; its hook (still alive, Claude does not kill it) is released. A request
    reaching the app after its call finished (hooks race) is released at once.
  - Its hook closing (`HookRequestClosed`: Esc, interrupted turn, CLI exit) → settled, except a subagent's
    request whose hook waited its whole hour (`ClaudePermissionRequest::DECISION_WAIT`) and said so
    (`HookWaitEnd::RanOut`; no clock of the app decides it, so a suspended computer changes nothing):
    Claude shows its prompt only then, so it stays as an `OpenSession` item that keeps its tool and input, and
    the subagent keeps waiting. Besides what settles any request, that subagent's next tool start does (it was
    denied in the terminal and went on).
  - `Stop` → the **main agent's** requests only (a background subagent may still wait);
    `SubagentStop` → that subagent's; `SessionEnd` (not `clear`/`logout`/`resume`),
    `SessionClosed` and the session no longer running (`SessionStatusChanged`: a CLI that crashed or was
    killed sends no `SessionEnd`) → all of them.
  - An answer whose hook is gone meanwhile is reported (`Gone`) and the item leaves.
- **One press answers one request the user chose** (UI). Holding a key, a list that moves and a double
  click never answer a request the user did not act on:
  - A key answers (or goes to a session) once per press: it must be released before it counts again
    (`isFreshPress`), whether or not the webview flags repeats. That includes the `A` of
    `Ctrl+Shift+A` and an `Enter` held on a button or in a field.
  - When the current request leaves by itself, or one arrives in an empty list, the one shown next is
    only proposed (dashed outline, a notice): no key acts on it until the user moves to it, clicks it
    or focuses it.
  - After the user's own answer, or when the inbox opens, the current request takes keys once the pause
    ends.
  - The pause: for half a second after the list opens or moves (a request comes or goes, the full input
    or a long file opens in place), its answers are dimmed and the pointer presses nothing in it. A press
    made during it starts it over.
- **The bar over the terminal** (`SubagentRequestBar`): while a subagent of the session on screen has a request
  the app can answer, its pane shows the oldest one ("<subagent> asks for permission", "1 of N") with Review
  (opens the Inbox on it), Deny and Allow. The main agent's requests have none: Claude's prompt is on screen.
  - The rules above hold. **Allow** only shows next to the whole request (`shownWhole`): a command, file, URL or
    search of one line and at most 160 characters, with its description, folder and plain fields; never with a
    field left out, outside the sandbox, in the background, a change to a file, or a tool without a typed
    detail. Anything else is reviewed or denied. Questions and plans are only reviewed.
  - **Allow needs the whole request in sight, as measured** (`useWholeInSight`): in a pane with no room for it
    the text scrolls, there is no Allow ("Too long to show here: review it.") and Review and Deny stay in
    sight. Measured before it is first offered, on every change of size of the pane, the text or the font, and
    again at the press; when it comes back, so does the pause.
  - Each request comes up with the pause of a list that moved, and again when its project is back on screen.
    It never takes the keyboard (not even with a press), and no shortcut acts on it.
  - It lies over the terminal's first lines and takes no room, so the terminal keeps its size: a resize makes
    the CLI draw its screen again.
- **Model**: `SessionRequests` aggregate per session (its requests, oldest first, deduped by id, and
  the last finished calls), in memory. Use cases: `RecordRequestActivity`, `AnswerPendingRequest`,
  `ListPendingRequests`, `TrackSessionWaiting`, `ForgetSessionRequests`, `NotifySubagentRequest`.
  Ports: the Provider module's `HookDecisions`, `SubagentDirectory`, `SubagentWaits` (over the Agents
  module), `SubagentAttention` (over the Session module), `SessionProviders`.
- **Events**: `PendingRequestsChanged` (a session's full list, and the request that arrived if one
  did), to every window as `pending-requests-changed`.
- **System notification of a subagent's request**: a subagent never makes its session `Waiting`, so each new
  request of one is notified on its own, once (`NotifySubagentRequest`), through the Session module's
  `NotifySessionAttention`: titled "<subagent> · <session>", with the same texts, a click activates the
  session, and nothing while the user looks at that session (the active one, the window focused). A foreground
  subagent's prompt is also told by Claude's `permission_prompt` notification, 6 s later: that one is
  left out when it comes within 30 s of the request's own (`AttentionReason::Prompted`).

#### Project

- **What it is**: a root folder (usually a git repo; if it is not git, it works the same without the
  branch/worktree features). Every session belongs to a project and starts at its root.
- **First run**: welcome screen with the app's logo, **Open folder…** and recent projects.
- **Several in parallel**: the sidebar groups by project (project → its sessions). `Ctrl+Shift+O` opens another;
  closing a project closes (and saves for restore) its sessions. On reopen the app restores the open
  projects and, inside each one, their sessions.
- **Use cases**: `OpenProject`, `CloseProject`, `ListOpenProjects`, `ListRecentProjects`,
  `UpdateProjectSettings`, `SetProjectTrust`, `GetFolderTrust`.
- **`Project` entity**: `id`, `path` (root), `name`, `is_open`, `last_opened_at`, `worktree_mode: Off | Create | Ask`
  (default **Off**), `worktree_name_template` (placeholders `{session}`, `{provider}`; e.g. `{session}`),
  `trusted` (default **no**; see Folder trust).
- **New worktrees stay in the project**: the app creates them at `<root>/.claude/worktrees/<name>`, for a
  project (`CreateProjectWorktree`) or a new session. The repository decides what `.claude` is, so when it
  or `.claude/worktrees` is itself a link (to anywhere, or to nothing) the worktree is refused before git
  runs and nothing is written (`worktreesFolderLinked`; the text names the link). Only those two folders are
  checked: a root reached through a link works. After git ran, the path it reports must be inside the root;
  if a folder was swapped meanwhile, the error says where the worktree is (`worktreeOutsideProject`), no
  session starts and nothing is deleted.
- **Folder trust**: opening a folder is not trusting it. What would run the folder's own code without
  the user asking for it needs the project's trust first: language servers that run workspace code
  (Language), the assistant's project context (Assistant), and the filter drivers and object fetches its
  git config names (Changes). Everything else works the same.
  - **The decision is the project's** and covers its root, its repository's worktrees and everything
    inside them (so the folders of its sessions there). New projects start untrusted; the ones saved
    before this existed stay trusted. It is saved with the project, survives restarts, closing and
    reopening, and is granted and revoked with `SetProjectTrust`, which publishes
    `ProjectTrustChanged` (UI: `project-trust-changed`, `{projectId, trusted}`).
  - **Who decides about a folder** (`folder_trust`, a pure domain rule): the folder is resolved first
    (symlinks, `..`) and the closest project folder that holds it wins, so an untrusted clone opened
    inside a trusted project stays untrusted. For one same folder, the project rooted there wins over
    one that only lists it as a worktree. Trust never reaches up: trusting `repo/api` does not trust
    the rest of `repo` (how git reads `repo` for that project: next point). A folder in no known project, missing or unreadable is **untrusted**. A closed
    project still decides for its own root, not for its worktrees.
  - **Git reads go by the folder that was opened**: git runs at the top of a repository, which may be
    above the project. The app's reads have the trust of the folder the request names or of the top,
    whichever level git runs at: the config that runs is the repository's, the same one that applies to
    the trusted folder. Decided on every read and never kept as the top's own trust: a request for `repo`
    or `repo/other` stays restricted while `repo/api` is trusted, and so does an untrusted repository
    that contains a trusted one (Changes). Language servers and the assistant only go by the folder.
  - **How modules ask**: the `TrustedRoots` port of the kernel (`trusts(path)`; `distrusts(path)`: it is in
    a project that is not trusted, not just in none), beside `KnownRoots`.
    It is a required constructor argument of the modules that need it, never open by default. The UI
    reads `ProjectView.trusted`, and `GetFolderTrust` → `{trusted, projectId}` for any folder
    (`projectId`: the project to trust; `null` when the folder is in none).
  - **In the UI**: Project settings → Trust shows the decision and changes it; the editor's notice
    (Language, Untrusted folders) and a list of changes or diff that needs it (Changes) grant it too
    (`TrustOffer`; in a folder of no project it says to open it as one). Trusting asks once, saying what it allows and that the
    agent sessions the user starts do not depend on it; taking the trust back does not ask. `useFolderTrust(path)`
    (feature `projects`) is the live answer for a folder: read again when a project opens, closes or
    changes its trust.
- **Git info** (`GitInspector` port): current branch, whether the cwd is a worktree and of which repo.
- **Following the session** (verified with `claude 2.1.346`, 2026-12-13): every Claude hook carries the session's
  current `cwd`, and it changes in the `PostToolUse` of `EnterWorktree` (from `repo/` to
  `repo/.claude/worktrees/<name>`). The session's **own location** is its **main agent's** real working
  directory: its launch `cwd`, changed only by signals of the main agent itself (decided 2026-12-14):
  1. `cwd` from the **main agent's** hooks (Claude; `EnterWorktree` / `ExitWorktree` included, and a
     Bash `cd` into a worktree too: Claude reports the shell's directory as `cwd`, decided 2026-12-14 to
     keep it, it is right for sessions without subagents) → primary source, arrives at the very moment
     of the change. A hook is **not** the main agent's (it never moves the session, whatever its `cwd`)
     when its payload carries `agent_id` (a subagent's tool calls, permission requests,
     `SubagentStart` / `SubagentStop`), or — for a background **fork** (`Agent` without
     `subagent_type`; its transcript `<session>/subagents/agent-<id>.jsonl`, `.meta.json`
     `"isFork": true`, the parent's `session_id`) whose payload might name no `agent_id` — when its
     `transcript_path` is a subagent's transcript (its `<id>` becomes the hook's subagent) or any file
     other than `<session_id>.jsonl` (`ClaudeHookEvent::is_main_agent`).
  2. The folder of the CLI's own process (Codex / no hooks, while it runs; `/proc/<pid>/cwd` on
     Linux, `proc_pidinfo` on macOS, the process's own parameters through `sysinfo` on Windows:
     `process::process_table::current_directory`) → polling fallback.
     The process polled is the leader of the session's terminal (the process the terminal started:
     the CLI, its agent), never a shell or tool the agent spawned.
  The paths a tool call touches (the main agent's or a subagent's) never move the session.
  When it changes, `SessionLocationChanged { from, to, branch }` is emitted, and `SessionWorkContextChanged`
  when the new folder is in another worktree of the project (the session's `activeWorktree`). The app
  **does not create** worktrees in Off mode.
- **Work delegated to a worktree without the session moving** (seen in a real run, 2026-12-13): the main
  agent creates a worktree with shell commands (`git worktree add …`) and hands the work to a **subagent**
  (often a background fork); the session's `cwd` never changes. The session stays where its main agent is;
  the subagent gets its own location:
  - **The session owns the worktree** (decided 2026-12-14): the user works with sessions, not worktrees.
    Worktrees are never listed in the sidebar. The project's worktree list (`git worktree list`, refreshed
    on `.git/worktrees` changes) is kept by the app only to attribute subagents' work and to fill the
    context selector. A session's location is its own (see "Following the session"): a subagent working in
    a worktree never moves it, and neither do the paths its main agent's tool calls touch.
  - **Attribution (subagents only)**: paths in tool calls of a **subagent** (hooks with `agent_id`:
    `file_path` of Read/Edit/Write/NotebookEdit, `path` of Grep/Glob, `cd <dir>` / `git -C <dir>` and
    absolute paths in Bash commands) are matched against the project's worktrees → each subagent gets an
    **active worktree** (most recent match), its location. The session's own row shows the worktree it is
    in (its own location); each subagent row shows its active worktree (both only when it is not the
    main worktree).
  - **Subagents in the sidebar**: under each session row, its subagents — running ones always visible (the ones
    that wait for the user first),
    finished ones folded in an "N finished" group. Clicking a subagent selects it: Files, Changes,
    Artifacts and the status bar move to its worktree and the right panel shows it in the Subagents tab;
    the center keeps the session (see §3.5 Agents, UI).
  - **Context** (decided 2026-12-14): **Auto** is the selected subagent's location when a subagent is
    selected, else the active session's own location; clicking the session row is the session's location.
    Only a click moves it: a subagent's activity, or a new worktree appearing, never switches the context
    by itself. Files, Changes and Artifacts show the context in their header, **mostly as a label**:
    - While the context's location is a **linked worktree** (a session working in one, or a selected
      subagent), it is read-only: it names that worktree/branch and cannot be switched.
    - Only while it is the repository's **main checkout** is it a selector (Auto + main + each worktree
      once, the active ones marked), to look at worktrees no session or subagent owns. A pick is a **pin**
      with a "Back to <session>" action (back to Auto); it belongs to the selection it was made under:
      selecting a session or subagent (or the session's main agent moving) drops it.

- **What happens in the UI when the session moves** (its main agent, while the session is the selection):
  the tree changes its root to the worktree; open files are **remapped** to the same relative path inside
  the worktree (you had `repo/src/a.ts` open → it becomes `worktrees/x/src/a.ts`). If any had unsaved
  changes, it stays pointing to the original with a warning, so nothing is lost. A pin is dropped instead
  (its editors stay where they are).

#### Files

- **What it does**: list a directory's tree, read a file for the viewer, report changes.
- **Tree root** = the context (§3.5 Project, "Context"): the active session's own `cwd`, or the selected
  subagent's worktree. If the session's main agent moves (`SessionLocationChanged`: the worktrees skill,
  `EnterWorktree`), the tree switches to the new worktree on its own; a subagent's work never moves it.
- **Ports**: `FileSystem` (list folder, read file, metadata; for other modules a size-capped read
  through `take(max + 1)`, a file's head and a folder's visible entries), `FileWatcher`, `GitStatusReader`,
  and for other modules `EntryWatcher` (subscribe to some entries of a folder, hear root-relative `/` paths).
  Impls: `IgnoreFileSystem` (`ignore` crate, respects `.gitignore`), `NotifyFileWatcher`, `GitCliStatusReader`,
  `MultiplexedEntryWatcher` (one instance built by the composition root and shared by Workflows and Catalog:
  one watch per canonical folder with the union of its subscribers' entries, changed in place as they come
  and go and stopped with the last; listeners are called on its thread without its lock, and that thread
  exists only while something is subscribed).
- **Watches are bounded** (a repository decides what its links lead to, and inotify watches are shared by
  all the user's programs). `EntryWatcher` follows links, since linked skill folders must refresh live, with
  one non-recursive watch per folder and each real folder once, so a loop ends. Per root: 20,000 folders of
  its own, 16 levels deep, and 2,000 folders reached through links, 6 levels from the link (`WatchLimits`).
  The root's own folders come first, then the links, level by level. Folders that appear later count against
  the same limits. At a limit the app logs it once and the folders already watched keep working. The tree's
  watcher (`NotifyFileWatcher::watch`), the git-state watcher and the worktree watcher follow no links.
  What a new folder already holds when its watch starts is reported with it.
- **Folder watches on macOS** (`FolderWatcher`): FSEvents watches trees, and `notify` rebuilds its stream
  (every path again) for each path no recursive watch covers and refuses paths past a twelfth of the
  open-files limit, so a watch per folder crashed on a large tree. There the root gets one recursive watch,
  as does each folder reached through a link outside it (or on another volume), and the watched folders
  (the same ones as on Linux: ignore rules, entries, `WatchLimits`) filter what it reports, so both report
  the same changes. A change made just before a watch starts, which FSEvents may still report, is dropped
  in the watch's first seconds when its path's status time predates the watch; a path FSEvents reports
  again with nothing changed there (same inode and status time) is not reported twice; a watched
  folder's own creation is reported by its parent only. The app raises its own
  open-files limit on macOS at start (an app opened from Finder gets 256; up to the hard limit, at most
  10,240: `process::raise_open_files_limit`).
- **Paths through links**: macOS reports a change under its real path (`/private/var/…` for a folder
  opened as `/var/…`, `/private/tmp` for `/tmp`), Linux under the path watched. The watchers compare
  and publish paths spelled from the folder as the app gave it (`shared::PathAlias`: given and real).
- **Rules**: lazy loading per folder; dot-files **shown** by default and git-ignored entries **shown dimmed** (like `.env`), each with a toggle remembered per project; `.git` is never listed;
  binary files and files over 5 MiB are not opened in the viewer (a notice and "open with…" are shown); an image
  is shown up to 32 MiB. An image is told by its first bytes, the only ones read of a file over 5 MiB that is none.
- **Ignore rules are compiled once per working tree** (the folder holding `.git`; outside git, the listed
  folder): listing thousands of sibling folders (a monorepo's `.CHANGELOG`) reads each `.gitignore` once,
  not once per folder. Before each listing one `stat` per ignore file that applies (every `.gitignore` /
  `.ignore` from the folder up to `/`, `info/exclude`, the global excludes and git config) tells whether
  one changed, appeared or went away; then that tree's rules are read again. It does not depend on the
  folder being watched. The global excludes and git config are found through the `ProcessEnvironment`
  the module is given (`HOME`, `XDG_CONFIG_HOME`, `GIT_CONFIG_GLOBAL`; production: the app's own). In a git working tree, what is inside an ignored folder is ignored too (as git
  sees it).
- **A repository brings its own ignore files, so they are read bounded**: the module reads them itself
  (`FolderRules`) and gives their lines to the `ignore` crate, which only walks and matches. `.gitignore`,
  `.ignore` and `info/exclude` count only as regular files (not a link, a device or a FIFO) of up to 128 KiB;
  `.git` and `commondir` as pointer files only as regular files of up to 4 KiB. Any other is skipped with a
  warning and the remaining rules apply. The global excludes are the user's own: a link is followed there. Each
  working tree has its own lock, so reading one's rules never makes another's listing wait.
- **For other modules**: `HoldRoot` / `LetGoRoot` follow a root on the tree's own watch of it, whatever the
  page watches or releases (`WatchedRoots` counts both apart); `ReadExactFile` reads a regular file at a
  canonical path under no root, with the limits and the image detection of `ReadFile` and never through a
  link: whoever asks vouches for the path (Documents). Neither is a command of the UI.
- **Use cases**: `ListDirectory`, `ReadFile`, `WriteFile`, `WatchRoot`, `CreateFile`, `CreateDirectory`,
  `RenameEntry`, `MoveEntry`, `DuplicateEntry`, `DeleteEntry`, `CopyPath`, `RevealInSystem`.
- **Reveal** (`SystemRevealer`): on Linux the file manager selects the entry over D-Bus
  (`org.freedesktop.FileManager1.ShowItems`), else `xdg-open` opens its folder (`XdgSystemRevealer`); on
  macOS `open -R <path>` selects it in Finder (`FinderSystemRevealer`; what `open` says when it refuses is
  the error's reason); on Windows `explorer.exe /select,"<path>"` selects it in File Explorer
  (`ExplorerSystemRevealer`: `explorer.exe` of the Windows folder, the argument written as it is, the path
  alone in quotes and without `\\?\`, as Explorer reads its own command line; not waited for, as it exits
  1 even when it did what was asked).
- **Delete goes to the system trash** (`trash` crate), never a direct `rm`; asks for confirmation if it is a folder.
  Linux: the freedesktop trash. macOS: `NSFileManager`'s (`trashItemAtURL`), not the crate's default
  (Finder through AppleScript: an Automation permission prompt and Finder's sound); Finder's "Put Back"
  may then be missing (dragging the entry out restores it). Windows: the Recycle Bin (the crate's
  `RecycleItem`, which only recycles: an entry that cannot be recycled, on a share without a Recycle Bin,
  stays where it is and the delete fails). The macOS and Windows trash tests use the account's real one,
  so they run only on CI (`TACK_TEST_REAL_TRASH=1`).
  No operation leaves the tree root: the canonical path is validated, then reads and changes go through
  **open folders** (`FolderHandle`: `openat` from `/` one folder at a time, never through a symlink), so
  a folder another process swaps for a symlink after the check makes the operation fail instead of
  redirecting it. The `trash` crate takes only a path: it gets one through the open folder, and the
  moment between its own canonicalization and its rename is the only one left. On Linux an open
  folder is `O_PATH` and its path is `/proc/self/fd/<fd>`; macOS has neither, so it is opened to read
  (read permission needed too) and its path is where it is when asked (`F_GETPATH`). Windows names
  entries only by path: each folder is opened from the drive's root one at a time, as itself
  (`FILE_FLAG_OPEN_REPARSE_POINT`; a symbolic link or a junction is refused), and it and every folder
  above it stay open without sharing deletion, so none can be renamed, removed or replaced by a link
  while the handle lives and its path keeps leading to it. On Windows a save writes the file in place
  (a replacement would lose the file's own access list, hard links and streams).
- **Save with version control**: `ReadFile` returns the content and its `FileVersion` (hash + mtime);
  `WriteFile` receives the expected version and fails with `FileChangedSinceRead` if the agent modified it in
  between. What an agent wrote is never silently overwritten.
- **Extra port**: `FileOperations` (create/rename/move/duplicate/delete), impl `StdFileOperations`.
- **Events**: `FilesChanged` (debounced), with git decoration (modified / new / ignored).
- **Git colors in the tree** (data from the Changes module's `worktreeFileStatus`, live on `changes-updated`,
  following the context: the selected subagent's worktree, else the session's own folder): green = new or untracked,
  amber = modified (a rename counts as modified), red = conflicted; deleted files have no row (the Changes tab
  lists them); a folder that contains changes gets a small dot in the strongest color inside; ignored entries
  stay dimmed. Colors are theme tokens (`--git-added`, `--git-modified`, `--git-conflicted`, `--git-deleted`,
  light and dark), never hardcoded; each colored row says its status in its tooltip.
- **Only changes** (a button of the tree's toolbar, remembered per project like the hidden and ignored
  toggles, which are disabled meanwhile): the tree shows only the new, modified and conflicted files, with the
  folders that lead to them. Its rows are built from the same status as the colors (`changedRows` over
  `GitDecorations`), not from listings: no folder is loaded, only what is inside the tree's root shows, and
  they follow `changes-updated` and the context. "Changes" means not committed; deleted files have no row, and
  a new empty folder has none either (git does not see it). Folders start expanded; the ones collapsed are kept
  apart (`changesCollapsed`, per context), so the full tree comes back with the folders it had expanded. A
  click opens the file, never its diff. With no row the tree says why: the status is being read, there is none
  (outside git, or git failed: `GitDecorations.state`), or no file changed; a status cut at its 5000 entries
  (`truncated`) says that some are missing.

#### Documents

- **What it does**: keeps, per session, the files its agents made to be read (a screenshot, a report, a
  plan), wherever they are on this machine, and gives read-only access to them outside a project.
- **A document** is told by its extension (`DocumentKind`): `image` (png, jpg, gif, webp), `markdown`,
  `table` (csv, tsv), `text`, and `system`, what only the system's program opens (pdf, office, html, svg,
  zip, video…). Source code and configuration (json, yaml, toml…) are not documents.
- **`Document`**: `path` (absolute, **resolved when it is recorded**), `kind`, `origin: written | named |
  printed` (the strongest one stays, in that order), `first_at`, `last_at`; the view adds `missing`. A
  session has a path once, the most recent first, 200 at most (the oldest goes). A subagent's document is
  its session's.
- **Where they come from** (`ActivityReported`, `FilesChanged`, the terminal):
  - *written*: a Claude `PostToolUse` of `Write`, `Edit`, `MultiEdit` or `NotebookEdit`
    (`ClaudeToolUse::written_file`). What a `Bash` command writes is told by no hook.
  - *named*: the last answer of Claude (`Stop`), of a subagent (`SubagentStop`, but the agent of no type
    that compacts a conversation) or of Codex (`notify`): paths in backticks, as links, quoted, alone on a
    line or in the text, absolute, `~/` or relative to where that agent works (the subagent's worktree, the
    report's `cwd`, the session's active worktree, its `cwd`), when the file is there. The answer is
    untrusted: only its last 256 KiB are read, and 100 paths at most are taken.
  - *written*, for Codex, which does not say what it writes: the documents that change in the folder it
    works in during a turn, or up to 2 s after it. The module holds that folder's watch while the session's
    CLI runs (`HoldRoot`). Not ignored files, links, nor a burst of more than 50 documents (a checkout) or
    of more than 512 changed paths of any kind (`FilesChanged` then names only the root, not the paths).
  - *printed*: a path the user clicked in the session's terminal (`RecordPrintedPath`), any regular file. That it was
    clicked is the UI's word: the backend cannot check it, so whatever can call the UI's commands can give a
    session read access to a file. What bounds it: reading only, and opening only a known kind of document.
- **What gives access is the session**: `ReadDocument`, `OpenDocument` and `RevealDocument` take only a path
  recorded for that session, checked in the backend on every call: still a regular file, still at that very
  path (a link in its place or in one of its folders, a FIFO or a device is refused). There is no way to
  write one. Network paths (`//host/…`, `\\host\…`, `file://host/…`) are refused before the disk is asked,
  `/proc` and `/sys` too.
- **A hover reads less than a click** (`PreviewPrintedImage`, the mouse resting on a printed path): it finds the
  file a click would open, with the same refusals, but the user did not ask for it, so nothing is recorded or
  published and the session gets no access: `ReadDocument` of that path still answers `NotRecorded`. That the
  path was printed is the UI's word here too; what bounds it is that **only a picture comes back**, as a data
  URL: the file must be an `image` by the name it *resolves* to (else it is not opened) and by its first bytes.
  Anything else (missing, no regular file, refused, too large) is `null`, not an error.
- **Opening with the system's program** is only for a file with a document's extension (`DocumentKind`, a list
  of what is allowed: no script, program, installer, shortcut, disk image nor `.docm`-like office file is in it)
  that does not start as a program (`#!`, ELF, PE, Mach-O, `[Desktop Entry]`); anything else is refused
  (`executable`) and can still be read and shown in its folder. The executable bit says nothing (on an NTFS or
  exFAT disk every file has it). Linux: `process::open_with_desktop` (without the
  AppImage's environment); macOS and Windows: the opener plugin's `open_path`. "Show in folder" is the Files
  module's `SystemRevealer`.
- **Until the session is gone**: a closed session in no saved set has none (`ForgetGoneSessions`, on
  `SessionClosed`, `SessionSetsChanged` and at the start). A restored one keeps its id and its documents.
  Only what is known to be gone is dropped (the Session module's `IsSessionGone`): when the sessions, one of
  them or a set could not be read, the documents stay.
- **Use cases**: `ListDocuments`, `ReadDocument`, `RecordPrintedPath`, `PreviewPrintedImage`, `OpenDocument`,
  `RevealDocument`; from events: `RecordReportedDocuments`, `RecordChangedDocuments`, `FollowCodexFolder`,
  `ForgetGoneSessions`.
- **Event**: `DocumentsChanged` → `documents-changed` `{ sessionId, added }`: list them again; `added` are the
  paths that its agents gave and it did not have (a count of new documents), empty for any other change.
- **Limits**: the tree's (`ReadFile`): images up to 32 MiB, text up to 5 MiB; a larger file answers `tooLarge`.

#### Changes (diffs)

- **What it shows**: the files that changed in the session's current directory, in two groups:
  **uncommitted** (working tree vs `HEAD`) and **on the branch** (`HEAD` vs the base, `main` by default,
  with `merge-base`). Each file with its status (A/M/D/R) and `+n −m`.
- **Follows the session** like Files: if the session moves to a worktree, it shows that worktree's changes.
- **`Git` port** (the app's one git port; other modules use it through the contract): list of
  changed files and the content of a file at a revision (`git diff --name-status`,
  `git diff --numstat`, `git show <rev>:<path>`), the worktrees of a repository, the default branch
  (`origin/HEAD`, else `main`, else `master`) and `add_worktree`. Impl `CliGit` (over the `GitCli`
  runner); `wiring::cli_git(timeout, trusted)`, or `restricted_cli_git(timeout)` for modules that only
  ask about folders and branches. Other modules may watch git state with their own
  `wiring::git_state_watcher()`.
- **Git config pins** (`process::GIT_CONFIG_PINS`): the git the app runs for itself always gets
  `core.fsmonitor=false` and `safe.bareRepository=explicit`, so showing a folder neither runs the
  fsmonitor command of its repository nor takes a bare repository committed inside a project for one.
  `GitCli` passes them with `-c`; `gh` and the assistant's CLI, which run git themselves, get them as
  `GIT_CONFIG_COUNT` variables, after any already there. Terminals, agent sessions and runs never do:
  the user's git behaves there as always.
- **What a repository names and may run in a read** (`GitReads`, decided on each read of the `Git` port, so
  a revoked trust holds from the next one):
  - Never, trusted or not: hooks (`core.hooksPath` names nothing; a `diff` may rewrite the index and call
    `post-index-change`), external diff and textconv drivers, the pager.
  - Only in a **trusted folder** (§3.5 Project, Folder trust): the **filter drivers** the repository's own
    config defines (local, worktree and included files; also the Git LFS extensions and config hooks it
    defines), each given back the value of the user's own config or none, so the user's drivers (Git LFS)
    work everywhere; the **fetch of objects** a partial clone lacks, never of a commit nor for what was pushed
    (trusted or not, those reads fetch nothing; `GIT_ALLOW_PROTOCOL` empty, which
    wins over the repository's `protocol.*`), and with it every transport command (upload-pack,
    `core.sshCommand`, credential helpers). Untrusted, a read that needs such an object fails with the
    kind `needsTrust`, which no other failure has (in `list_changes`, `list_worktree_changes`,
    `compare_worktrees`, `file_line_changes` and `read_file_at_revision`; the ticket lookup of Workflows
    goes on without what it could not read), and a submodule counts as changed only when another commit of it is checked out
    (comparing its files runs git on its own config).
  - **Whose trust** (`GitCli::refusal`; the port takes an `OpenedWorktree`: the worktree git runs at and
    the folder of the request): a read is full when the worktree's root is trusted, or the folder opened in
    it, or a folder opened in **another worktree** of the repository that is read in the same answer: the
    overview (a session in a linked worktree lists the main one), and each side of a comparison for the
    other. That last trust does not reach a worktree in a project of its own that is not trusted (a branch
    opened to review). A folder lends its trust to its own repository only: the common git dir at the root
    must be the folder's (`core.worktree` may name a root in another).
  - **The way out of `needsTrust`** is always to trust the folder asked about (in a comparison, the side not
    trusted yet). Where that would not help, because only another worktree's own project withholds the trust
    (`WorktreeNotTrusted`), the overview lists that worktree without its changes instead of failing.
  - In the UI, `needsTrust` (and no other failure) shows why in place of the list or the diff, with the
    offer to trust the project. When a project's trust changes, either way and from anywhere, what shows its
    folders is read again (`reloadAfterTrustChange`: lists, comparison, open diff and its own window, file
    status and gutters); what is shown stays until the answer, so scroll and selection do.
  - Cost: none when the worktree's root is trusted; one `git rev-parse` per read when the trust is another
    folder's; one `git config --list` per status or diff in an untrusted one.
  - `locate`, `worktrees`, `current_branch` and `default_branch` are always restricted and never ask for
    trust, and the Project module's git is `restricted_cli_git`: the trust rules list worktrees with it.
  - `gh` only reads remotes and config: always without hooks and transports. The assistant's CLI gets the
    same restriction, filter drivers included, in an untrusted folder (§3.5 Assistant). `git worktree add` is the
    user's action: the repository's hooks and filters run, trusted or not.
- **Use cases**: `ListSessionChanges`, `ReadFileAtRevision`, `SetBaseBranch`, `ReadWorktreeFileStatus`,
  `ReadFileLineChanges`, `ListPushedChanges`.
- **As pushed** (`listPushedChanges({directory, branch, base, headCommit, withFiles})` → `{root, head, mergeBase, files,
  isOutdated, notPushed, notHere}`): the files of a pull request, from the remote-tracking refs of `origin`
  only: the merge base of `<base>` and `<branch>` vs the last pushed commit of `<branch>`, never the working
  tree nor local commits. `notPushed` / `notHere` count the commits the local branch and the pushed one do not
  share. Nothing is fetched: `isOutdated` says the pushed branch here lacks `headCommit`, the last commit the
  host reports (one pushed since the host was asked is not out of date); `head` / `mergeBase` are `null` when
  the branch or its base is not here. Nothing is fetched in a trusted partial clone either: files whose content
  is not here are listed without line counts, a rename as a deletion and an addition. The other trust rules are
  those of every read. Without `withFiles` (the line in Changes) it answers only how the branch stands, with
  half the git calls. The worktree is followed, so `changes-updated` fires after a push or a fetch; the UI reads
  again only for the reasons that can change the answer (`head`, `refs`, `onDemand`: never for a file being
  written), one read at a time, with one more after it for all the news that came meanwhile.
- **File status** (`worktreeFileStatus({root})` → `{root, entries: [{path, status, staged}], truncated}`):
  every file of the worktree `root` is in that is not clean, from `git status --porcelain=v2 -z
  --untracked-files=all --renames`: `status` is `added | modified | deleted | renamed | untracked | conflicted`
  (unmerged paths are conflicted; a file gone from disk is deleted whatever the index says), `staged` = some of
  it is in the index. Paths are relative to the worktree root the answer names; `.git` is never listed and
  ignored files are left out (the Files module dims them). Capped at 5000 entries, sorted by path, with
  `truncated: true` past that. The worktree asked about is followed like `listChanges` does, so
  `changes-updated` (debounced, from `FilesChanged` and the git state watch) says when to read it again; the UI
  coalesces those announcements per folder (150 ms) before reading.
- **Line changes** (`fileLineChanges({root, path})` → `[{kind, startLine, endLine}]`): a file on disk vs `HEAD`
  (vs nothing before the first commit; staged and unstaged together) from `git diff -U0`, 1-based lines of the
  file as it is now: `added` (no old lines), `modified`, `deleted` (lines removed after `startLine`, 1 when at
  the top). An untracked file is all added; clean, ignored, binary and missing files have none. `path` is
  relative to the worktree root. For the editor gutter.
- **Events**: `ChangesUpdated` (debounced, triggered by `FilesChanged` and by a watch on the worktree's git
  state: `index`, `HEAD`, `refs/`, `packed-refs`), with its `reasons`: `index`, `head`, `refs`, `workingTree`,
  `onDemand` (the user asked, or chose another base).
- **Across sessions / worktrees** (possible and cheap): all the worktrees of a repo share the same
  `.git`, so each session's branches and commits are visible from anywhere, and a worktree's uncommitted
  changes are files in its folder, which the app reads directly. With that:
  - **Project view**: the changes of **all** open sessions, grouped by session.
  - **Compare**: worktree vs `main`, worktree vs another worktree (`git diff <branchA> <branchB>` for what is
    committed; comparison of files on disk for what is uncommitted). A file over the diff viewer's limit
    (2 MiB) on either side is not read: it is listed without line counts, as modified when both have it.
  - **Files at risk**: a file modified by **two or more sessions** at the same time is flagged, because
    it is a merge conflict in the making.
- **Uses in the UI**: the **Changes** tab, the files in the **PRs** tab, and the "View diff" of the conflict
  notice on save.
- **The Changes tab is for its files**: above them, one line each, the context, the views, the pull request
  (below), the review ("Review (N)", who it goes to, Send; its title opens the comments) and the branch with
  its base (a button opens the field to change it).

#### Pull requests

- **What it shows**: next to each session and subagent, the pull request of the branch its active
  worktree is on (CI state and `#N`, never cut on a narrow row, then a mark when its review approved it
  or asked for changes, the only part that gives way); in Changes, one line (CI state, `#N`, a
  copy button, and "2 commits not pushed", "1 commit not in this worktree" or "new commits on GitHub" when
  the branch here and the pushed one differ, else its title) that opens it in the **PRs** tab; there, its
  detail and the list of them all.
- **Its detail** (`PullRequestDetail`): the PRs tab shows the pull request of the context, so selecting
  another session or subagent shows its own; "All pull requests" goes to the list for that selection only
  (`pullsViewStore`), and a context without one shows the list, with a Refresh when its branch has none yet.
  In order: title (opens the browser), copy, state and branches; **Needs you** (failing checks, unresolved
  threads, conflicts, changes requested: `attentionReasons`, the rule the list groups by); **Files, as
  pushed** (`ListPushedChanges`, §3.5 Changes), each opening its diff as in Changes; last, the checks, one
  line with the failing ones always under it (name, duration, link) and the rest when opened. The app has no
  fetch action: when GitHub has commits that are not here the list is titled "as last fetched" and says to
  run `git fetch`, and when the branch or its base is not here it says so instead of listing nothing. The
  files of a removed worktree are read in the project's main one (same repository, same refs).
- **PRs tab**: the pull requests of every session of the context's project (of the worktree it works
  in, §3.5 Session, "Location") and of their listed subagents, one row per (repository, branch) with number, title, state, checks, review, unresolved
  threads, conflicts and who works on it. Grouped by what they ask of the user (`pullRequestGroup`, a
  pure rule of the UI's domain): **Needs you** (open, with failing checks, changes requested, unresolved
  threads or conflicts, a draft too), **Ready to merge** (open, no draft, none of that, checks passed or
  none, review approved or not asked for), **In progress** (the other open ones), **Merged or closed**
  (dimmed). In a group, the highest number first. A click does what the one on the worker's sidebar row
  does (`showSession` / `showSubagent`) and shows its detail; with several on a branch it goes to the session, else a running
  subagent, else an ended one, and the others have a button each. No command of its own: it asks
  `pullRequestFor` once per worktree and follows `pull-request-changed`.
- **Copying the link**: a button next to every link to a pull request (PRs tab, Changes) puts its
  address in the clipboard, only one the app would open (`isWebUrl`), and says so on the button and to
  screen readers; a failure is a toast.
- **Read-only, GitHub only, through `gh`**: the user's own `gh` CLI and login (the app stores no
  token and never merges, comments or pushes). `CodeHost` port, impl `GhCliCodeHost`:
  `gh pr list --head <branch> --state all --json …` (the open PR, else the newest) and, for an open
  one, `gh api graphql` for its unresolved review threads. `gh` is found on the login-shell `PATH`,
  runs in the worktree with no prompts or pager, `GIT_*`/`GH_REPO` cleared, and is killed (whole
  process group) past a timeout. A worktree whose folder is gone is asked about from its repository
  (`GIT_DIR`).
- **What is tracked**: the worktree of each open session (the worktree it works in, else its active
  worktree, else its folder; §3.5 Session, "Location": it stays while the session's hooks report the main
  checkout and after a restart, and goes when the session closes) and
  the active worktree of each listed subagent (`WorkLocations` port over the Session and Agents
  contracts), re-synced on their events: an ended one's is `Finished` (any state but done or failed is
  active) and goes when the user clears it, unless someone else is on that branch. A worktree removed
  meanwhile keeps the branch it was on (a session's too: it keeps the worktree it works in, which is then
  asked about from its repository; after a restart a folder already gone is not looked up, since nothing
  knows its branch any more). Keyed by **(repository, branch)**: worktrees on the same
  branch share one lookup. A detached `HEAD` or the repository's **default branch** is never
  looked up.
- **Refresh cadence** (`PullRequestTracker` rules; a job checks what is due every 2 s): every
  60 s while tracked; ~2 s after a change of the repository's refs or a worktree's `HEAD` (a push,
  a commit; the Changes module's `GitStateWatcher`), at most every 10 s; at once when a worktree
  lands on a branch; on demand (`refresh_pull_request`). A branch only ended subagents were on: once
  ~2 s after the work ended (a pull request is often its last step), then every 5 min, or 60 s while its
  checks run, whatever its repository does (its worktree is not watched: each watch takes a thread and an
  inotify instance), and never again once merged or closed. `pullRequestFor` answers from memory when
  fresher than that.
- **Limits**: one `gh` call per branch at a time (a second asker waits for the first answer), at
  most 4 in flight across the app; after a rate limit nothing is asked for 1 min, doubling up to
  15 min, reset by the next answer.
- **Availability** (never an error): `ok | ghMissing | notAuthenticated | unsupportedRemote` (no
  `gh`, not logged in, no GitHub remote), shown as one hint with the command that fixes it. Other
  failures (network, timeout) keep what was known.
- **Use cases**: `PullRequestFor` (query), `RefreshPullRequest`, `SyncTrackedWorktrees`,
  `RefreshDuePullRequests` (job). **Event**: `PullRequestChanged` → `pull-request-changed`
  `{repo, branch, worktrees, status | null, availability}`, published only on news.

#### Language (LSP)

- **What it does**: starts and manages the language servers and bridges them to the editor.
- **How**: Rust launches each server as a process (stdio) and passes the JSON-RPC messages to the editor through a
  Tauri `Channel`; the editor uses `@codemirror/lsp-client` as if it talked directly to the server.
  A server waits, as a terminal does, while 8 MiB of its messages are unread (room for the largest
  answers: every symbol, every reference). It waits rather than being stopped: stopping would lose its
  index and start it again into the same burst. The bridge's own answers and the exit never wait.
- **One server per (root, language)**: the root is the session's current directory, so each worktree
  gets its own correct analysis (languages served by the same program, e.g. `.ts` and `.tsx`, share it).
  It starts **only when** a file of that language is opened.
- **Its lifetime follows the open documents**: the editor tells the backend which documents it opens and
  closes (explicit commands; the bridge never reads `didOpen`/`didClose`). While a server has open
  documents it never stops for inactivity; when its last one closes it stops after a short grace period
  (default 30 s, configurable), and opening a document within the grace cancels the stop. When the
  webview reloads, the editor opens its documents again; those not reopened within the grace are dropped.
  At most a few servers run at once (default 6; the least recently used stops first), and every server
  is stopped when the app exits (rust-analyzer and tsserver use a fair amount of memory).
- **Bridge**: messages pass through untouched; the bridge only frames them (`Content-Length`) and
  watches the lifecycle (it remembers the `initialize` result so a reconnecting editor gets no second
  handshake, and stops a server with `shutdown` + `exit` before killing its process group).
- **Document URIs** (`features/language/domain/documentUri`): a path's `file://` URI is percent-encoded
  per component (`/a b/c.ts` → `file:///a%20b/c.ts`); on Windows it is written as VS Code writes it, the
  drive lower case with its colon escaped (`C:\a\b.ts` → `file:///c%3A/a/b.ts`), a share as the host. A
  server may answer with another spelling (`file:///C:/a/b.ts`): on Windows the editor rewrites every
  `file://` URI of a server's message to its own before lsp-client reads it (`withEditorFileUris`), since
  lsp-client keys documents by URI; a URI read back gives the backend's path (`C:\a\b.ts`).
- **Documentation is untrusted**: servers copy it from comments in the repository. The client renders it
  through `sanitizeDocumentation` (DOMPurify with an allow-list: text structure, code with its highlighting
  classes, lists, tables, http(s) links), and a click on one of its links opens the browser.
  lsp-client only offers that hook once its parser (`marked`) has run, so `documentationRendering` replaces
  the method hovers, completions and signature help render through: text above `DOCUMENTATION_LIMITS`, or
  that cannot be parsed, is escaped and shown as it was written. The limits are counted like the Markdown
  view's (§5, Markdown limits) but far lower, since `marked` is far slower on the same text: 20,000
  characters, 3,000 with no blank line between them, 10 levels, 2,000 pieces, 40,000 of squared work (200 marks
  in one paragraph) and 100,000 repeated characters. Timed in JavaScriptCore at the largest size let through,
  over 200 constructs, the worst takes 0.2 s; at the Markdown view's limits dozens took over 2 s. Of 133,045
  doc comments of Rust crates and npm packages, 35 are above them. Code is highlighted only in documentation
  up to 2,000 characters (some grammars take 0.3 s for that much broken code). Not covered: the older hover
  form that gives code apart from its text (`{ language, value }`), which lsp-client highlights itself.
- **Untrusted folders** (§3.5 Project, Folder trust): a server that loads or runs code of the workspace
  by default does not start there; `OpenLanguageDocument` answers `untrusted` (before even looking for
  the program) and the document opens without it. The servers that only read start anywhere. The
  catalog marks each server and says why; one nothing is known about, **every command set in Settings**
  included, counts as running workspace code. Those servers stop once their folder is no longer trusted, even
  one that was still starting (`StopUntrustedLanguageServers`): the trust is taken back
  (`ProjectTrustChanged`), an untrusted project is opened inside a trusted one (`ProjectOpened`), or the
  project that vouched for a worktree closes (`ProjectClosed`).
  - **In the editor**: a notice over the file (never a dialog, the file is read and edited as usual) says
    the server is off because it would run code of the folder, with **Trust the project…**; in a folder of
    no project it says to open it as one instead. Dismissing it hides it for the whole project until the
    app restarts or the trust is taken back. The UI opens a document once its folder's trust is known, and again whenever it
    changes, from anywhere: refused documents connect without reopening them, and a revoked one loses its
    server, its diagnostics and its references list. A server that needs no trust goes on undisturbed.
- **Default servers** (detected if installed; if one is missing, the command to install it is offered,
  nothing is installed automatically):

| Language          | Server                         | Needs trust                                                        |
| ----------------- | ------------------------------ | ------------------------------------------------------------------ |
| TypeScript / JS   | `typescript-language-server`   | **Yes**: runs the workspace's own `node_modules/typescript`        |
| Rust              | `rust-analyzer`                | **Yes**: builds and runs `build.rs` and procedural macros          |
| PHP               | `intelephense`                 | No: its own parser; runs neither PHP nor Composer                  |
| Python            | `pyright`                      | **Yes**: runs the Python interpreter, maybe the workspace's venv   |
| SQL               | `sqls`                         | No: configured from the user's folder only; starts no program      |
| JSON / CSS / HTML | `vscode-langservers-extracted` | No: parses with the code it ships with; schemas are data           |
| YAML              | `yaml-language-server`         | No: schemas are data; formats with the prettier it ships with      |
| Bash              | `bash-language-server`         | No: runs `shellcheck` / `shfmt` of the `PATH` on the text, never the script |
| Any other         | the command set in Settings (`phpactor`, `basedpyright`…) | **Yes**: unknown                        |

  The language → command mapping is configurable in Settings.
- **Ports**: `LanguageServerLauncher` (spawn/kill), `LanguageServerLocator` (what is installed).
- **Use cases**: `OpenLanguageDocument` (starts the server if needed), `CloseLanguageDocument`,
  `ConnectLanguageServer` (attaches the editor's `Channel`), `SendToLanguageServer`, `StopLanguageServer`,
  `ListLanguageServers`; internal: `ExpireLanguageDocuments` (webview reload), `StopUnusedLanguageServers`
  (job), `StopUntrustedLanguageServers` (folder no longer trusted), `StopAllLanguageServers` (app exit).

#### Workflows (SDD)

Some teams follow a spec-driven development (SDD) convention in which skills generate artifacts in the
repo, for example `.CHANGELOG/<TICKET>/{PLAN.md,feature.md,tests.md}`, with tasks marked
`- [ ]` / `- [>]` / `- [x]`. Viewing them in an IDE takes many clicks. This module shows them
**next to the session that is producing them**.

- **The app does not know the skills**: it reads a declarative **workflow profile** that says where the
  artifacts are and how to interpret them. The skills change → the profile changes, not the app.
- **Where the profile lives** (decided 2026-12-14: work repos get no new files): resolved in this order —
  1. **Repo file** `.tack/workflow.toml` (our own format, not a standard; versioned with the skills): when
     present it always wins, and Project settings → Artifacts shows it read-only with "Edit file".
     A repository with only the legacy `.aiside/workflow.toml` (from before the rename to Tack IDE) has
     it read and watched the same way; `.tack/` wins when both exist, and nothing is written there.
     The file is read through the Files contract: a regular file inside the root (a link out of it is
     refused, `PathOutsideRoot`) of at most 256 KiB (`TooLarge`). A profile is not created or exported
     through a `.tack` that links out of the root.
  2. **App-stored** (the default): the profile set in Project settings → Artifacts, stored in the app's
     database per project (`workflow_profiles`), never in the repo. A bundled preset, a profile of the
     user's own (edited in a form: artifact list with label, path pattern, kind `doc | tasks` and task markers;
     ticket regex + optional URL; where the feature folders are and how one is picked), or **Off**.
     "Export to repo" writes it to `.tack/workflow.toml` only when asked.
  3. **Detected preset**: with nothing set, the app recognizes the convention and uses its preset, with a
     small "Detected: <preset> · Change" note — **Spec Kit** (`specs/<feature>/{spec,plan,tasks}.md`),
     **Kiro** (`.kiro/specs/<feature>/{requirements,design,tasks}.md`) or **SDD**
     (`.CHANGELOG/<id>/PLAN.md`, ticket from the branch `^[A-Z]+-\d+`), in that order of precedence.
     Detection stays cheap on large trees (a monorepo's `.CHANGELOG` can hold thousands of ticket
     folders): each convention's folder is listed once, without descending, and only
     `<folder>/<file>` of its entries is checked, stopping at the first one found; feature or ticket
     folders are never walked to detect.
  4. **None**: Artifacts offers to set one up.
- **Example profile (SDD)**:

```toml
[workflow]
name = "SDD"

[ticket]
from_branch = '^(?P<id>[A-Z]+-\d+)$'          # the ticket comes from the session's branch
url = "https://tracker.example.com/issue/{id}"  # optional link, there is no integration

[[artifacts]]
id = "plan"
label = "Plan"
path = ".CHANGELOG/{ticket}/PLAN.md"
kind = "tasks"                                  # tasks are parsed
tasks = { pending = "[ ]", in_progress = "[>]", done = "[x]" }

[[artifacts]]
id = "feature"
label = "Feature"
path = ".CHANGELOG/{ticket}/feature.md"
kind = "doc"

[[artifacts]]
id = "tests"
label = "Tests"
path = ".CHANGELOG/{ticket}/tests.md"
kind = "doc"

[[artifacts]]
id = "other"
label = "Other"
glob = ".CHANGELOG/{ticket}/*.md"               # everything else the skills create
kind = "doc"
```

- **Path variables**: `{ticket}`, `{branch}`, `{session_name}`, `{feature}`. They are resolved with the
  session's **current** branch, so when the session moves to its worktree the panel follows that worktree's
  artifacts (same mechanism as Files).
- **Ticket detection** (decided 2026-12-14: a branch `ABC-123-2` must find `.CHANGELOG/ABC-123/`). The
  profile's `from_branch` is only the first guess; the **ticket folders** are where the artifacts put
  `{ticket}` as a whole folder (`.CHANGELOG` for `.CHANGELOG/{ticket}/PLAN.md`). In order, cheapest first:
  1. **The branch**: the rule's ticket, then each ticket-like token anywhere in the branch
     (`[A-Z][A-Z0-9]+-\d+`, any case, not glued to a letter or digit before it: `feature/abc-12-foo` →
     `abc-12`/`ABC-12`, `someone/ABC-1127`, `ABC-123-2` → `ABC-123`), as written and in upper case —
     the first whose ticket folder exists wins. Each is looked up by name (the folders are never
     listed), so it stays cheap on a `.CHANGELOG` with thousands of folders; no git.
  2. **What the branch changed**: the ticket folders holding files the working tree added, modified or
     renamed since it forked from the default branch (merge base with `origin/<default>`, else the
     local one), committed or not (untracked included, deleted left out) — the ones that still exist.
     The most recently modified is the ticket; all of them are the **candidates** (in
     `SessionWorkflowView.ticketCandidates`, latest first), and with two or more the Artifacts header
     offers a **ticket picker** (Auto or one of them), passed back as `ticket`.
  3. **The rule's ticket**, folder or not (a branch `ABC-123` before its plan exists shows the
     missing files); else no ticket.
  A picked `ticket` wins when its folder exists (or it is the rule's ticket); a gone one falls back to
  detection. The panel passes the ticket `resolveSessionWorkflow` answered to its next reads
  (`listArtifacts`, `readTaskLists`, `watchArtifacts`), so only the resolve may ask git; profiles without
  ticket folders (`{branch}`, `{feature}`) never do. `ListWorkflowFeatures` does not work out a ticket.
- **Features** (Spec Kit, Kiro: the folder is a feature name, not a ticket): the profile's
  `[feature] dir = "specs"` holds one folder per feature and `from = "branch" | "latest"` picks one —
  `branch`: the folder named like the branch (or its last `/` segment), else the most recently modified
  folder; `latest`: always the most recent. A picker in the Artifacts header overrides it. Profile
  `version = 2` added `[feature]`; version 1 files are still read.
- **Task markers** are matched tolerantly: in any letter case (Spec Kit writes done tasks as `- [X]`), and a
  `*` right after the marker (Kiro's optional tasks, `- [ ]*`) is not part of the text. Kiro marks a task in
  progress with `- [-]`.
- **Domain**: `WorkflowProfile`, `ArtifactSpec (doc | tasks)`, `TicketRef`, `TaskList` (pure parser of
  checkboxes → `done/total`, current task, blocked), `FeatureRule`, `ProjectWorkflow` (the app-stored
  choice), `workflow_detector` (pure rules in order of precedence; it asks a probe whether a folder of a convention holds one of its files), `ticket_detector` (pure ticket-detection rules: branch tokens, the ticket folders of changed paths, latest first). Ports: `WorkflowProfileSource` (the repo
  file), `ProjectWorkflowRepository` (SQLite), `WorkflowProjects` (the Project contract: a working tree's
  project) and the Files contract (`FileSystem`, the shared `EntryWatcher`) to list, read and follow changes.
- **Reads are bounded** (a repository writes its own profile and files, and the sessions list reads them
  without anyone asking). The limits are in `artifact_limits`; a large but ordinary repository (hundreds of
  plans of hundreds of tasks, several worktrees) stays below all of them.

  | What | Limit | Beyond it |
  | --- | --- | --- |
  | Artifacts in a profile | 64 | `InvalidProfile`, with the number found and the maximum |
  | An artifact's `path` or `glob`; its id, its label | 1,024 characters; 200 each | `InvalidProfile`, the same |
  | One file | 4 MiB | listed without progress |
  | Tasks of one file | 2,000 | the rest only count in the progress (`isCut` on the list) |
  | A task's text; the current task in a progress summary | 2,000 characters; 200 | cut, ending in `…` (`isCut` on the list for a task's text) |
  | One artifact's folder in one working tree | 20,000 files | the answer is cut |
  | One answer: files; bytes of their paths | 20,000; 4 MiB | the answer is cut |
  | One answer: folder entries looked at; bytes read | 200,000; 128 MiB (one file more at most) | the answer is cut |
  | One answer of `ReadTaskLists`: tasks; bytes of their texts | 100,000; 16 MiB | the answer is cut |

  An answer is one listing, one plans index (every worktree) or one `ReadTaskLists`: all its artifacts,
  worktrees and files share one `ListingBudget`, and it says `isCut` when that ran out. In a cut listing the
  files past the text that may be read are still there, without progress, and a `path` artifact always has
  its entry; copies of a plan in other worktrees count once as files. `**` crosses 12 levels of folders;
  deeper ones are out of its reach, which is not reported as a cut. Whether a document exists is checked
  without reading it. What could not be read is one line in the log per answer, with how many and the first.
- **Use cases**: `ResolveSessionWorkflow`, `ListArtifacts`, `ReadPlanProgress` (the sessions' badge: stops
  at the first task list with a progress), `ReadTaskLists` (several files of one place: the workflow is
  worked out once), `ListPlansAcrossWorktrees`
  (index of all the plans in the repo and its worktrees with their progress), `ListWorkflowFeatures`
  (the picker); setup: `GetWorkflowSetup` (source `repo | app | off | detected | none`, the profile, the
  detected preset, the presets), `SaveWorkflowProfile`, `SetWorkflowOff`, `ExportWorkflowToRepo`,
  `PreviewWorkflow` (a profile being edited, against the current branch, unsaved).
- **Events**: `ArtifactsChanged` (the agent updated a document or checked off a task; with no paths, the
  project's setting changed in the app — published for every worktree of the project).
- **The panel never stays loading**: every failure ends in a visible state (the error with Try again, or
  "no profile — Set up…"); a first load that takes over 15 s shows a "taking too long" error with Try
  again (the load keeps going and is shown if it answers). A change (`artifacts-changed`) that arrives
  while the panel is reading does not restart the read: it ends, then everything is read once more.
- **Bundled presets**: "SDD" (the one above), "Spec Kit" and "Kiro"; Tack IDE itself uses the
  SDD standard with the branch as the key (`.CHANGELOG/{branch}/`, in its own repo file).

#### Catalog (skills, commands, agents)

- **What it shows**: every skill, slash command, agent definition and Codex prompt a session can use,
  grouped by source: **Project** (the working tree's `.claude/`: the session's active worktree, so a
  worktree's own copies are shown), **User** (`~/.claude/`, or `$CLAUDE_CONFIG_DIR`), **Plugin `<name>`**
  (enabled Claude Code plugins) and **Codex** (`~/.codex/`, or `$CODEX_HOME`, and the project's `AGENTS.md`).
- **Layouts** (verified on disk, 2026-12-14): Claude folders hold
  `skills/<name>/SKILL.md`, `commands/**/<name>.md` and `agents/**/<name>.md` (folders starting with `.`
  skipped, symlinks followed). Plugins: `~/.claude/plugins/installed_plugins.json`
  (`{version: 2, plugins: {"<plugin>@<marketplace>": [{scope, installPath, projectPath?}]}}`) says where each
  is installed; it is listed when `enabledPlugins` turns it on (user `settings.json`, overridden by the
  project's `.claude/settings.json` and `.claude/settings.local.json`). Codex: `prompts/<name>.md`,
  `skills/<name>/SKILL.md` and its bundled `skills/.system/<name>/SKILL.md`.
- **Links are followed, never in circles**: in each source a real folder is listed once and a real file is one
  definition, under its own path rather than a link's when it has one there (so a command that is a link to
  another command of the same source is not listed apart). At most 2000 definitions per source, and 2000 folders
  looked in for each kind; past either, a warning is logged.
- **Domain**: `Frontmatter` (pure, tolerant YAML subset: plain, quoted, flow and block lists, `|`/`>`
  blocks; every value kept as text; unreadable lines skipped), `CatalogItem` (`kind: skill | command | agent |
  prompt | instructions`, name, qualified name — `plugin:name` for a plugin's, `prompts:name` for a Codex
  prompt —, description from the frontmatter or the first line, source, path, frontmatter, what to type to
  use it: `/name `, `/plugin:name `, `/prompts:name `, `$name ` for a Codex skill, none for agents) and
  `Catalog` (display order and precedence, below).
- **Precedence** (as Claude Code's docs resolve a name; both definitions are listed, the loser marked
  `shadowed_by` the winner): skills and commands share the `/name` namespace and a skill wins over a command
  of the same name; between skills, managed > **user** > project (managed settings are not read yet);
  between agents, CLI-defined > **project** > user > plugin; between commands, the project's wins
  (**unverified**: Claude reports a user/project clash as a conflict). Plugin items are namespaced
  (`plugin:name`) and Codex has its own namespaces, so neither shadows the rest.
- **Ports**: `CatalogSources` (locate, read, read a listing's header, which folders to follow; impl
  `ModuleCatalogSources`, over the Files contract; a listing reads each file's header only),
  `CatalogWatcher` (impl `ModuleCatalogWatcher`, over the Files contract: the shared `EntryWatcher` on
  `~/.claude` {skills, commands, agents, settings.json}, `~/.claude/plugins` {installed_plugins.json},
  `~/.codex` {prompts, skills}, the working tree {AGENTS.md} and its `.claude` {skills, commands, agents,
  settings files}; a folder that appears later is followed from then on).
- **Use cases**: `ListCatalog { root? }`, `ReadCatalogItem { path }` (only files a listing returned; split into
  frontmatter and Markdown body), `WatchCatalog { root? }`, `UnwatchCatalog`, `UnwatchAllCatalogs` (page reload,
  exit). Roots go through the app's allow-list of open projects and sessions.
- **Events**: `CatalogChanged { root? }` (`None`: the user's, a plugin's or Codex's definitions changed); the
  UI gets `catalog-changed-event` and refetches.
- **Using an item**: the UI's `typeIntoSession { sessionId, text }` (Session module) is `SendToSession`
  with `submit: false`: the text is typed into the session's terminal as a bracketed paste, control
  characters dropped, never submitted. It is refused like any message (`InputRefused`, see Reviews,
  "Sending").

#### Reviews

- **What it does**: comment lines of a diff (Changes panel, diff panes) and send the review to the agent
  that made the changes as one message, so it applies them. Works for a session's own work and for a
  subagent's work in another worktree.
- **`ReviewComment`**: `id`, `project_id`, `session_id`, `subagent_id?` (Claude's `agent_id`),
  `worktree_path` (root of the worktree the diff is of), `file` (relative to it), `side: old | new`,
  `start_line..=end_line` (1-based), `snippet` (the commented lines as they were, one per line of the
  range), `body` (trimmed, 1–10000 chars), `state: draft | outdated | sent`, `created_at`, `sent_at?`.
  Saved in SQLite (`review_comments`), so comments survive restarts.
- **Context**: a session's comments on one worktree (its own work, or a subagent's in its worktree);
  the UI lists, edits and sends per context.
- **Rules**: a sent comment is not edited any more (it is what the agent got); deleting is always
  allowed.
- **Re-anchoring**: on `ChangesUpdated` for a worktree, its unsent **new-side** comments follow their
  lines in the file on disk (read through the Changes module's `Git` port): same range if the snippet is
  still there, else the nearest place it appears whole; if it appears nowhere (or the file is gone or not
  text) the comment is `outdated` — still sendable, quoting its original snippet. A file that cannot be
  read leaves its comments as they are. Old-side comments (the base the diff is against) and sent ones
  do not move.
- **Compose** (domain service, pure): one Markdown message, in English (it is for the agent): a header
  saying whose work and which worktree, the optional overall note, then per comment (by file and line)
  `path:line-range` (`(before the change)` for the old side; a line saying so when outdated), the quoted
  lines in a code fence longer than any backtick run in them, and the comment.
  - What the user did not write stays inside its delimiter: file names, the worktree, and a subagent's
    type and description are code spans longer than any backtick run in them, on one line, with line
    breaks, control and invisible characters written as escapes (`\n`, `\u{202e}`). The commented lines
    are quoted as they are, less the control characters the terminal drops (`PastedText`), which are
    dropped before the fence is sized.
  - **Warnings** (`QuotedTextWarnings`, in the preview): the `@path`-like references and the invisible
    characters (bidirectional, zero-width, tags) in the commented lines, the file names and the
    subagent's type and description. A CLI may read an `@path` in a prompt as the user's own; the
    message is not altered for it, the user is told.
- **Bound to the preview**: `SendReview` takes the previewed message (`previewedMessage`) and sends only
  that one. When the review composed at send time reads differently (a comment, its lines, the note or
  the subagent's details changed) it is refused (`PreviewOutdated`) and nothing is sent or marked.
  The Send dialog then fetches the new message, as it does when the comments or who the review is about
  change while it is open, and Send waits until the user says they read it again. The warnings are shown
  under the message; they never block.
- **Addressing**: the message always goes to the **session**. A subagent cannot be written to from
  outside, so a review of a subagent's work goes to its parent session, names the subagent (type and
  description from the Agents module's `FindSessionAgents`; only its id once the app no longer knows
  it, e.g. after a restart) and its worktree, and asks to pass it on if it is still running or to apply
  it otherwise.
- **Sending** (`SendToSession`, Session module): the text is written to the session's terminal as one
  **bracketed paste** (`ESC[200~ … ESC[201~`, control characters dropped so it cannot end the paste
  early), then Enter (`\r`) after a short pause (`SUBMIT_PAUSE`, 120 ms), so a multi-line message
  arrives whole in Claude Code and Codex. Through the Terminal module's `WriteTerminal`. Text with
  nothing left once cleaned writes nothing, not even the Enter. `submit: false` only pastes it.
  - A **working** agent's CLI queues it: the send succeeds and says `queued` (else `delivered`).
  - Refused (`InputRefused` with the reason; nothing is written, nothing is marked sent): the session
    is **starting**, **exited**, **failed**, **interrupted** (nothing runs its CLI) or **waiting** for
    an answer to its own prompt (permission, question, plan approval — the Enter would answer that
    prompt). A closed session is `SessionClosed`.
  - On success every unsent comment of the context is marked `sent` with the same time.
- **Ports**: `ReviewSessions` (project of a session, send; over the Session module), `SubagentDirectory`
  (over the Agents module), `WorktreeFiles` (over the Changes module's `Git`); repository
  `ReviewCommentRepository`, impl `SqliteReviewCommentRepository`.
- **Use cases**: `AddReviewComment`, `UpdateReviewComment`, `DeleteReviewComment`,
  `ListReviewComments`, `PreviewReview` (the message `SendReview` would send, and its warnings), `SendReview`,
  `ReanchorReviewComments` (on `ChangesUpdated`).
- **Events**: `ReviewCommentsChanged { session_id, worktree }`; the UI gets it as
  `review-comments-changed`.

#### Runs

- **What it does**: run the project's program (dev server, binary, `make` target, Compose stack) from
  the app, per worktree, and see its output next to the session that works on it.
- **`RunConfiguration`** (per project): `key`, `name` (1–100 chars), `command` (a shell command,
  `/bin/sh -c`; on Windows `powershell.exe -NoLogo -NoProfile -Command`), `cwd` (relative to the worktree, no `..`), `env` (≤ 100 variables), `port?`
  (`{var, default_port}`), `url_pattern?` (a regex; its first group, else its match, is the URL),
  `origin: user | package | cargo | make | compose`.
  - **Detected** in the context's worktree (`run_detector`, `workspace_detector`, `cargo_detector`, pure): `package.json` scripts (run with
    the package manager its lockfile names; `dev`, `start`, `serve`, `preview`, `watch` first;
    lifecycle scripts and `pre`/`post` hooks skipped; `next`, `react-scripts`, `nuxt` get `PORT`
    3000); in a monorepo, also each workspace package's scripts (the folders `pnpm-workspace.yaml`
    or `package.json` `workspaces` declare, `!` exclusions honored; `apps/*` and `packages/*` when
    only `turbo.json` is there; never in `node_modules`), named
    `<package>: <script>` and run in that package's folder; the binaries of the root Cargo package and of the workspace members (`cargo run -p <pkg>
    --bin <bin>`), Makefile targets (≤ 50; special, pattern and variable targets skipped) and the
    Compose file (`docker compose -f <file> up`). Keys: `package:<script>`, `cargo:<pkg>/<bin>`,
    `make:<target>`, `compose:<file>`; a workspace package's script `package@<dir>:<script>`.
    - **Bounded**: showing a session is enough to detect, on files nobody vouched for. Manifests are
      read inside the worktree only (a link or `..` out of it is not followed), ≤ 1 MiB each, and
      parsed one by one; a package is read once, however its folder is spelled or linked. One
      detection reads ≤ 1,000 packages (Cargo and JavaScript together) and 16 MiB of manifests, and
      lists ≤ 500 scripts or binaries of a manifest and 5,000 in all (Makefile and Compose ones
      apart); each search for packages looks into ≤ 5,000 folders and 500,000 entries. Workspace
      globs: ≤ 1,000, ≤ 256 characters each (the others are ignored), matched without recursion
      (`WorkspaceGlob`) in ≤ 100 million steps a search. Names are checked before anything is built
      with them. A limit that is reached (`DetectionLimit`, counted by `DetectionBudget`) is logged,
      and what was found so far is listed. A worktree asked for while it is being scanned waits for
      that scan (`RunningScans`).
  - **User-defined**: key `user:<uuid>`. Saved in SQLite (`run_configurations`). Saving a detected
    one keeps its key and stands in its place; deleting that saved change brings the detected one
    back (a detected one with nothing saved cannot be deleted).
  - Listed: the detected ones (saved changes in place), then the rest of the saved ones.
- **`Run`** (in memory; not restored on startup): one per (configuration, worktree), several at once
  across projects. `owner` = the session (and the subagent, when it is a subagent's worktree),
  `terminal_id`, `port?`, `url?`, `status: running | stopping | exited(code) | stopped | failed(msg)`,
  `started_at`, `ended_at?`.
  - Runs in a **plain terminal of the owning session** (the Terminal module's `StartTerminal`): its
    output goes to the UI through `attach_run_output` (the last 512 KiB replayed, then live; the
    last view attached gets it, and the process waits for that view only), its input and size through `write_terminal` / `resize_terminal`.
  - **Stop** ends its whole process group (`KillTerminal`: hang-up, then a forced kill) →
    `stopping`, then `stopped` when the terminal exits. An exit by itself is `exited` with its code.
    A process that cannot start leaves the run `failed` (the command succeeds).
  - **Restart** keeps the run (id, port; it waits up to 3 s for the old process to free the port);
    output and exits of the old terminal are ignored. Starting an ended run again restarts it.
  - **Ports**: with a port variable, the default port when it is free, else the next free one up to
    `default + 100`, never one another live run holds; set in that variable.
  - **URL**: the first loopback `http(s)://` URL in its output (colors removed; `0.0.0.0` / `[::]`
    read as `localhost`), or the configuration's pattern's.
  - The app's exit kills every terminal, runs included.
- **Ports**: `RunTerminals` (over the Terminal module), `PortProbe` (`TcpPortProbe`: binds the port
  on IPv4 and IPv6), `RunSourceFiles` (the worktree's files, ≤ 1 MiB each, over the Files contract), `SessionPrompt` (over
  `SendToSession`), `SubagentDirectory` (over the Agents module), `PreviewHost`, `PreviewFiles`;
  repositories `RunConfigurationRepository` (`SqliteRunConfigurationRepository`), `RunRepository`,
  `PreviewRepository` (in memory).
- **Use cases**: `ListRunConfigurations`, `SaveRunConfiguration`, `DeleteRunConfiguration`,
  `ListRuns`, `StartRun`, `StopRun`, `RestartRun`, `StopAllRuns` (optionally one project's),
  `ForgetRun` (an ended one), `AttachRunOutput`, `RecordRunExit` (on `TerminalExited`).
- **Events**: `RunsChanged { runs }` (every run, on every change); the UI gets it as `runs-changed`.

#### Preview

- **What it does**: shows a run's page (or any loopback URL) inside the app, next to the session, and
  turns what the user marks on it into a message for the agent. Part of the Runs module.
- **`Preview`** (in memory): `id`, `worktree?`, `run_id?`, `url`, `bounds` (the DOM rect it covers,
  in the window's logical pixels), `visible`, `picking?`. A run has at most one preview.
- **Host** (`PreviewHost`, implemented in the desktop app by `ChildWebviewPreviewHost`): a **child
  webview** of the main window (Tauri `unstable`), label `preview-<id>`, laid over the rect the UI
  reports (on every resize and layout change). The UI measures its slot in CSS pixels and reports it
  times the interface size (Settings, below), in whole pixels. The page itself is not zoomed. Moves and
  show/hide go out one at a time for each preview: commands run side by side, so an older move could
  otherwise land last.
  - **Isolation**: a profile folder per worktree (`<data>/tack-ide/preview/profiles/…`):
    cookies are not port-scoped, so two worktrees would share logins otherwise. Without a data
    dir, a new private folder in the temp dir, for that run only.
  - **Origins**: `http(s)` on `localhost`, `127.0.0.1` or `[::1]` only, never the app's own dev
    origin (`devUrl`, which Tauri treats as local). Navigation elsewhere is blocked, and its
    response is refused again before it replaces the page, which also covers a URL Tauri cannot
    parse (it allows those without asking the guard; see App webviews below). A new window
    the page opens goes to the system browser (or into the preview when it is a loopback page).
  - **IPC**: the page may call one command, `plugin:preview|pick` (an inlined plugin;
    `capabilities/preview.json`: preview webviews on `localhost` / `127.0.0.1` origins; a page on
    `[::1]` shows but cannot pick). The app's own permissions are
    its webview's (`default.json`: `"webviews": ["main"]`), so a preview gets none of them, and
    its label is refused every app command. While its current URL is one it may not show (a
    navigation under way), its `postMessage` IPC is switched off. The picker's global
    (`__tackPicker`) is frozen: the page cannot replace what the app starts.
  - **Overlays**: a native view is always above the DOM. Every popover (the Resources monitor and the
    work context picker included), menu, dialog, toast or printed image (§5, Documents) over it, or drag
    hides it (`suspend_previews` hides them all and brings the visible ones back). Resizing a side panel only moves the preview (its
    slot reports the new rect). Where the page reaches a window edge whose panel is hidden, it leaves the
    strip of that edge's handle free (§5, Preview geometry).
  - Navigation (URL, back, forward, reload) through `navigate_preview`; URL, title and back/forward
    state come back as `preview-navigated` (WebKitGTK's URI signal fires for `pushState` too).
  - **Keys**: app shortcuts pressed in a preview (`Ctrl+Shift+…`, `Alt+digit`, `Ctrl+Tab`, function
    keys) are taken from the native key events (the page cannot synthesize them) and sent as
    `preview-key-pressed`; the page gets the rest.
  - The app's page (re)loading closes every preview (the UI opens again what it shows).
- **App webviews** (`webview_authority.rs`, `navigation_guards.rs`; every webview of the app, not only
  previews):
  - **Commands** answer the labels the app gives its own UI (`main`, `diff`) and no other, whatever URL
    a request carries: Tauri's own check reads a URL that a page can make change. A new window of the
    app's UI needs its label in that list. There is no app ACL manifest: it would name every command
    twice and refuse nothing more.
  - **Navigation**: `main` and `diff` stay on the bundle's origin of the platform's webview
    (`BundleOrigin`: `tauri://localhost` with WebKit, `http://tauri.localhost` with WebView2 on Windows,
    `https://` there for a window with `useHttpsScheme`, which no window of the app sets) and no other
    platform's (plus `devUrl` in a development build), a preview on its own origins, any other webview
    nowhere. Refused before the request (Tauri's navigation hooks) and before the page is shown (WebKit's
    response decision, Linux). Tauri skips its hooks for a URL Rust cannot parse, so such a URL is
    requested once, never shown (Linux) or shown (macOS, Windows).
  - **CSP** (the bundled UI; the dev server sends none): no form target, `<base>`, plugin content or
    framing, besides scripts from the app only.
- **Picking** (a script injected before the page's own): `element` (hover outlines, a click marks
  it; the click never reaches the page) or `region` (drag a rectangle); Esc cancels. The pick
  (selector, tag, id, classes, rect, text, URL, source location when the dev build exposes one) is
  **untrusted**: accepted only while picking was asked for, size-capped, texts cut to one line,
  never a path or an image. The app captures the marked area natively and publishes
  `preview-picked` with the snapshot's path.
- **Snapshots** (`capture_preview`): the visible view, the full page or a region, taken by WebKit
  itself (device pixels), saved as PNG (0600) under `<data>/tack-ide/preview/snapshots/`. Only files
  there are read back (`read_preview_snapshot`) or sent. Linux only (WebKitGTK's): WKWebView's
  (`takeSnapshot`) and WebView2's (`CapturePreview`) are not reached from safe Rust, so on macOS and
  Windows the host says it takes none (`PreviewHost::takes_snapshots`, `PreviewView.canCapture`):
  Capture and "Capture the whole view" are off with the reason in their tooltip ("not available on this
  system yet"), and a marked element comes without its image.
- **macOS** (WKWebView), besides snapshots: `preview-navigated` comes from Tauri's page-load event
  (a finished load: no title, no `pushState`, back and forward always offered); app shortcuts pressed
  in a preview stay the page's (no native key events); a response is not checked again before it
  replaces the page (WebKitGTK's response decision, `navigation_guards`), so a URL Rust cannot parse
  may be shown, and the IPC is not switched off during a navigation. Commands stay bound to labels
  and `plugin:preview|pick` to the previews' capability.
- **Windows** (WebView2): as on macOS, for the same reason (WebView2's own API needs `unsafe`, which the
  workspace forbids): navigation from the page-load event, no snapshots, no native keys, no response
  guard (Tauri's hooks answer WebView2's `NavigationStarting`, which also fires for each redirect). A
  message's URL there is the document that sent it (WebView2's `Source`), not the view's next one.
- **Send to session** (`send_preview_annotations`): annotations (snapshot path, page, selector, size,
  source, note) composed into one English message (`annotation_composer`, pure) and typed into the
  session's prompt through `SendToSession` **without submitting**, so the user can add to it. A
  subagent's context goes to its parent session, naming the subagent (as Reviews does).
- **Use cases**: `OpenPreview`, `ClosePreview`, `CloseAllPreviews`, `SetPreviewBounds`,
  `SetPreviewVisible`, `SuspendPreviews`, `NavigatePreview`, `StartPreviewPicking`,
  `StopPreviewPicking`, `RecordPreviewPick` (the plugin command), `CapturePreview`,
  `ReadPreviewSnapshot`, `SendPreviewAnnotations`.
- **Events**: `PreviewEvent::{Navigated, Picked, KeyPressed}`; the UI gets `preview-navigated`,
  `preview-picked`, `preview-key-pressed` (the app's webview only).

#### Assistant (code assist in the editor)

- **What it does**: from the editor, the user selects code (or puts the cursor), presses the assist
  shortcut and types an instruction — **Edit** (default: change the selection, or insert at the
  cursor) or **Ask** (an answer in Markdown). Module `crates/assist`.
- **On the user's own CLI, no API key**: Claude Code (`claude -p`) or Codex (`codex exec`), so the
  user's subscription, CLAUDE.md / AGENTS.md, skills and settings apply. The CLI is found on the
  login-shell `PATH` and runs with that environment (like sessions), minus the variables of an
  agent session (`CLAUDECODE`, `TACK_*`…), with `NO_COLOR=1`. **The working directory is the
  file's worktree root** (the root the UI sends: an open project's or a live session's folder).
- **Read-only, never writes**: the result goes back to the editor, which applies it to its buffer
  (undoable, dirty, saved as usual). `AssistEngine` port; adapters (verified on `claude 2.1.346`
  and `codex-cli 0.169.0`):

| Provider | Command (prompt on stdin)                                                                                                                                                                                                                                                         |
| -------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Claude   | `claude -p --output-format stream-json --verbose --include-partial-messages --no-session-persistence --permission-mode dontAsk --tools Read,Grep,Glob[,Skill] --allowedTools <same> --disallowedTools Edit,Write,NotebookEdit,Bash --strict-mcp-config [--safe-mode] [--model M]` |
| Codex    | `codex exec --json --color never --sandbox read-only --skip-git-repo-check --ephemeral --cd <root> [--model M] [-c project_doc_max_bytes=0] -`                                                                                                                                   |

  Claude: only read/search tools exist and are allowed (`dontAsk` denies anything else), no MCP;
  without project context `--safe-mode` drops CLAUDE.md, skills, plugins and hooks (auth and model
  still work), with it `Skill` is allowed too. Codex: commands run in the read-only sandbox;
  without project context AGENTS.md is not read. **Neither is saved as a session**
  (`--no-session-persistence`, `--ephemeral`: no rollout file the Provider module could take for a
  session's).
- **Untrusted folders** (§3.5 Project, Folder trust): the project context is never loaded there,
  whatever Settings say, because it includes the project's settings and hooks: Claude always gets
  `--safe-mode`, Codex `project_doc_max_bytes=0`. Once the folder is trusted, Settings decide again.
  The same answer (`RootTrust`) restricts the git those CLIs run by themselves (Claude asks for the
  status): no filter drivers, hooks nor transports of the repository's (§3.5 Changes,
  `process::restricted_git_variables`), and nothing it names for a `log` or a `diff`: no signature is shown
  (`log.showSignature`), and its `gpg.*program` (which `format.pretty` can also reach), its textconv drivers
  and its `submodule.<name>.ignore` give way to the user's value or git's own default (`cat` for a
  textconv: an empty one is an error, so a binary file shows as text). **A `git diff` fails there on
  purpose** when the repository sets `diff.external` or `diff.<driver>.command` and the user has no value
  of their own: git has no value for "none", and the rest (`status`, `log`, `diff --stat`) works. The
  `ignore` of `.gitmodules` counts too, read from where git reads it (the file, else the index, else the
  last commit; up to 256 KiB and 1000 submodules, never through a link): one git call per request when there is
  none. When the git config or `.gitmodules` cannot be read within bounds, the CLI does not start. In a
  trusted folder that git only gets the config pins.
- **Prompt** (`assist_prompt_composer`, pure domain service): file path, language, the selection with
  its lines (or the cursor's line and column), the code before and after, the `@` mentioned files,
  the previous attempt of a follow-up, the instruction, and a strict answer format — Edit: only the
  code, between two marker lines unique to the request (`<<<TACK-CODE-BEGIN-<nonce>>>>` /
  `…-END-…`), no prose, no fences; Ask: Markdown. Code is fenced with more backticks than it holds.
- **Answer** (`assist_response_parser`, tolerant): the code between the last begin marker followed by
  an end marker, without the marker lines' breaks; a single fenced block inside is unwrapped.
  Missing markers (or an empty Ask answer) are `badOutput`.
- **Mentions**: `@path` files (at most 10, 256 KiB each, text only) are read through the Files
  module's `FileSystem` (`ProjectFiles` port): resolved (`..`, symlinks) and kept inside the root.
- **Process**: its own process group; killed (`SIGKILL` to the group) when cancelled or past the
  timeout, and helpers it leaves behind are killed when it exits (the leader is not reaped before:
  its pid cannot be reused). Every running request is cancelled when the app exits (waiting up to
  2 s) and when the page reloads.
- **Settings → Assistant** (`assistant`, shape 1): provider (`claude` default / `codex`), model per
  provider (`null`: the CLI's default; one word, never starting with `-`; chosen from the same list as a
  new session's, `ModelSelect`), load project context
  (default on; trusted folders only), timeout (120 s, 10–900). The request may override provider and model.
- **Use cases**: `StartAssist` → `{requestId}` (returns at once), `CancelAssist`, `CancelAllAssists`
  (exit, reload). **Event**: `AssistProgressed` → `assist-progress`, by `kind`: `text` (append),
  `tool` (`tool`, `target`: a path relative to the root, a pattern, a command), then `done`
  (`replacement` or `markdown`) or `error` (`cliMissing | notAuthenticated | rateLimited | timeout
  | cancelled | badOutput | failed`, with a message saying what to do). The UI listens before it
  starts a request (an early event may arrive before `startAssist` answers). A CLI that cannot
  start refuses `startAssist` itself (`cliMissing` / `failed`).

#### Resources (CPU and memory per session)

How much CPU and memory each session costs, so a runaway agent (or its MCP servers) is spotted
and the session to close is obvious. Linux: `/proc` (no extra crates; decided 2026-12-14); macOS:
`libproc` (`LibprocProcessStats`, chosen in `wiring`; the process kernel's crate); Windows: `sysinfo`
(`SysinfoProcessStats`, chosen in `wiring`; the process kernel's crate there).

- **Owners** — one row each:
  - each **open session**: its CLI's process (the PTY child: `claude`, `codex`) and its whole tree.
    Its pid comes through the Session module's contract (`ListSessionProcesses`: the session, its
    project's name and the pid of its terminal, from the Terminal module's `FindTerminalProcess`);
  - each **running terminal no session's CLI runs in** (the Terminal module's
    `ListTerminalProcesses`), named after its session when that one is open;
  - **the app itself**: its main process and everything it started that belongs to no row above
    (the webview's processes, language servers, `gh`, the code assistant…).
- **A process tree** = the root and every descendant by parent pid (MCP servers, node workers,
  the tools the agent runs), plus the members of the process session the root leads (every PTY
  child calls `setsid`) that left the tree (a daemonized helper re-parented to init). Trees of
  other roots are cut off, so a pid is counted once; the app's tree is what is left of its own.
- **Measures** (`ProcessStats` port; adapters `ProcFsProcessStats` on Linux, `LibprocProcessStats` on
  macOS, `SysinfoProcessStats` on Windows; the rules are the domain's, `ProcessSnapshot` and `ResourceUsage`):
  - **CPU** as a share of **the whole machine**, 0–100 % everywhere (the button's total, rows, top
    processes, sparklines; decided 2026-12-14: per-core figures like "150 %" confused): the CPU
    time (`utime + stime` of `/proc/<pid>/stat`, in clock ticks) used between two samples over
    the time between them (`/proc/uptime`) times `cpuCount`, never over 100 (a row or total
    adds its processes up, capped too). `cpuCount` is the online CPUs (the `cpuN` lines of
    `/proc/stat`) capped by the ones the app may use (`available_parallelism`: its CPU affinity
    and cgroup quota, read once at start; the app's processes inherit both). A process started
    since the previous sample counts all its CPU time; a pid reused by another process (other
    start time) is a new process; one that died between samples is simply gone. No earlier
    sample (the first one): `null`.
  - **On macOS** (`LibprocProcessStats`): every pid (`proc_listpids`), each with its parent, name, start
    time, CPU time and resident size (`proc_pidinfo(PROC_PIDTASKALLINFO)`) and its session (`getsid`).
    CPU times are Mach absolute time units, converted with the timebase's frequency (`hw.tbfrequency`,
    read once: 24 MHz on Apple Silicon, 1 GHz on Intel); start and CPU times are microseconds and the
    snapshot's clock is the time since 1970 (start times are wall-clock times). `cpuCount` is the
    online CPUs (no cgroups). Another user's process (a `sudo` the agent ran) cannot be measured: it
    keeps its place in the tree (`sysctl(KERN_PROC_PID)`) with no CPU or memory. Zombies are left out.
  - **On Windows** (`SysinfoProcessStats`): every running process (Toolhelp's snapshot; an ended one is
    not listed, even while a handle keeps its pid), each with its parent (only while that one started
    before it: a reused pid is no parent), executable name, start time (whole seconds), CPU time (user +
    kernel, `GetProcessTimes`, in milliseconds) and working set. No process sessions: a tree by parent pid
    is the whole grouping (a process whose parent ended is in no row; on Linux its session keeps it). Times are milliseconds since 1970. `cpuCount` is the CPUs of the app's affinity.
    A process the user may not open (another user's, a protected one) keeps its place with no CPU or
    memory.
  - **In the UI**: a whole percent, one decimal under 10 % (one busy core of 16 is 6.3 %); every
    CPU figure's tooltip says how many cores it is ("1.3 of 16 cores", `cpuPercent / 100 ×
    cpuCount`), and so does the button's label. **High** from 25 % of the machine, **critical**
    from 50 %, the same for a process, a row and the total. A sparkline reaches its top at 25 %
    (or its own peak above that).
  - **Memory**: PSS (`Pss:` of `/proc/<pid>/smaps_rollup`: each shared page split among the
    processes that map it, so shared libraries are not counted once per process), or RSS (`stat`
    field `rss` × page size) for a process whose PSS cannot be read. macOS: the physical footprint
    (`proc_pid_rusage`'s `ri_phys_footprint`, Activity Monitor's Memory), else the resident size.
    Windows: the private bytes (`PrivateUsage`, Task Manager's "Commit size" in Details, read with the
    snapshot): no shared page, so a tree adds up as with PSS. Task Manager's "Memory" column is the
    private *working set*, which no safe API reads; private bytes also count private pages paged out, so
    they read at or above it.
  - **Process count**, and each row's **top 3 processes** (more CPU first, then more memory):
    name (`comm`), pid, CPU, memory. Zombies are left out.
- **Sampling only while someone watches** (`UsageWatch` over the domain's `SamplingSchedule`; a
  job sleeps in between):
  - the **button's total** (`totals`: totals only, no rows or top lists), in the background every
    `general.resourceTotalRefreshSecs` (Settings → General; **30 s** by default, 5–3600 s, **0 =
    off**: no background sampling and no total on the button);
  - the **popover** (`full`), every **2 s** while it is open; it wins over the total, samples at
    once when it opens, and closing it goes back to the total (or to nothing when that is off).
  - A sample that could not measure CPU (nothing to compare with) is followed within 1 s. Nobody
    watching: nothing is sampled and the baseline is dropped (no averages over unwatched time).
- **Use cases**: `WatchResourceUsage {detail: totals|full, intervalMs}` (full 500 ms–1 min, totals
  1 s–1 h; watching a detail again replaces its interval) and `UnwatchResourceUsage {detail}` —
  synchronous Tauri commands, so StrictMode remounts and a quick open/close arrive in order;
  `ResourceUsage {}` (`resourceUsage()`): one full sample now, outside any watch, not moving the
  watchers' baseline; `SampleResourceUsage` (the job's tick). A (re)loaded page unwatches both.
- **View** `ResourceUsageView {detail, sampledAt, cpuCount, rows, totals}` (`cpuPercent`s are of
  the whole machine; `cpuCount` the cores they are a share of); a row
  `{kind: session|terminal|app, sessionId?, terminalId?, name, provider?, projectName?, cpuPercent,
  memoryBytes, processCount, top: [{pid, name, cpuPercent, memoryBytes}]}` (sessions in tab
  order, then terminals, then the app); `totals {cpuPercent, memoryBytes, processCount}` (every
  row added up).
- **Event**: `ResourceUsageSampled` → UI `resource-usage-changed` `{ usage }`.

#### Settings

- UI language (English default, Spanish; follows the OS locale until changed), default shell, font, size, theme, cursor, shortcuts, scrollback, default worktree mode,
  the Resources button's background total refresh (`resourceTotalRefreshSecs`, 30 s, 0 = off).
- **Assistant**: the code assistant's provider, model per provider, project context and timeout
  (see Assistant).
- **Appearance** (theme, interface size, compact panel tabs) is not in the backend: it is a preference of this
  machine in the webview's local storage (`appearanceStore`, one versioned entry; a preference missing from
  it is at its default), which the app's windows share and follow through the `storage` event.
- **Theme**: Dark (the default), Light or System, for the whole app at once: panels, dialogs, panes, editor,
  diffs, Markdown and open terminals. It is the class `dark` on `<html>`; System follows
  `prefers-color-scheme` while the app is open.
  - `followTheme()` (from `main.tsx`, in the main and the diff window) sets the class and keeps it: on a new
    choice, made in either window, and on the system's change. What draws its own colors (xterm, CodeMirror)
    listens to `shared/lib/colorScheme` and is restyled in place, never mounted again.
  - **No flash at startup**: `public/first-paint-theme.js`, a blocking script in `index.html` (a file: the CSP
    allows no inline script), sets the class before the first paint. The window itself exists before its page:
    its background is the theme last shown, which the UI reports (`set_window_theme`) and `window_theme.rs`
    keeps in `window-theme` in the app's data folder. On System that is a guess, wrong for a moment when the
    system changed while the app was closed. The popped-out diff window opens with the background shown.
  - **Contrast**: in Light, text, status colors and code read at 4.5:1 or more on every surface, on a selection
    and on a search match (`appStyles.test.ts`), and so do the terminal's 16 colors, both whites included,
    on the background and selected (`terminalAppearance.test.ts`). Text a program dims itself (SGR 2) is fainter.
  - **Terminal colors** the user set win in both themes. The ones left alone are the shown theme's, unless its
    text does not read (4.5:1) on the background the user set: then text, cursor, selection and the 16 colors are
    the other theme's, by contrast. Likewise the background when only the text was set (`terminalScheme`).
  - **Not ours**: the system's title bar keeps the system's theme (Tauri's `set_theme` is app-wide: it would
    change `prefers-color-scheme`, so System could no longer read it and the previewed page would change
    too); a preview shows the user's page as the system asks for it; Claude Code and Codex color themselves by
    their own theme setting. A terminal does tell a program that asks its background (OSC 11) the color
    it shows, but does not announce a change (mode 2031).
- **Interface size**: the webview's own zoom (`setZoom`), so everything in the window scales, the editor and
  the terminals included; the terminals' font size is a separate setting on top. `auto` (the default) or 80,
  90, 100, 110, 125, 150, 175 or 200 %; a saved size that is none of these reads as 100 %.
  - **Automatic** goes by the logical height of the monitor the window is on (its pixels divided by the
    system's scale factor, so a scaled HiDPI screen counts once): below 1400, 100 %; from 1400, 125 %; from
    2000, 150 %; unknown, 100 %. It is read again when the window moves, is resized, changes scale or gets
    the keyboard back. A chosen size is never changed.
  - Each window applies it before its first render (`followInterfaceSize`, from `main.tsx`) and follows it
    by itself: on Automatic, the popped-out diff on another monitor may have another size. It needs
    `core:webview:allow-set-webview-zoom` (`default.json`, `diff-window.json`).
  - **Sharp terminals**: xterm draws by `devicePixelRatio`, which counts the page zoom in current WebKit
    (checked with WebKitGTK 2.52) and in WebView2. Where the engine leaves the zoom out (older WebKits; a
    Mac's comes with its system), `shared/adapters/webviewZoom` notices it when the zoom shows and makes
    `devicePixelRatio` count it. What it saw is kept for the webview's life (session storage): a reloaded
    page may find the zoom already there. That correction is tested only against a simulated engine.
- The import from the Ghostty config (shipped in M8) was dropped: appearance is set in Settings
  only. Terminal settings it saved are ordinary values and still load.

### 3.6 The architecture gate

`crates/arch-tests` (runs with `cargo test`). Every file is parsed with `syn`: imports (groups,
renames, globs) and paths written in code, types, patterns and attributes are resolved, so comments,
strings and multi-line imports cannot fool it (paths inside macro arguments are not seen). "OS I/O"
below is `std::{process,env,fs,net}`, `std::os::unix::net`, `tokio::{fs,net,process}`, `notify`,
`ignore`, `trash`, `nix`, `rustix` and `windows_sys`.

| Rule                                    | What it forbids                                                              |
| --------------------------------------- | ---------------------------------------------------------------------------- |
| `domain-is-pure`                        | `domain` using `application`, `infrastructure` or `presentation`; `domain` and the `shared` kernel using `sqlx`, `storage`, `process`, `tauri`, `portable_pty` or OS I/O. |
| `application-not-to-infra-or-presentation` | `application` using `infrastructure` or `presentation`.                   |
| `application-uses-ports`                | `application` using OS I/O: it reaches the system through a port implemented in infrastructure. |
| `presentation-not-to-infra`             | `presentation` using `infrastructure` (only `wiring` knows impls).           |
| `storage-only-in-infrastructure`        | `application` or `presentation` using `sqlx` or `storage` (only `infrastructure` and `wiring` reach the database; `domain` is covered by `domain-is-pure`). |
| `process-only-in-infrastructure`        | `application` or `presentation` using the `process` kernel (only `infrastructure` and `wiring` start processes). |
| `every-file-in-a-fixed-sublayer`        | Files outside the sublayers of 3.3. The one exception is a domain file's sibling test file `domain/<sublayer>/<name>/tests.rs`, declared by `<name>.rs` as `#[cfg(test)] mod tests;`. |
| `handlers-do-not-call-handlers`         | A handler using another handler.                                             |
| `event-handlers-only-dispatch`          | An event handler using repositories, services (domain or application), application ports or infrastructure. |
| `cross-module-only-contract`            | Covered by Cargo + visibility (`pub(crate)`); the test checks that `lib.rs` defines nothing public, exposes no module but `wiring`, and re-exports only the contract: events, ports, commands/queries, views (`application::mappers`), the `domain::model`/`domain::types`/`domain::repositories` that their signatures name and `presentation::commands` for the composition root. Of `domain::services` only ports (traits) are contract: a domain service's rule is asked through a query or a port, never re-exported. |
| `tests-only-in-domain`                  | Inline tests (`#[cfg(test)]` or a `cfg` that requires `test`, `#[test]`, `#[tokio::test]`) outside a module's `domain`; other layers are tested from `crates/<module>/tests/`. `#[cfg(any(test, feature = "test-support"))]` compiles doubles, not tests, and is allowed. |
| `repository-ports-in-domain`            | A `*Repository` trait outside `domain/repositories`; a `*Repository` type in infrastructure that implements none of them. |
| `sublayer-naming`                       | A file in a sublayer without its main type (named after the file) or one concept's free functions; in `application/{handlers,commands,queries}` the type is mandatory and a handler's file is `<action>_<name>_handler.rs`; a `*Command`, `*Query` or `*Handler` type outside those three sublayers; a unit struct used only as a namespace (inherent functions, no `self`, no `Self` built, no trait impl); a trait with an `I` prefix. The last two also hold in the `shared` kernel. |
| `module-wiring-only-in-module-adapters` | Another module's `wiring` (its handlers) used anywhere but `wiring.rs` and the `infrastructure/services/module_*.rs` adapters (3.2, Cross-module adapters). |
| `composition-root-only-wires`           | In the composition root: a `*Handler`, `*Command`, `*Query` or `*Repository` type, a layer folder (`domain/`…), or OS I/O, the `process` kernel or `portable_pty` outside its adapter files (`activity.rs`, `instance_lock.rs`, `logging.rs`, `login_environment.rs`, `login_shell_environment.rs`, `preview_host.rs`, `relaunch.rs`, `updater.rs`, `window_theme.rs`; a hard-coded list in the rule). `std::process::ExitCode` is allowed. |

The scan itself fails, as `unreadable-folder`, on a folder it cannot list (`crates/` included) and,
as `unparsable-file`, on a file it cannot read or parse: neither passes as empty.

**What is scanned.** Every `crates/<name>/src/**/*.rs`, classified by crate name, and the composition
root:

| Class            | Crates                          | Rules                                                                 |
| ---------------- | ------------------------------- | --------------------------------------------------------------------- |
| Kernel           | `shared`                        | No layers. The crate part of `domain-is-pure` and the two layer-free parts of `sublayer-naming`; its inline tests are allowed. |
| Storage kernel   | `storage`                       | No layers; infrastructure itself (`sqlx`, `std::fs` by design), exempt from every rule. Domains may not depend on it; `application`/`presentation` may not either (`storage-only-in-infrastructure`). |
| Process kernel   | `process`                       | No layers; infrastructure itself (`std::process`, `nix` by design), exempt from every rule. Domains may not depend on it; `application`/`presentation` may not either (`process-only-in-infrastructure`). |
| Tool             | `arch-tests`                    | Not scanned (it reads files by design).                               |
| Test support     | `test-support`                  | Not scanned; dev-only, never a normal dependency.                     |
| Module           | every other crate               | Every rule.                                                           |
| Composition root | `apps/desktop/src-tauri/src`    | **Scanned**, with `composition-root-only-wires` only: it may hold every module's handlers, but builds and wires them and nothing else. Module internals are out of its reach anyway (`pub(crate)` + `cross-module-only-contract`). |

Each rule has a fixture tree under `crates/arch-tests/fixtures/<rule-name>/` that breaks it (and
`fixtures/clean` for what it must still allow), tested in `tests/fixtures.rs`; `tests/real_tree.rs`
runs every rule on the repository. A second guard, `tests/no_planning_references.rs`, rejects
comments in Rust sources and Cargo manifests that point at the planning history (milestone, task,
scenario or review ids, `.CHANGELOG/` plan folders, scaffolding markers): a comment that needs a
source points at this document. A third, `tests/no_old_names.rs`, reads every file git knows
(tracked, or untracked and not ignored) and fails with `file:line` on the app's old name outside an
allow-list: the upgrade code and its tests, the upgrade note (§6.1), the legacy workflow profile
file and `.CHANGELOG/`.

**The gate** (`pnpm gate` at the repository root; skill `arch-check`), in this order, stopping at the
first failure: `cargo fmt --all --check`, `cargo clippy --workspace --all-targets -- -D warnings`,
`cargo test --workspace` (the architecture tests included), and in the UI `tsc -b`, ESLint
(`--max-warnings 0`) and Vitest (`vitest run`, the UI architecture tests of §5 included).

## 4. Key flows

### 4.1 Create a session

1. UI: `Ctrl+Shift+T`, the **+** on a project header, or its right-click menu (New Claude session / New Codex
   session / New session… / Close project) → dialog (provider, mode and launch options; the project is the
   clicked one, named in the title, or else asked, the active one chosen; no name is asked). Enter.
2. `presentation/commands::create_session(command, onOutput: Channel)` → `CreateSessionHandler`:
   creates the `Session` (Starting), generates a uuid for Claude, saves, emits `SessionCreated`.
3. Through its application port `SessionTerminals` (adapter over the `providers` and `terminals`
   contracts) the session plans the launch and spawns the terminal in the project root (**whatever branch
   is checked out; no worktree**), streaming output to the channel → Running, or Failed with the reason.
   A page that was reloaded takes a running session's output up again with `attach_session_output`
   (its last 256 KiB, then live); until it does, the session runs on and waits for nobody.
4. The UI mounts xterm and **focuses it** (R8). `TerminalExited` → `ChangeSessionStatus(Exited(code))`.
5. First `UserPromptSubmit` hook → Working. If there was no name, one is suggested from the first prompt.

### 4.2 Close the app and restore

1. On close: open sessions stay `open` in SQLite with their `provider_session_id` and order.
   The PTY is killed (SIGHUP) without marking the session as closed by the user.
2. On open: `ListRestorableSessions` → dialog "You had N open sessions" with name, project,
   provider and last activity; checkboxes, **Restore all** by default.
3. `RestoreSession` (one per session, each with its output channel) → for each one, `StartTerminal` with the *resume* `launch_plan`.
   A Claude session the app saw no conversation in, and whose conversation does not exist, gets the *new* one, with the same
   id, name, folder and options: it opens empty instead of failing (§3.5 Provider).

### 4.3 Rename

Double click on the tab or `F2` → inline edit → `RenameSession` → `SessionRenamed`. For Claude,
the name is also passed with `--name` on the next launch (it shows up in `claude --resume`).

## 5. Frontend

```
apps/desktop/ui/
├── src/
│   ├── bindings.ts              # generated by tauri-specta (`pnpm bindings`), never edited
│   ├── index.css                # Tailwind and the theme tokens, light (`:root`) and dark (`.dark`)
│   ├── app/                     # composition root: App, main, i18n/ (catalog aggregation, i18next.d.ts),
│   │                            #   testing/ (setup, appBackend), app-wide tests (integration, styles)
│   ├── shared/                  # knows no feature and no app
│   │   ├── ui/{atoms,molecules,organisms,templates}/   # the design system (Atomic Design)
│   │   ├── lib/                 # pure TS (format, paths, records, the color scheme shown, the CodeMirror theme…)
│   │   ├── hooks/               # generic React hooks (useSubscription, usePointerDrag…)
│   │   ├── state/               # app-wide UI state with no feature: toasts, overlays
│   │   ├── adapters/            # platform without a feature: opener, clipboard, localPreferences, commandError, hostKeyPlatform…
│   │   ├── i18n/                # the i18next engine and the `common` catalog
│   │   ├── shortcuts/           # the shortcut registry (and its key platform), dispatcher and their components
│   │   └── testing/             # generic test harness (below)
│   └── features/<x>/            # one folder per feature (below)
│       ├── domain/              # types (DTO aliases of the bindings), pure rules, ports, *.fixtures.ts
│       ├── adapters/            # the only callers of the bindings and Tauri; *.fake.ts beside each
│       ├── ui/{components,hooks,stores,actions,i18n}/
│       ├── index.ts             # the public entry: what other features and the app may use
│       ├── i18n.ts              # the feature's catalogs, for app/i18n
│       └── testing.ts           # the test entry: fakes, fixtures, what other features' tests drive
├── tests/                       # tests of the source tree itself (architecture, duplicates, ESLint rule)
├── scripts/migrate/             # codemod for UI moves: rewrites imports after a `git mv` (`node scripts/migrate/run.ts <map>.json`)
├── tsconfig.app.json            # src/ without its tests: browser and `vite/client` types only (no Node)
└── tsconfig.node.json           # vite.config.ts, scripts/, tests/ and every src/**/*.test.ts(x): + Node types
```

Features: `agents`, `assist`, `catalog`, `changes`, `documents`, `files`, `inbox`, `language`, `layout` (panel
widths, the pane and dock model, maximize, appearance, theme, interface size), `projects`, `providers`, `pulls`, `resources`,
`reviews`, `runs`, `sessions`, `session-sets`, `session-status`, `settings`, `storage`, `terminals`,
`updates`, `workbench` (the pane grid, pane headers, sidebar session list, palette, dock tab
catalogue, project settings dialog, status bar contents and the active work context) and `workflows`.
They form a DAG; bottom up today: `layout`, `projects`, `providers`, `session-status`, `storage`,
`terminals`, `updates` ← `language` ← `settings`, `files` ← `documents` ← `sessions` ← `session-sets`,
`agents`, `resources`, `catalog`, `assist` ← `workflows`, `inbox`, `runs` ← `changes` ← `pulls`,
`reviews` ← `workbench` ← `app`.

### Frontend architecture

`tests/architecture.test.ts` parses every import of every `.ts`/`.tsx` under `src/` with the TypeScript
compiler API (static imports and re-exports, `import type`, dynamic `import()`, `typeof import()`,
`vi.mock`-family calls) and fails on any violation of these rules (strict: there is no baseline):

| Rule | What it requires |
| ---- | ---------------- |
| R1 | Design-system levels: an atom uses nothing from `shared/ui`; a molecule only atoms; an organism atoms, molecules and organisms; a template all. Design-system code sits in a level folder. |
| R2 | Design-system purity: `shared/ui/**` imports only React, Radix, lucide-react, cva/clsx/tailwind-merge, cmdk, CodeMirror/Lezer, react-markdown/remark/rehype, `@tanstack/react-virtual`, `shared/lib` and `shared/hooks`. No `react-i18next`: text comes through props. |
| R3 | `shared` (its tests and `shared/testing` included) never imports `features/` or `app/`. |
| R4 | Layers inside a feature (production value imports; `import type` may come from anywhere): `domain` → its own domain and `shared/lib`, no React, zustand, Tauri or i18next; `adapters` → domain, adapters, the bindings, `@tauri-apps/*`, `shared/adapters`, `shared/lib`, no React or zustand; `ui` → its domain, adapters and ui, and any `shared/*`. |
| R5 | Value imports of `@/bindings` and `@tauri-apps/*` only in `features/*/adapters/**` and `shared/adapters/**` (tests too may, to mock them). ESLint mirrors this rule (`@typescript-eslint/no-restricted-imports`, checked by `tests/platformImports.lint.test.ts`). |
| R6 | Between features only the public entry `@/features/<x>`. Tests may also use `@/features/<x>/testing` and mock another feature's adapter (`vi.mock("@/features/<x>/adapters/<a>", factory)`); inside that factory `typeof import("<adapter>")` and `import("<adapter>.fake")` count as part of the mock (the mock of an adapter is made from that adapter's fake), any other module it loads is an import. `app/i18n` may import `features/<x>/i18n.ts`. |
| R7 | No cycle between features (strongly connected components over production imports, type and index imports included). |
| R8 | `workbench` and `app` are sinks: no feature imports the workbench, nothing outside `app/` imports `app/`. |
| R9 | `testing.ts`, `*.fake.ts` and `*.fixtures.ts` are imported only by tests and other test support. |
| R10 | `src/` holds only `app/`, `features/`, `shared/`, `bindings.ts` and `index.css`; `shared/` only the folders above; a feature only its three entries, `domain/`, `adapters/` and `ui/{components,hooks,stores,actions,i18n}/`. Every file counts, not only code. |

The same folder also holds `tests/duplicates.test.ts` (no window of 8 normalized production lines shared
by two files; tests, fakes, fixtures, catalogs and generated files are not scanned) and a check that
every feature has `features/<x>/index.ts`. Inside a feature:

- **Adapters** wrap the bindings (`<x>Api.ts`: commands, typed events as `on<Event>(listener)`, the
  `is<X>CommandError` guard). Nothing else calls `commands.*` or Tauri.
- **Stores** (zustand) hold state and `apply` backend events; one `use<Feature>Events()` root hook per
  feature subscribes them through `useSubscription`. **Actions** are the use cases (a backend call plus
  what the UI does with its answer or its error: state, toasts); components and shortcuts call actions.
  A hook may call an adapter for a subscription or a read that feeds one component, but a read with
  its own error policy is an action (`changes`' `readLineChanges` for the gutter).
- **Ports filled at run time** live where their consumers are: a port the domain states is a type in
  `domain/` (no React); a port that serves live UI state to features below its provider sits in
  `ui/stores/` beside the stores it stands for — `projects`' `workContextSource` (the workbench provides
  the work context; `useWorkContext()` is a React hook, so it cannot be domain), like `layout`'s pane
  host (`paneHost`, `openPane`).

**Colors** come from the theme tokens of `index.css`, each with a light and a dark value; a component never
uses a Tailwind palette color (`text-sky-500`) or a literal one (`appStyles.test.ts`). Statuses have
`--warning`, `--success`, `--info`, `--merged` and `--destructive`; the agents' icons `--provider-*`; code
`--code-*` (syntax, selection, search match), shared by the editor, the Markdown view and the light diff
(the dark diff is One Dark). Code that needs a color as a value reads `useColorScheme()` or
`shownColorScheme()`, and an editor `followColorScheme()` (`shared/lib/codemirror/colorScheme`).

**Tests** sit next to their code (`*.test.ts(x)`, Vitest + Testing Library) and test at the feature's
own boundary (a component, a hook, an action, with the other features' fakes); only `app/` renders the
whole `App`. Test helpers:

- `shared/testing/`: the generic harness, which knows no feature (R3): `setup.ts` (jest-dom, every
  store reset after each test), jsdom shims (`fakeResizeObserver`, `codeMirrorDom`, `jsdomTextLayout`),
  `renderApp(Root)`, `settle`, `mockApi`/`apiFake` (an adapter mock built from its real module),
  `fakeEvent`, `paste`, `contrast` (WCAG, for the color tests), `fakeSystemColorScheme`, `resetStores` and `quietBackend` (a `@/bindings` mock for whole-app tests; the
  saved settings come from the caller).
- `features/<x>/testing.ts`: the feature's fakes (`adapters/*.fake.ts`) and fixtures
  (`domain/*.fixtures.ts`), and what other features' tests drive. A fake belongs to the feature whose
  port it fakes: the fake pane grid (`installFakePaneGrid`, `FakePaneGrid`, `arrangeFakePanes`) is
  `layout`'s, for features whose panes open without the workbench. `@/features/settings/testing` loads
  only fakes, fixtures and test helpers (a test checks it): `@/bindings` mocks build their settings
  from it, so it must not load code that imports the bindings.
- `app/testing/`: what needs the features together (`appBackend`, the i18n setup).
- `apps/desktop/ui/tests/`: tests of the source tree, run by Vitest and type-checked with Node types.

**Type-checking** (`tsc -b`): `tsconfig.json` references `tsconfig.app.json` (production code, no Node
types, so `node:*` cannot reach the app) and `tsconfig.node.json` (the Vite config, scripts, the tree
tests and every `*.test.ts(x)`, with the Vitest setup files for the jest-dom matchers).

UI rules:

- **xterm instances are not unmounted** when switching tabs: they are hidden. Switching is instant
  and keeps the scrollback. When a tab is activated: `term.focus()` (§1.1, R8).
- **Shortcuts**: a central registry (`shared/shortcuts`) that feeds menus, tooltips, the `F1` sheet and the
  `Ctrl+Shift+K` palette. xterm lets only those combinations through to the app via `attachCustomKeyEventHandler`;
  `Ctrl+C`, `Ctrl+D`, etc. always go to the terminal.
- **Paths printed as plain text are links** (`terminals/domain/pathLinks`, read when the mouse enters a row): absolute,
  `~/`, relative, Windows and `file://` ones, with their `:line:col`; with spaces only inside quotes or backticks.
  - A name is made of letters of any language (with their accents), digits and `_ . @ + - #`, and brackets in pairs, so
    `(docs/a.md)` and `[x](docs/a.md)` keep theirs out. A link never starts in the middle of a word, nor after a character
    no name has: a path the rule does not understand (`/tmp/a%b.png`) is no link, rather than a link to another file.
  - A path over several rows (8 above and below at most) is one link from any of them. Rows the terminal wrapped are
    joined for sure. Rows the CLI cut are joined by guess: the next piece would not have fitted (Claude Code cuts at the
    full width, Codex after a `/` or a `-`), the next row is indented like a continuation, and the two do not read as
    two paths (a known extension before a whole path, a new root, the same first folder, a list mark).
  - Columns between `│` are read apart; in a table each row has its own link, with the whole path. Columns kept apart by
    spaces only (Codex's tables) are not joined, nor are web addresses, which the web links addon finds row by row.
  - A click opens a file under the session's folder in the editor. Any other one becomes a document of the session as it
    was printed (`RecordPrintedPath`, only ever from a click) and opens as one ("Documents" below), after a question when it
    opens in another program: a link may read `docs/plan.md` and lead to another file. A path that is not
    there gets a short message. The line is not followed yet.
  - The mouse resting on an image's path in a session's terminal shows the image ("Printed images" in "Documents" below).
- **Pasted text is filtered**: `xtermFactory` takes a terminal's `paste` events, whatever starts them (a key,
  the middle button, the webview's menu), before xterm does and sends the text through `cleanPastedText`:
  control characters are dropped (tabs and line breaks stay), by the rules of `PastedText`, so clipboard text
  cannot end the bracketed paste or press keys.
- **Every shortcut is configurable** (Settings → Keyboard): each action has a stable id and a default
  binding in the registry; user overrides are stored in settings (`keybindings`, versioned) and applied on top.
  The editor records a key combination, shows conflicts (same scope) and warns when a global binding breaks
  the rule below (it would steal a key from the terminal); actions can be unbound; reset per action or all;
  import/export as JSON. Menus, tooltips, the palette and the `F1` sheet always show the effective binding.
  No component hardcodes a key: everything goes through the registry.
- **Rule for global shortcuts**: while a terminal has focus, the app may only claim combinations that shells
  and agent CLIs don't use: `Ctrl+Shift+<key>`, `Alt+<digit>`, `Ctrl+Tab`, and function keys — the same
  convention as Linux terminal emulators. Plain `Ctrl+<letter>` belongs to the terminal (readline, Claude
  Code and Codex bind most of them). Plain `Ctrl+<key>` is fine for scoped shortcuts (editor, tree),
  which only apply when the terminal does not have focus.
- **macOS**: the table below is Linux's. On macOS a default's `Ctrl` is `⌘` (a shell never gets a `⌘` key;
  `Ctrl` stays the terminal's, `Ctrl+C` its interrupt) and `Alt+<digit>` is `⌘<digit>` (Option types
  characters on a Mac: `|`, `@`, `#` on a Spanish layout); `Ctrl+Tab` stays (`⌘Tab` is the system's app
  switcher). Three follow the Mac instead: Settings `⌘,`, delete in the tree `⌘⌫` (no Del key), comment on a
  diff line `⌃M` (`⌘M` is Minimize). The global rule there: any `⌘` combination but the menus' and the
  system's (`⌘C`, `⌘V`, `⌘X`, `⌘Z`, `⇧⌘Z`, `⌘A`, `⌘H`, `⌥⌘H`, `⌘M`, `⌘Q`, `⌘Tab`, `⌘Space`), `⌃Tab`
  and function keys. Hints show the Mac's symbols in its order (`⇧⌘T`, `⌃⇥`, `⌘↩`); bindings are still
  stored as text (`Shift+Meta+T`, `Cmd` is read as `Meta`). The platform is decided once, at startup
  (`main.tsx` reads the webview's user agent through `shared/adapters/hostKeyPlatform` and calls the
  registry's `setKeyPlatform`); nothing else asks the system. A key pressed with `⌘` sends no release on
  macOS, so with `⌘` down a press is fresh unless the webview flags it a repeat, and releasing `⌘` forgets
  the keys pressed with it.
- **Paths** (`shared/lib/paths`): every path the UI joins, splits, compares or shows goes through it
  (`joinPath`, `baseName`, `parentOf`, `isInside`, `relativeTo`, `isSamePath`, `pathKey`, `trimmedPath`,
  `renamedPath`), never a `/` of its own. Its style is decided once, at startup, like the keys (`main.tsx`
  reads the webview's user agent through `shared/adapters/hostPathStyle` and calls `setPathStyle`):
  `posix` on Linux and macOS; `windows` on Windows, where a path is rooted at a drive (`C:\`) or a share,
  `\` and `/` separate alike, the paths it builds use `\` (the backend's spelling) and the case never
  matters. Paths relative to a folder (the backend's, `relativeTo`'s) are `/`-separated everywhere. Tests
  start POSIX (`shared/testing/setup.ts`); a test of Windows sets it.
- **macOS menu bar** (`app_menu.rs`, Linux has none): the app menu (About, Services, Hide, Hide Others,
  Show All, Quit `⌘Q`), Edit (Undo, Redo, Cut, Copy, Paste, Select All: without them a WKWebView's `⌘C`,
  `⌘V`, `⌘Z`, `⌘A` do nothing in inputs and editors) and Window (Minimize, Zoom, Full Screen). It replaces
  Tauri's default menu, whose Close Window (`⌘W`) would end every session at a slip; the window's close
  button still closes it. Quit is the app's own item and ends the event loop as closing the window does
  (`RunEvent::Exit`), not AppKit's `terminate:`. The page sees a key before the menu, so the app's
  shortcuts win. The menu's texts are English (macOS's own items are AppKit's).
- **Terminal keys on macOS**: `⌘C` copies the terminal's selection (with nothing selected it goes on to the
  Edit menu), `⌘V` is the Edit menu's Paste (the terminal's paste filter takes it), `⌘A` selects all
  (xterm), `Ctrl+C` is the interrupt. Option is not Meta (`macOptionIsMeta` off, as Terminal's and iTerm's
  default): it types the layout's characters; readline's `Meta` keys need `Esc` then the key.

| Action                   | Shortcut                 |
| ------------------------ | ------------------------ |
| Open project (folder)    | `Ctrl+Shift+O`           |
| New session              | `Ctrl+Shift+T`           |
| Close session            | `Ctrl+Shift+W`           |
| Go to session 1…9        | `Alt+1…9`                |
| Next / previous          | `Ctrl+Tab` / `Ctrl+Shift+Tab` |
| Next waiting             | `Ctrl+Shift+J`           |
| Rename                   | `F2`                     |
| Palette / find session   | `Ctrl+Shift+K`           |
| Show/hide the sidebar (files + sessions) | `Ctrl+Shift+B` |
| Show/hide the side panel (right) | `Ctrl+Shift+H`   |
| Find file by name        | `Ctrl+Shift+P`           |
| Plans index              | `Ctrl+Shift+L`           |
| Session documents (side panel) | `Ctrl+Shift+S`     |
| Previous / next image    | `←` / `→` (a document's pane) |
| Inbox (pending requests) | `Ctrl+Shift+A` (not `Ctrl+Shift+I`: WebKitGTK's inspector under `tauri dev`; in it: `↑↓`, `A` allow, `D` deny, `Enter` go to the session) |
| Save file (editor)       | `Ctrl+S`                 |
| Comment on diff line(s) | `Ctrl+M`; save `Ctrl+Enter`, cancel `Esc` (diff) |
| Code assistant (editor)  | `Ctrl+K`; in it: `Enter` send, `Ctrl+Enter` accept, `Esc` cancel / reject / close |
| Back to the terminal     | `Esc` (from the tree or the editor with no pending changes) |
| Shortcut sheet           | `F1`                     |
| Split right / down       | `Ctrl+Shift+E` / `Ctrl+Shift+D` |
| Focus pane left/right/up/down | `Ctrl+Shift+←/→/↑/↓` |
| Close pane               | `Ctrl+Shift+X`           |
| Maximize / restore the focused pane | `Ctrl+Shift+Enter` (`Esc` also restores when nothing else takes it; never a terminal's `Esc`) |
| Resources (CPU and memory per session) | `Ctrl+Shift+M` (not `Ctrl+Shift+U`: GTK's Unicode input) |
| Run / stop the context's program | `F5` / `Shift+F5` |
| Open the run's preview   | `Ctrl+Shift+R`           |
| Mark an element in the preview | `Ctrl+Shift+G` (also while the page has the keyboard); `Esc` stops picking (preview toolbar) |
| Copy the terminal's selection | `Ctrl+Shift+C` (plain `Ctrl+C` stays the terminal's interrupt); on macOS also `⌘C` |
| Zoom in / Zoom out / Reset zoom (interface size) | none on Linux and Windows (`Ctrl+Shift+-` is a control character of the shell): the palette, or keys set in Settings → Keyboard; macOS `⌘+` (also `⌘=`) / `⌘-` / `⌘0` |

- **Layout** (no tab bar on top):
  - **Left sidebar**, two resizable sections: the **file tree** of the context's root (the active session's own
    folder, or the selected subagent's worktree) on top, and
    the **sessions list** below it — grouped by project (project header with its sessions, a status dot, a
    `[working/waiting]` counter and the "Open folder" action), each session with its subagents nested under
    it. Clicking a session shows it in the center and focuses it; clicking a subagent selects it (see §3.5
    Project, "Subagents in the sidebar"). A row's details (waiting requests, worktree, pull request, subagents,
    plan progress) sit beside its name while the name keeps about 16 characters, else whole on a line below it:
    only the worktree's label is ever cut, never the pull request's number.
  - **Center: a split grid of panes** (dockview). By default one pane shows the active session. Dragging a
    session from the list (or a pane's header) onto an edge of a pane splits it — side by side or stacked —
    and the drop zone is highlighted while dragging; dropping in the middle replaces what the pane shows.
    Panes can be resized, swapped and closed (closing a pane never closes the session). Each pane has a
    slim header (session name, status, provider). Editors, diffs and Markdown also open as panes. The
    arrangement is saved per project and restored.
  - **Maximize**: every pane's header has a Maximize button (also `Ctrl+Shift+Enter`, rebindable, on the
    focused pane): the pane takes the whole center (dockview's maximized group) and both side panels step
    aside (hidden, still mounted, no handle at the window's edges); the same button, the shortcut, or `Esc`
    restores it. `Esc` in the diff or an editor restores first (then, pressed again, goes back to the terminal); elsewhere only
    an `Esc` nothing else took restores — a terminal's `Esc` is always the terminal's. Opening or closing a
    pane, or showing another project, restores too; a saved layout never comes back maximized.
  - **Right panel**, a small dock of the tabs **Changes** | **PRs** | **Subagents** | **Artifacts** | **Documents** | **Skills** (§3.5 Pull requests, Documents, Catalog;
    see "Right panel as a dock" below); status bar at the bottom
    (provider, and the context's branch and path: the session's own while the session is selected, the
    subagent's while one is).
  - **Panel sizes**: the borders between the left sidebar and the center, and between the center and the
    right panel, are drag handles (ARIA window splitters: focusable, `←`/`→` move 16px (`Shift`: 64px),
    `Home`/`End` go to the minimum/maximum, `Enter` hides the panel; double-click restores the default
    width). Defaults: 256px left, 392px right (its six tab names need about 475px, more in Spanish: until then they are icons, Compact tabs on Auto). Each side
    stays between 180px and half the window, and the center keeps at least 320px. The split between files
    and sessions in the sidebar drags the same way (`↑`/`↓`, double-click for the default 40%).
    Each side panel hides with its button in the status bar (left end for the sidebar, right end for the
    right panel), its shortcut (`Ctrl+Shift+B` left, `Ctrl+Shift+H` right, both rebindable), `Enter` on
    its border, or by dragging its border below half the minimum (90px); dragged back in the same gesture
    it returns. A hidden panel takes no width at all and stays mounted (it keeps its state); hiding the one
    that had the keyboard gives it back to the active session's terminal. Its button and its shortcut show
    it again, and so does the **edge handle**: a 6px strip over the center's edge, at the window's edge,
    not seen until the pointer or the keyboard is on it. A click or `Enter` shows the panel at its last
    width (for one hidden by a drag, the width before that drag), and so does the arrow that grows it, which
    keeps the keyboard on the handle for the next ones to resize it; a drag shows it past the same 90px and
    follows the pointer. The handle is the panel's own splitter (value 0, named "Show the sidebar"), one
    element in both states, so a drag that crosses the threshold keeps the pointer it captured. Widths,
    the split and the hidden state are app-level UI preferences in the webview's local storage (like the
    pane layout), restored on startup. What shows is clamped to the window: a smaller window narrows the
    panels, a bigger one gives the chosen widths back. Only the center's size changes: dockview, the
    terminals (debounced fit + PTY resize) and CodeMirror each refit from their own `ResizeObserver`.
  - **Interface size** (§3.5 Settings): a zoom changes how many CSS pixels the window has (1280 px at
    200 % are 640), so every width above keeps working in CSS pixels, the clamps included. What is placed
    in the window from outside the page (the native previews) multiplies by `interfaceScale`. Zoom in and
    Zoom out go one step from the size on screen, Automatic included, and leave a chosen size; Reset gives
    100 %. A centered dialog taller than the window scrolls inside.
  - **The window never scrolls**: `html`, `body` and `#root` hide their overflow (and overscroll), the
    shell fills the window exactly and only the panes and panels inside scroll — a document scrollbar
    would sit on the right edge, over the pane headers' actions.
  - **Pane headers**: the title takes the room the actions leave and truncates; the actions (Run, Maximize,
    Open in a new window, Close…) never shrink, so they stay whole however narrow the pane gets (the
    header is dockview's single full-width tab, allowed to shrink to the pane instead of overflowing
    into dockview's tab dropdown). Paths are cut **in the middle** (`PathText`): the folders between the
    first one and the file name give way first (`apps/…/policy-list.test.ts`), the full path is the
    tooltip and the text screen readers get. The diff's header shows a diff icon and its path ("Diff of
    …" for screen readers); the same cut applies to the file row inside the diff, the folder column of
    Changes rows (name first, never cut), and the paths of All worktrees.
  - Hidden sessions keep their xterm instance mounted off-screen; only visible panes render (WebGL
    contexts are limited: visible terminals use WebGL, hidden ones drop to the DOM renderer).
- **Resources** (§3.5 Resources): there is no top bar, so the button sits at the top of the
  sessions list, in the **Sessions** header next to **+**. It shows the app's total —
  `12% · 1.8 GB` (CPU as a share of the whole machine, 100 % = every core busy; memory) —
  refreshed in the background at Settings → General's interval, or just its icon when that is off;
  amber / red (theme tokens `--usage-high`, `--usage-critical`, light and dark) when the total passes
  a quarter / half of the machine or 4 / 8 GB. A click or `Ctrl+Shift+M` opens a popover (sampled
  every 2 s while open): one row per session (name, project, CPU, memory, processes, a sparkline of
  its CPU since the popover opened), then the terminals no session runs in, then **This app**, and the total; sortable by CPU or
  memory (the app stays last); each row expands to its top 3 processes (name, pid, CPU, memory);
  clicking a session's row (or a terminal's) goes to its session and closes the popover. Every CPU
  figure's tooltip (and the button's label) also says how many cores it is ("1.3 of 16 cores"). CPU is
  amber from 25 % and red from 50 % of the machine, the same for a process, a row and the total; a
  row's memory from 1.5 / 4 GB. A row's CPU sparkline tops out at 25 % (or its own peak above that).
- **Runs and preview** (§3.5 Runs, Preview): each session pane's header has a **Run** control (the
  context's configurations, Run `F5`, Stop `Shift+F5`, "Edit configurations…" → Project settings → Run).
  A run's output opens as a pane (Start / Stop / Restart, port, URL, Open preview); its page opens as a
  **Preview** pane (`Ctrl+Shift+R`: address, back / forward / reload, width presets, **Element**
  `Ctrl+Shift+G`, **Capture**, **Annotations** sent to the session). The native view hides while any
  menu, dialog, popover (the Resources one included), toast over it or drag is open, and its slot says
  so. A **Running** section in the sidebar lists the runs (stop, restart, start again, remove, stop all)
  and a dot marks the sessions and subagents that have one running.
  - **Run output to the agent**: a run's terminal selects and copies like any terminal (`Ctrl+Shift+C`,
    and a right-click menu: Copy, Copy all, Select all, Send to the session). **Send to <session>**
    (pane header, that menu) types into the run's session prompt — never submitted, the same
    `typeIntoSession` path as the other sends (`inputRefused` → a toast saying why), the session's
    terminal then has the keyboard — the selection, or else the output of the run's current
    process (from its last start; the UI reads it from the run's xterm buffer, so colors are gone),
    the last 200 lines / 16 KB of it. The message (UI language) names the run, its subagent's
    worktree when it is one's, its command and folder (from its configuration as listed now) and, after
    a non-zero exit, the exit code and "find the cause and fix it", then the text in a fenced block.
    A non-zero exit shows a banner in the run pane ("Exited with code N — Send the error to
    <session>", one click; hideable per exit), and the Running row gets a Send button and the same
    entry in its right-click menu. A run whose session is closed asks which session of its project
    gets it. A toast says where it went.
  - **Preview geometry**: the annotations open **below** the page (a resizable area — splitter with
    `↑`/`↓`, `Shift` for bigger steps, double-click for the default 240 px — that its header's
    chevron or the Annotations button collapses), never beside it, so a device width stays exact.
    A device width is in the window's pixels at any interface size (the page is not zoomed): its slot is
    that many pixels divided by the interface scale.
    While a device width (Mobile / Tablet / Desktop) is set, the preview pane's dockview group gets a
    minimum size — the device width plus the pane's chrome, and the toolbar (120 px) plus a 240 px page plus
    the open annotations — so the sash stops there; capped to what the grid can spare beside a
    neighbour (120 px), and back to dockview's 100 px with Fill (with annotations open, Fill keeps a
    120 px page above them). The side panels keep their own widths. The native view's bounds are
    always clamped to the pane's page area and the grid (also sent when a sash moves the page
    area). Where the page area reaches a window edge whose side panel is hidden, it is padded by the edge
    handle's strip (`edgeInsets`, CSS pixels), which a native view would cover, and a device width's
    minimum counts that room; no strip while a pane is maximized. When the window leaves the page narrower
    than its device width, a hint above the page says so (the page lays out at the narrower width: no zoom).
- **Per-session context**: each session remembers its root, expanded folders, open files and the
  active one. Switching tabs restores that context instantly; there is no "open project". The context only
  moves on a click (a session or subagent row, the palette) or the session's own main agent moving; the
  header selector is a label while the context is a linked worktree and a pin-with-"Back to <session>"
  picker only from the main checkout (§3.5 Project, "Context").
- **Editor gutter**: lines that differ from `HEAD` (`fileLineChanges`) are marked: a green bar on added
  lines, an amber bar on modified ones, a red triangle where lines were deleted (theme tokens, light and
  dark). The marks follow local edits and are read again on save, on an outside change and on
  `changes-updated`; a file the worktree status lists as clean is not asked about. Clicking a mark opens the
  file's uncommitted diff (as from the Changes tab).
- **Editor**: `Ctrl+S` saves; a dot on the file tab if there are unsaved changes. If the file
  changes on disk (the agent touched it): no local changes → it reloads on its own; with local changes →
  a banner "The agent modified this file" with **View diff / Reload / Overwrite**.
- **Code assistant** (`Ctrl+K` in the editor, see §3.5 Assistant): an inline widget under the selection
  (or the cursor's line) with the instruction, **Edit** / **Ask**, the provider for this request and `@path`
  completion from the project; while it runs, what the agent reads and **Cancel** (`Esc`). An Edit shows
  the selection's lines as removed and the proposed code under them (or the block to insert at the
  cursor), **Accept** (`Ctrl+Enter`, one undoable change in the buffer, unsaved until `Ctrl+S`) /
  **Reject** (`Esc`) / a follow-up; an Ask shows the Markdown answer with **Insert at cursor** /
  **Replace selection** on each code block. Errors say what to do (install the CLI, log in, wait).
- **Tree colors**: git status per file and a dot on folders with changes (see §3.5 Files).
- **Tree**: context menu (right click) and shortcuts: `F2` rename, `Del` delete, `Ctrl+N` new
  file, `Ctrl+Shift+N` new folder, `Ctrl+D` duplicate; drag & drop to move. Tree shortcuts
  only apply when the focus is on the tree (`F2` on a tab still renames the session).
- **Markdown**: `.md` files open **rendered** by default, with a `Ctrl+Shift+V` toggle to the source
  (CodeMirror). Images and relative links are resolved against the file's folder; a link to
  another `.md` opens it in the same viewer; external links go to the browser.
- **Markdown limits** (`shared/lib/markdownLimits`): the Markdown libraries run on the window's only thread,
  recurse once or more per nesting level, and for several constructs (quotes, lists, emphasis, brackets,
  short table rows, unclosed comments) take time that grows with a square. One pass over the text, linear and
  without parsing, counts what they would do; above a limit the parser is never called and the whole text shows
  as it was written (`PlainText`, which lays out only what is near the view), under a one-line notice. The
  limits: 300,000 characters; 40 levels of quotes and lists (two columns of indentation count as one); 25,000
  pieces (lines, items, cells, marks); 80,000 characters with no blank line between them (several such blocks
  add up by their squares); 4,000,000 of squared work (2,000 marks in one paragraph); 50,000,000 characters
  repeated from link definitions. They were set by timing each construct in JavaScriptCore at the largest size
  let through: under a second in the worst case, where 10 KB of quotes used to hold the window for seconds and
  empty it. Of 4,794 real `.md` files measured, only the two longer than 300,000 characters are above them
  (the deepest had 17 levels, the one with most pieces 23,156). A code block over 50,000 characters is not
  highlighted.
- **One-line Markdown** (task labels): the parser's block constructs are off (`remarkInlineOnly`), so a label
  never builds a quote, list or heading and their marks stay as written. A label over 1,000 characters, or
  with more than 80 emphasis marks, brackets and backticks, shows as plain text with "(plain text)" after it:
  a list draws 500 at once.
- **Render errors**: an error thrown while drawing stays in the smallest part around it, at three levels.
  The **Markdown** components show the text as plain text. Each **part of the window** (`PartBoundary` and
  `DialogBoundary`, from `features/layout`) says it could not be shown, with **Try again**: every right-panel
  tab, pane and dialog body, the two halves of the sidebar, the status bar, the notices above the app, the
  code assistant and the diff. A pane's header that fails still maximizes and closes it. Around **everything a
  window shows** (`AppBoundary`, in the main and the diff window): **Try again** and, in the main one,
  **Start with the default side panel**, which forgets the arrangement saved for the project; the right
  panel's own boundary offers it too, for an arrangement the dock cannot draw. A boundary
  draws its part again by itself when what it shows changes (`resetKeys`); the hooks that follow the backend
  sit outside it, so that still arrives. A new pane kind or tab gets its boundary from the workbench; a new
  dialog wraps its body in `DialogBoundary`, which `tests/architecture.test.ts` checks in every feature's
  `DialogContent` and `CommandDialog`.
  - **Terminals** lose nothing: the xterm instances live outside React (`terminalPool`), so even when the
    whole window fails they come back with their screen.
  - **Inbox**: a request that cannot be drawn says so in its place and goes to its session; the others can be
    answered. The keys that answer (`A`, `D`) act only on a request drawn at that moment (`drawnRequests`: each
    item signs in while it is in the window), whichever boundary took it away; one scrolled out of the list is
    brought back by the press, and the next one answers it.
  - The log (`renderErrorLog`, the React root's options) gets the kind of error, its call sites and the
    components, never the message, which may quote the text.
- **Right panel as a dock**: its six tabs sit in groups stacked top to bottom (default: one group with
  the six, on Changes; a layout saved before a tab existed gets it last in its last group). A tab may carry a
  badge after its name or icon (`RightPanelTab.badge`), part of its accessible name. A tab drags (pointer, not HTML5 drag and drop) along its strip to reorder, onto
  another group's strip to move there, or onto the top or bottom band of a group to split it into a new
  group above or below; the drop target is highlighted and native previews hide while dragging (`Esc`
  cancels). Each tab's menu (right click, `Shift+F10` or the menu key) does the same from the keyboard:
  Move left / right, Move to the group above / below, Split into a new group below, Reset the side panel
  layout. Strips are ARIA tablists (arrows move between tabs). The border between two groups is an ARIA
  window splitter (`↑`/`↓`, `Shift` for bigger steps, double-click for equal heights); a group keeps at
  least 12 % of the height and a group left empty goes. Every group shows its own tab at the same time
  and all follow the same context (they read the shared stores): selecting a subagent updates Changes
  in one group and Artifacts in another at once. A tab is in exactly one group, so each panel is mounted
  once and watches / fetches once. The layout (groups, order, heights, the tab in front of each) is
  saved per project (local storage, keyed by its root like the pane layout) and restored on project
  switch and at startup; on a switch the tabs that were in front stay in front. The W11 width, resize
  and hide behaviour applies to the whole panel. The tab in front of each group is marked with an
  accent underline and a tinted background (theme tokens `--tab-indicator`, `--tab-active`), names and
  icons alike. Each group grows by its share of the groups' sizes (as a percentage, so the groups fill
  the panel whatever the stored sizes add up to); a group clips at its border and its shown tab scrolls
  inside, so dragging a border resizes both scroll areas.
- **Side panel readability**: each section heading is a strip tinted with its kind's color and an accent
  bar (`SectionHeading`, theme tokens `--section-<tone>`, light and dark; the text keeps the foreground
  color, AA): Uncommitted / On disk amber, On the branch / Committed blue, Checks violet, At risk rose,
  Tasks green, Documents teal, Skills' sources Project blue, User green, Plugin violet, Codex teal. List
  rows are striped (`data-zebra` on the list, `--row-alt`) under a stronger hover: Changes' files,
  checks, tasks, documents (the workflow's and the session's), subagents, skills.
- **Compact tabs** (Settings → Appearance, "Compact panel tabs": Off / On / Auto, default Auto; a UI
  preference of this machine in local storage): the dock's tabs show their icon only, the name staying
  the tooltip and the accessible label. Auto turns a group compact when its names, measured at their
  natural width, do not fit it (a narrower panel or a longer translation switches it). The same setting
  shortens Changes' "This worktree | All worktrees | Compare" to "This | All | Compare" (full names as
  labels and tooltips).
- **Diff pane**: its header (besides Split / Unified and the hunk arrows) has **Wrap** (long lines
  wrap, both sides; remembered on this machine), and the pane's header has Maximize and **Open in a new
  window**. Popping out opens a second webview window of the app (label `diff`, `#diff-window`,
  capability `diff-window.json`) that shows only the diff: the main window sends it what to show (the
  open diff, its layout, and the active session with its selected subagent for review comments) and,
  while it is open, every diff opened in the main window goes there instead of to a pane. It reloads
  on `changes-updated` and takes review comments like the pane (`review-comments-changed` reaches both
  windows). It shows at the interface size and follows a change made in the main window. Closing the window closes the diff; it closes with the main window. Previews (child webviews
  of the main window) are not affected. Dockview's own popout groups are not used (they rely on
  `window.open`, which a Tauri webview does not turn into an app window).
- **Changes, Subagents, Artifacts, Skills**: Changes lists the modified files
  (uncommitted / on the branch) and selecting one opens the diff in the editor area, side by side
  or unified (toggle), with navigation between changes (`F7` / `Shift+F7`). Artifacts (if the project has an
  active profile) shows: a header with the ticket (and its link), a `done/total` progress bar with the current
  task, the task list (each label, and the current task, rendered as inline Markdown: bold, italic,
  `code`, links that open in the browser), and the profile's documents rendered with the Markdown viewer. It
  updates live when the agent writes. A mini `3/8` indicator appears next to the session in the sessions list
  (`ReadPlanProgress`). Both read one thing at a time: a change that arrives during a read waits for it to end,
  then there is one more. The panel asks for all its task lists in one call and keeps the last answer; what
  other places showed is kept too, up to 100,000 files and tasks together.
- **Documents** (`features/documents`; §3.5 Documents): the files the active session gave the user to read, the most
  recent first, wherever they are. It follows the session, not its selected subagent. A row has a thumbnail (an image)
  or its type's icon, the name, the folder (relative to the session's folder, or `~/…`; the whole path in its tooltip) and
  when. The list is read again each time the tab is shown: a file that is gone says so and opens nothing.
  - **Thumbnails** are read for the rows in view, two at a time, and shrunk to 128×96 at once (`shrinkImage`): the whole
    picture is not kept. The rows in view and the last 60 stay (`thumbnailsStore`). One that could not be read is read again
    when its row comes back into view, except one too large.
  - **Printed images** (`PrintedImagePreview`, mounted by the session's pane): when the mouse rests 300 ms on the path of an image,
    told by its extension, the image floats beside it (`PreviewPrintedImage`, §3.5), without a click: at most 480×320, never
    larger than it is, below the mouse or above it, inside the window. It is the file a click opens: one under the session's folder is
    asked for by its whole path. One is read at a time (a read is waited for 10 s at most), for the last path only, and just a
    copy of twice that box is kept while it shows. With nothing to show it says nothing: the click says what is wrong.
    - It is drawn in the body, under the dialogs, and takes neither the mouse nor the focus. Leaving the path, a key, a
      button, the wheel, the window losing the focus or changing its size, or the terminal hidden take it away; those events are
      only watched, and still reach the terminal. After a key, a button or the wheel it comes back once the mouse moves on a
      path, not from a redraw.
    - The terminal says which path the mouse is on (`terminal-file-hover`, `terminal-file-leave`). xterm says a leave and at
      once a hover when it draws those rows again, which a working CLI makes it do many times a second: a leave waits 50 ms,
      so the image stays, is not read again, and the 300 ms do not start over.
  - **No picture over 50 megapixels is drawn** (`shared/lib/imageSize`), here or in the editor's image view: a file of 100 KB may
    say it is 30000×30000 and take gigabytes once decoded. The size is read from the file's first bytes (PNG, JPEG, GIF,
    WebP) before anything decodes it; one that does not say its size is not drawn either.
  - **New ones**: `added` of `documents-changed` is counted per session while its documents are not in front (another tab, the
    panel hidden, a maximized pane), on the tab and in its accessible name ("Documents, 2 new"). Showing them clears it.
  - **Opening one**: `system` goes to the system's program; an image to the session's document pane, inside the project
    too, so the arrows go through all of them; anything else under the session's folder to the editor (`openFile`), else to
    that pane. There is one pane per session (`document:<session>`, a document's placement, always reusable), which
    changes what it shows in place. Like the other kinds it is not restored after a restart.
  - **A link asks before another program opens its file** (`OpenWithSystemDialog`, with the real path and its hidden characters
    drawn): one clicked in the terminal or in an outside Markdown. A click in the list does not ask, nor does what the app
    shows itself.
  - **The pane** is read only and uses the files' viewers: `MarkdownContent`, `CsvTable`, `CodeView`, and the design
    system's `ImageStage` (fitted; a click or the button shows its real size). `←`/`→` and two buttons go to the previous and next image
    of the list, with the position ("3 of 12"), and stop at the ends. "Open with the system" is there for the
    extensions of a document only, as the backend opens no others (`domain/systemDocuments`; a test compares it with
    `DocumentKind`); it is what is offered for a file too large or not text, also in the editor when that file is a document (`EditorSlots.UnshownAction`).
  - **An outside Markdown is not trusted to reach files**: a link opens only what the session already has, one of its
    documents or a file in its folder; its images are not loaded, as in any Markdown.
  - **Keys**: `Ctrl+Shift+S` (and the palette) shows the tab and focuses it; the list is one `Tab` stop with `↑` `↓` `Home`
    `End`, its menu (right click, `Shift+F10`, the row's button) has Open with the system, Show in folder and Copy path; `Esc`
    goes back to the terminal from the list and the pane.
- **What was left out is said** (§3.5 Workflows, "Reads are bounded"), in the panel, the plans index and the preview
  in Project settings: that files or plans are missing, how many tasks a list is missing, how many task lists
  were left out. A file that could not be read says so in its place, and a cut answer with nothing in it does
  not say there is nothing. A shortened text only ends in `…`. The plans index is not told which plans could
  not be read (they are only in the log).
- **Long lists are drawn in parts**: the first 500 tasks of a list, documents, plans or previewed files, and the
  first task lists that make 1,000 rows together, each with "Show more". Choosing a plan opens at most 50
  documents, and a toast says when there are more.
- **Plans index** (`Ctrl+Shift+L`): all the plans in the repo and its worktrees with their progress; selecting one
  jumps to the session working on it (or opens its documents if there is no session).
- **Icons**: a `FileIcon` component that resolves by exact name → extension → generic, over the
  bundled SVG set. Fixed: it does not change with the theme.
- **Waiting** sessions are highlighted and sorted first in the palette; a system notification
  when a background session goes to Waiting, or one of its subagents asks for something (§3.5 Inbox).

## 6. Persistence (SQLite)

File at `~/.local/share/tack-ide/state.db` (moved from the old name on upgrade: §6.1). Tables (each owned by one module; ids are UUID
text, timestamps milliseconds since the Unix epoch, paths UTF-8 text — a path that is not UTF-8 is
refused rather than stored as another one; no `CHECK` on enum-like text columns, so a new value never
needs a table rebuild):

- `projects(id, path, name, is_open, created_at, last_opened_at, worktree_mode, worktree_name_template, trusted)`
  — `worktree_mode` is `off | create | ask` (older rows: `off`), the template defaults to `{session}`;
  `trusted` is 0/1 (0 for a new project; rows older than the column: 1)
- `sessions(id, project_id, provider, name, cwd, provider_session_id, status, exit_code, failure_message, tab_order, created_at, last_active_at, closed_at, launch_options, work_worktree, conversation_seen)`
  — `project_id` is a foreign key (cascade on delete), indexed; `work_worktree` is the folder of the worktree
  the session works in (NULL: none, closed, or a row older than the column); `conversation_seen` is 0/1, about
  `provider_session_id` (0 for rows older than the column)
- `settings(key, value_json, schema_version)` — one JSON value per key (§6.1)
- `workflow_profiles(project_id, mode, preset, profile_toml)` — the workflow set per project in the app
  (`mode`: `preset | custom | off`)
- `review_comments(id, project_id, session_id, subagent_id, worktree_path, file, side, start_line, end_line, snippet, body, state, created_at, sent_at)`
  — `project_id` and `session_id` are foreign keys (cascade on delete); indexed by `(session_id, worktree_path)` and `(worktree_path, state)`
- `session_documents(project_id, session_id, path, kind, origin, first_at, last_at)` — primary key
  `(session_id, path)`; `project_id` and `session_id` are foreign keys (cascade on delete); a session's rows are
  written together, the oldest first (`rowid` is their order); a row of an unknown `kind` or `origin` is skipped
- `run_configurations(project_id, key, name, command, cwd, env_json, port_var, default_port, url_pattern, origin)`
  — primary key `(project_id, key)`; `project_id` is a foreign key (cascade on delete); `env_json` is a JSON array of `[name, value]` pairs
- `session_sets(id, project_id, kind, name, entries, layout, created_at, updated_at)` — `project_id` is a foreign
  key (cascade on delete), indexed; `entries` is JSON `{"schema_version": 1, "entries": [{name, provider,
  launch_options, cwd, worktree, conversation_id, conversation_seen, layout_slot, session_id}]}`; `layout` is the UI's opaque
  JSON

**Private to the user**: the app's data folder (`~/.local/share/tack-ide`) is `0700` and its files
`0600` — the database with its WAL, the backups, the logs, the instance lock, the cached login
environment and the previews' snapshots — whatever the umask (`crates/storage/src/private_files.rs`).
They are created so, and at each start, before anything writes there, what an older build left open is
closed (`make_app_data_private`; links inside the folder are not followed). Without a data dir
nothing is kept in a shared folder instead: no database, log or cached environment. Windows has no
modes: what the app creates there inherits the access list of the user's own data folder.

**Stored session formats** (the Session module's `infrastructure/mappers`; they belong to its
storage, so a change of a UI view never changes what was saved):

- `sessions.status`: `starting | running | working | waiting | idle | exited | failed | interrupted`.
  The reason of a wait is not saved. Read back, a session whose CLI was live (`running`, `working`,
  `waiting`, `idle`) comes back `Interrupted` (restorable), and an unknown value (written by a newer
  app) is read as `interrupted` with a warning.
- `sessions.exit_code`: set with `exited` (missing: read as 1).
- `sessions.failure_message`: set with `failed`, the launch failure as JSON:
  `{"kind":"cwdMissing","path":"/gone"}`, `{"kind":"providerNotInstalled","provider":"codex"}` or
  `{"kind":"spawnFailed","reason":"…"}`. Older builds wrote an English message: read as
  `spawnFailed` with that text.
- `sessions.launch_options` (and each set entry's `launch_options`): a versioned record,
  `{"version":1,"provider":"claude","permissionMode":"plan","model":null,"effort":"high","extraArgs":[]}`
  or `{"version":1,"provider":"codex","sandbox":"read-only","approval":"never","model":null,"bypassApprovalsAndSandbox":false,"extraArgs":[]}`.
  `NULL` (rows from before launch options) or options that can no longer be used (another provider's,
  invalid, a newer `version`) fall back to the provider's defaults, with a warning. Records without
  `version` (older builds) hold the same fields.
- `session_sets.entries`: `schema_version` 1 as above; read tolerantly (missing optional fields are
  `null`, a missing `conversation_seen` is `false`, unusable options fall back to the defaults, an
  unreadable name or session id is dropped).
- The last launch options per project and provider are a setting, `sessions.lastLaunchOptions`:
  `{"<projectId>/<provider>": <options>}`, the options in the Provider module's view shape (not the
  record above).

### 6.1 Migrations and upgrades

Anything the app persists or reads has a version, and a new release upgrades it on startup, before any
module touches it.

**Database schema**

- `sqlx` migrations in `migrations/`, **embedded in the binary** (`sqlx::migrate!()`), forward-only,
  named `<timestamp>_<module>_<what>.sql` (each module owns its tables).
- Startup order: open DB → **back up** `state.db` to `state.db.bak-<from_version>` (keep the last 3) →
  run pending migrations in one transaction each → only then build the modules.
- A failed migration restores the backup and shows a blocking error with the log path; the app never runs
  on a half-migrated database.
- **Downgrade guard**: if the DB has migrations the binary doesn't know (an older app opened a newer DB),
  the app refuses to write and says so, instead of corrupting it.
- **An applied migration never changes**, not even a comment: its checksum is in every database that ran it,
  which is then refused. A test pins the checksum of each file; a schema change is a new migration.
- Every migration has a test: apply all migrations to a DB seeded with the previous schema's fixture and
  check the data survives.

**Upgrading from AI Sessions IDE**

- The app was renamed (`ai-sessions-ide` → `tack-ide`, identifier `dev.aisessionsides.desktop` →
  `io.github.nmrusso.tack-ide`). The first start, before the log file, the instance lock, the database
  and the main window's webview open anything (`apps/desktop/src-tauri/src/legacy_data.rs`, first in
  `run`), moves `<data>/ai-sessions-ide` → `<data>/tack-ide` and the webview's
  `<local data>/dev.aisessionsides.desktop` and `<cache>/dev.aisessionsides.desktop` → the new
  identifier's, each with one `rename` (one-way: the old build starts empty afterwards; old log files
  keep their old prefix).
- Never merged: an old folder whose new one exists is left as it is (logged), the new one is used.
- The old build's instance lock is taken first: while it is held nothing moves and the start fails
  asking the user to close the old app. A failed move (permission, another file system: never copied)
  leaves the old folder intact and fails the start with the reason. Either failure is shown in a
  native error dialog (no window is created) and on stderr, and the app exits once it is dismissed.
  A failed start writes nothing under the new names (no log file, no window), so the next start tries
  again.
- UI preferences saved in the webview's storage under `ai-sessions-ide.<name>` are copied to
  `tack-ide.<name>` on the UI's first storage access, before any preference is read
  (`apps/desktop/ui/src/shared/adapters/legacyPreferences.ts`): a key already saved under the new name
  is never overwritten, and an old key is removed once copied.

**Settings and other stored JSON**

- Each stored JSON value carries `schema_version`. A module that changes its shape ships a pure upgrade
  function `vN → vN+1` (domain-level, unit-tested); values are upgraded on read and rewritten.

**Project files (`.tack/workflow.toml`)**

- Required `version = 1` field. The parser accepts every older version and upgrades in memory; it never
  rewrites the user's file on its own (it offers to). Unknown newer versions are rejected with a clear
  message, not guessed.

**External formats (Claude / Codex)**

- Hook payloads, transcripts and CLI flags change between CLI releases. Adapters parse tolerantly
  (unknown fields ignored, missing optional fields defaulted) and are covered by **contract tests with
  recorded fixtures** per CLI version.
- On startup the Providers module compares the detected CLI version with the range tested; outside it,
  the app works but shows a non-blocking "untested CLI version" notice.

**App updates**

- Distribution: AppImage, the macOS `.app` in a universal `.dmg` and the Windows NSIS installer
  (with Tauri's updater: signed releases, check on startup, user confirms; on macOS the update is the
  `.app.tar.gz`, on Windows the next installer), and `.deb` (updated through the package, no in-app
  updater). Every bundle carries `tack-hook` beside the app's executable, as the bundler's sidecar
  (`tauri.bundle.conf.json`, added for a bundle build only; `tack-hook.exe` on Windows). The macOS
  app is signed ad hoc, or with a Developer ID and notarized when the release has Apple's secrets.
- Windows: the installer installs for the user only (`%LOCALAPPDATA%\Tack IDE`, `HKCU`, no
  administrator rights) and fetches Microsoft's WebView2 bootstrapper only where WebView2 is missing
  (`downloadBootstrapper`). It is signed (Authenticode, the installer only) when the release has a
  certificate, unsigned otherwise (SmartScreen warns once). The app updates itself when the bundler
  marked its executable as the installer's (`Installation::WindowsInstaller`, from
  `tauri::utils::platform::bundle_type`). The updater plugin's install on Windows runs the installer
  and ends the process at once, so the app keeps the verified installer instead
  (`AppUpdates::take_installer`) and runs it after the normal shutdown and once its log is closed
  (`shutdown::AfterShutdown`, `AppExit`): passive, starting the new version itself when the user
  chose "Restart to update" (a relaunch of the old executable would race it), or just installing when
  the app is closed.
- The signature must name the version announced (`requireSignedVersion`): `latest.json` is not signed, so
  without it an older signed release could be offered as a newer one. How releases are signed:
  `docs/RELEASING.md`.
- Updating never touches open sessions: the update is applied on the next start, and the normal restore
  flow brings the sessions back.

**Window identity and icon**

- A dock finds a window's icon by matching its Wayland app id (X11: `WM_CLASS`) to a desktop entry, by
  `StartupWMClass`, then by file name. The app id is `tack-ide` (`window_identity::APP_ID`), set as the
  program name before GTK starts: GTK 3 sends that name. The bundler writes the same name as
  `StartupWMClass`, because it is `mainBinaryName`. A test keeps both in step and the release workflow
  checks the built packages.
- It is not the bundle identifier, which names the webview's data folders and the single-instance service.
  `app.enableGTKAppId` stays off: in GTK 3 it leaves the app id as it is, and a second launch becomes a GTK
  remote that cannot open a window.
- A development run installs no entry, so the dock shows a generic icon. `pnpm desktop-entry install` writes one
  for the debug build in `$XDG_DATA_HOME` (default `~/.local/share`); `pnpm desktop-entry remove` deletes it.
  Remove it before using an installed app: both entries name the same windows.
- The logo's sources are `apps/desktop/src-tauri/icons/tack-ide.svg` and, for up to 32 px and favicons,
  `tack-ide-small.svg`. `pnpm icons` renders the PNGs from them. The UI draws it with the `BrandMark` atom.

## 7. Development flow with Claude (skills + subagents)

**Rule: every feature is implemented in a subagent.** The main session plans, delegates, reviews
and merges; it does not write the feature's code.

### 7.1 Project skills (`.claude/skills/`)

| Skill                | Purpose                                                                                        |
| -------------------- | ---------------------------------------------------------------------------------------------- |
| `architecture-guide` | The rules of §3 summarized, with a link to this document as the source of truth.               |
| `module-guide`       | How to create a module or a use case end to end (domain → … → UI), with templates.             |
| `create-plan`        | From a feature to `.CHANGELOG/<ID>/PLAN.md`: tasks per layer, acceptance criteria, tests.      |
| `execute-plan`       | Orchestrates: for each task/feature it launches the matching subagent, then the reviewer, and updates the plan. |
| `arch-check`         | Runs the full gate (§3.6) and interprets the failures.                                         |

### 7.2 Subagents (`.claude/agents/`)

| Agent               | Does                                                                                     | Tools                  |
| ------------------- | ---------------------------------------------------------------------------------------- | ---------------------- |
| `rust-feature-builder` | Implements a backend feature following `module-guide`; tests first; runs the gate.    | Read/Edit/Write/Bash/Grep/Glob/Skill |
| `ui-feature-builder`   | Implements the React part using the generated bindings.                                 | Read/Edit/Write/Bash/Grep/Glob/Skill |
| `arch-reviewer`        | Reviews the diff against §3 and the rules; only reads and reports.                      | Read/Grep/Glob/Bash/Skill (read-only) |

Each builder works in the git worktree its brief names (`execute-plan` creates it under
`.claude/worktrees/`) and returns: files touched, gate result and what is left pending.

## 8. Known limitations

What the app does not do, or does only partly, today. Each line says where the behavior is
described.

| Area                         | Limitation                                                                                   |
| ---------------------------- | -------------------------------------------------------------------------------------------- |
| Platform                     | **Linux** released; macOS and Windows being ported (§1.2): the previews' snapshots, native keys and response guard are WebKitGTK's (Linux only, §3.5 Preview). On Windows, for now: Claude Code's hooks need 2.1.139 or later there (they run without a shell); with npm's `claude.cmd` or `codex.cmd`, a session whose name, model or extra arguments hold what `cmd.exe` would run (`"`, `%`, `&`, `(`…) does not start (§3.5 Provider); a process's start time is known to the second, so one started less than a second after a resource sample counts no CPU until the next (§3.5 Resources); the case of a path is ignored where folders are compared (known roots, worktrees, trust) and in the UI, while what is keyed by its exact path (an open file, a watcher's event) takes the spelling Windows gives (§3.2 Paths). |
| Processes                    | No daemon: closing the app stops every CLI, terminal, run and language server. A session comes back as its **conversation** (`--resume` / `resume <id>`), not as its process; runs are not restored (§1.2, §4.2, Runs). |
| Codex status                 | Codex reports through `notify` only: no permission decisions (the Inbox lists a waiting Codex session as "open session" only), and terminal output activity is the fallback for Working / Idle. Its hooks rarely name a folder, so its location is polled from its process's folder (§3.5 Provider, Inbox). |
| Codex resume                 | A Codex session whose id was never bound (no `thread-id` from `notify` and no matching rollout file) cannot be resumed; it can only be restarted fresh (§3.5 Session, Provider). |
| Claude interrupt             | Esc fires no hook: a Working Claude session whose terminal prints nothing for 10 s is taken as Idle (§3.5 Provider). |
| Plan approval                | Claude ignores an allow on `ExitPlanMode` sent from a hook: the Inbox only sends a plan back ("keep planning"); approving a plan needs the terminal (§3.5 Inbox). |
| CLI versions                 | Hook payloads, transcripts and flags are parsed tolerantly and pinned by recorded fixtures; a CLI outside the tested range gets a non-blocking "untested CLI version" notice, not a guarantee (§6.1). |
| Terminals                    | WebGL contexts are limited: only visible terminals use WebGL, hidden ones drop to the DOM renderer. No in-terminal search (§2, §5). |
| Language servers             | At most 6 live at once (least recently used stops first), each stopped a grace period after its last document closes; the app never installs a server, it names the missing one (§3.5 Language). |
| Previews                     | Child webviews use Tauri's `unstable` API (pinned `tauri`; re-check on upgrades). The native view sits over the page and hides while a menu, dialog, popover, toast or drag is over it. Loopback origins only (§3.5 Preview, §5). |
| Pull requests                | GitHub only, through `gh` (installed and logged in), read-only. Polled (every 60 s, and ~2 s after a local ref change), so a change made on GitHub alone shows within a minute, or 5 once only ended subagents worked on it (§3.5 Pull requests). |
| Updates                      | In-app updates only for AppImage and macOS `.app` builds that carry the updater key and endpoint; the `.deb` updates through the package manager (§6.1). |
| Code assistant               | Read-only on the CLIs' headless modes (`claude -p`, `codex exec`); it never writes files, and each request is bounded by a timeout (§3.5 Assistant). |
| Folder trust                 | Covers language servers, the assistant and the app's git reads only: sessions, terminals and runs are started by the user and run what they run. For Codex, the assistant drops AGENTS.md in an untrusted folder but passes no flag that ignores the project's `.codex/` folder; that is left to Codex's own folder trust (§3.5 Project, Assistant). |

## 9. Milestones

Each milestone's plan (tasks, acceptance criteria, decisions, tests) is in `.CHANGELOG/<slug>/`
(`PLAN.md`, `feature.md`, `tests.md`). All of M0–M17 are implemented.

| Milestone                     | Verifiable deliverable                                                                     | Plan |
| ----------------------------- | ------------------------------------------------------------------------------------------ | ---- |
| **M0 — Skeleton**             | Workspace + Tauri + React; one tab with a shell running in a PTY; gate green; skills and agents created. | [`m0-skeleton`](../.CHANGELOG/m0-skeleton/PLAN.md) |
| **M1 — Sessions**             | CLI detection; create/close/rename Claude/Codex sessions; sidebar sessions list and split panes (no tab bar); click = type; shortcuts. | [`m1-sessions`](../.CHANGELOG/m1-sessions/PLAN.md) |
| **M2 — Persistence**          | SQLite with embedded migrations, backup before migrating and downgrade guard; settings `schema_version`; restore dialog on open; resume with `--resume`. | [`m2-persistence`](../.CHANGELOG/m2-persistence/PLAN.md) |
| **M3 — Status**               | Claude hooks, Codex notify; status dot, "next waiting", notifications.                     | [`m3-activity`](../.CHANGELOG/m3-activity/PLAN.md) |
| **M3b — Subagents**           | Subagent tree per session, current tool and times, live transcript, stall detection with notification. | [`m3-activity`](../.CHANGELOG/m3-activity/PLAN.md) |
| **M4 — Projects and git**     | Sidebar by project → sessions → subagents; visible branch per session/subagent; session/subagent worktree attribution (hooks cwd + tool paths); context selector (Auto/pinned) for Files, Changes, Artifacts; worktree mode per project. | [`m4-worktrees`](../.CHANGELOG/m4-worktrees/PLAN.md) |
| **M5 — Files**                | M5a: Files panel with icons, follows the session's cwd/worktree, file management (create/rename/move/duplicate/delete to trash), CodeMirror editor with saving and detection of agent changes, per-session file context, Markdown viewer, git decorations, `Ctrl+Shift+P`. M5b: **Changes panel and diff viewer**. | [`m5-files`](../.CHANGELOG/m5-files/PLAN.md), [`m5-changes`](../.CHANGELOG/m5-changes/PLAN.md) |
| **M6 — LSP**                  | Per-language servers with lazy start, go to definition, references, hover, diagnostics, autocompletion. | [`m6-lsp`](../.CHANGELOG/m6-lsp/PLAN.md) |
| **M7 — Workflows (SDD)**      | TOML profiles per project (can be enabled), Artifacts panel with live ticket, tasks and documents, plans index. | [`m7-workflows`](../.CHANGELOG/m7-workflows/PLAN.md) |
| **M8 — Settings and polish**  | Appearance, import from Ghostty (later dropped), `Ctrl+Shift+K` palette, `F1` shortcut sheet, **configurable keybindings** (Settings → Keyboard). | [`m8-settings`](../.CHANGELOG/m8-settings/PLAN.md) |
| **M9 — Distribution**         | AppImage + `.deb` builds in CI, signed releases, in-app updater (AppImage), CLI version compatibility notice. | [`m9-distribution`](../.CHANGELOG/m9-distribution/PLAN.md) |
| **M10 — Inbox**               | One list of pending permission requests, questions and plans from every session and subagent, answered from the app (`Ctrl+Shift+A`). | [`m10-inbox`](../.CHANGELOG/m10-inbox/PLAN.md) |
| **M11 — Review**              | Comments on diff lines, re-anchored when the file changes, sent to the session (or about a subagent's work) as one message. | [`m11-review`](../.CHANGELOG/m11-review/PLAN.md) |
| **M12 — PR status**           | Pull request, CI and review state per session and subagent worktree, through `gh`; one line in Changes, detail and list in the PRs tab. | [`m12-pr-status`](../.CHANGELOG/m12-pr-status/PLAN.md) |
| **M13 — Skills catalog**      | Skills, commands and agents available to a session (project, user, plugins, Codex), rendered, typed into the session, in the palette. | [`m13-skills`](../.CHANGELOG/m13-skills/PLAN.md) |
| **M14 — Artifacts setup**     | The SDD convention detected (Spec Kit, Kiro, `.CHANGELOG`), presets, profiles stored in the app, Project settings → Artifacts. | [`m14-artifacts-setup`](../.CHANGELOG/m14-artifacts-setup/PLAN.md) |
| **M15 — Session sets**        | Park a project's sessions under a name and restore them later, each resuming its conversation, panes as they were. | [`m15-session-sets`](../.CHANGELOG/m15-session-sets/PLAN.md) |
| **M16 — Code assistant**      | Inline assistant in the editor (`Ctrl+K`, Edit / Ask) on `claude -p` / `codex exec`, read-only, accepted through the editor buffer. | [`m16-code-assist`](../.CHANGELOG/m16-code-assist/PLAN.md) |
| **M17 — Run and preview**     | Run configurations per worktree, run panes, embedded preview with Element / Capture annotations sent to the session, Running section. | [`m17-run-preview`](../.CHANGELOG/m17-run-preview/PLAN.md) |

**Work tracks** (W1–W18) are the fixes and refinements between and after milestones, found by using
the app. W1–W3 have a plan ([`integration`](../.CHANGELOG/integration/PLAN.md)); the later ones were
small enough to go straight to a commit, so their record is the git history (`W<n>: …`).

| Track    | What it delivered                                                                                   |
| -------- | --------------------------------------------------------------------------------------------------- |
| W1, W1b  | UI wiring: panels follow the active session, sidebar status, editor/diff panes with LSP, restore into panes; the launch options dialog. |
| W2       | Backend wiring: Codex `thread-id` binding, `/clear` id persisted, login environment for language servers, watchers stop on shutdown, launch options, single instance, known roots, failure kinds. |
| W3       | One implementation each of the git port, the worktree-list parser, the notifier; workflows read files through the Files module. |
| W4, W5   | Review fixes: environment fallback, reserved/dangerous extra arguments, layering, races, release hardening. |
| W6–W9    | Changes refresh on git state; sidebar project → sessions → subagents; Subagents tab with a live timeline; git status colors in the tree and editor gutter; the context moves to a subagent's worktree only on click. |
| W10, W11 | Fast listing and Artifacts on large trees; resizable, collapsible and remembered side panels.        |
| W12      | Resources: per-session CPU and memory.                                                              |
| W13      | Why a session is where it is (`LocationSource`); fork hooks never move the session.                  |
| W14, W15 | Dockable right panel per project, compact tabs, pane maximize, diff wrap and pop-out window; layout and readability polish. |
| W16      | Clear finished subagents; Claude compaction runs ignored.                                           |
| W17      | CPU as a share of the machine; Artifacts ticket from branch tokens or changed plan folders.          |
| W18      | Run output copied and sent to the session, failed-run banner, preview bounds.                       |

**In progress**: the integrity cleanup ([`integrity-cleanup`](../.CHANGELOG/integrity-cleanup/PLAN.md)):
real bugs, one implementation of each shared building block, stricter architecture rules (3.6) and
the UI's move to feature layers + Atomic Design. What it hands on goes to a security review and to the
publishing step (its plan's appendices).
