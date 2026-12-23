---
name: architecture-guide
description: The fixed architecture of Tack IDE (hexagonal + DDD in Rust crates, React UI) — layers, sublayers, import rules, naming, ports, CQRS. Load before designing, writing or reviewing any code in this repo, or when asked "where does X go", "how is this layered", "can module A use B".
---

# Architecture guide

Full reference: `docs/TECHNICAL.md` §3 (backend) and §5 (frontend). This is the working summary; when
they disagree, the document wins and this skill gets fixed.

## Fixed decisions

1. **One crate per module** in `crates/<module>`: `sessions`, `terminals`, `providers`, `projects`,
   `settings`, `files`, `agents`, `changes`, `language`, `workflows`, `inbox`, `catalog`, `reviews`,
   `pulls`, `assist`, `resources`, `runs`, `documents`. Crates without layers (see the crate classes below): the
   kernel `crates/shared`, the infrastructure kernels `crates/storage` (SQLite, migrations)
   and `crates/process` (child processes), dev-only `crates/test-support`, and the gate
   `crates/arch-tests`. Composition root in `apps/desktop/src-tauri`; the hook program in
   `apps/tack-hook`.
2. **Four layers per crate**: `domain`, `application`, `infrastructure`, `presentation`.
   Dependencies flow inward: presentation → application → domain ← infrastructure.
3. **Fixed sublayers** — a file sits directly in one of them, never loose, never in an invented folder:

| Layer            | Sublayers                                                                     |
| ---------------- | ----------------------------------------------------------------------------- |
| `domain`         | `model`, `repositories`, `services`, `types`, `events`                        |
| `application`    | `commands`, `queries`, `handlers`, `services`, `ports`, `mappers`, `validations` |
| `infrastructure` | `repositories`, `services`, `mappers`, `jobs`                                 |
| `presentation`   | `commands` (Tauri commands), `event_handlers`, `gateways`                     |

   A feature that wants its own folder is a new module or dissolves into these.
4. **Ports are traits**, standard Rust naming (no `I` prefix): `SessionRepository`, `PtyHost`. Implementations are named by
   technology: `SqliteSessionRepository`, `PortablePtyHost`. Injected as `Arc<dyn Trait>`.
5. **Every repository has its trait in `domain/repositories`.** Application never names the SQLite type.
6. **CQRS**: one use case = `<Action><Name>Command` or `<Action><Name>Query` (the payload) + its
   `<Action><Name>Handler` with a synchronous `fn handle(&self, cmd) -> Result<T, E>` (it may block on
   the disk, git, a PTY or the database); an async Tauri command runs it with `shared::run_blocking`.
   No dynamic bus.
7. **Only entry points call handlers**: Tauri commands, event handlers, jobs, and the
   `infrastructure/services/module_*.rs` adapters (`Module<Name>`), which implement one of this
   module's ports on another module's handlers (its `wiring`) and are that module's entry point.
   A handler never calls another handler; shared logic goes in `application/services`.
8. **Event handlers only dispatch**: receive an event, build one command, call its handler.
9. **Cross-module = contract only**: events, port traits, commands/queries, views and `wiring`. `lib.rs`
   re-exports only those as `pub`; everything else is `pub(crate)`.
10. **`wiring.rs`** builds implementations and handlers; it is the only place that names infrastructure
    types besides infrastructure itself, and the module's entry for the composition root:
    - `<Module>Ports` holds every port; `<Module>Ports::new(..)` fills the real adapters and
      `<Module>Handlers::build(ports)` builds every handler once (`<Module>Handlers::new(..)` is
      `build(<Module>Ports::new(..))`). Tests build the same handlers on fakes.
    - Doubles other crates' tests need (`<Module>Ports::in_memory`, in-memory repositories) are gated
      `#[cfg(any(test, feature = "test-support"))]`; the feature is enabled only from
      `[dev-dependencies]`.
    - **Each module owns its event buses** and publishes on them; other modules subscribe through
      accessors on its handlers that return `&dyn EventBus<E>` (`TerminalHandlers::exits()`).
    - Lifecycle: `start_event_handlers(..)`, `start_*` jobs, `forward_events_to_ui(app, ..)`,
      `release_page()`, `shutdown()`. The composition root binds them in one `AppModule` impl per
      module (`module_lifecycles.rs`) and runs them from one ordered list,
      `AppModules::of_this_app()`. A new module is one entry there.
11. **Named predicates**: `session.is_waiting_for_user()`, never `status == Status::Waiting` in a branch.
12. **Repositories load and save; entities decide.** Rules are entity methods.
13. **Errors**: `thiserror` enums in the module; presentation declares its `{ kind, message }` error
    with `shared::command_error!` (`SessionCommandError`, `SessionErrorKind`). An error's `Display`
    describes only itself; causes travel through `source()` and are rendered once
    (`shared::error_chain`). A command logs its failure once, at its boundary (`.report_failure()`).
14. **Types to the UI** come from `tauri-specta` bindings; the UI never hand-writes a Rust type.

## Rules (enforced by `crates/arch-tests`)

| Rule                                       | Forbids                                                                 |
| ------------------------------------------ | ----------------------------------------------------------------------- |
| `domain-is-pure`                           | domain using application/infrastructure/presentation, `sqlx`, `storage`, `process`, `tauri`, `portable_pty`, or OS I/O (`std::{process,env,fs,net}`, `std::os::unix::net`, `tokio::{fs,net,process}`, `notify`, `ignore`, `trash`, `nix`, `rustix`); the `shared` kernel is held to the same crate list |
| `application-not-to-infra-or-presentation` | application using infrastructure or presentation                        |
| `application-uses-ports`                   | application using the OS I/O list above (go through a port; the `process` kernel is reported by `process-only-in-infrastructure`) |
| `presentation-not-to-infra`                | presentation using infrastructure                                       |
| `storage-only-in-infrastructure`           | application or presentation using `sqlx` or `storage`                   |
| `process-only-in-infrastructure`           | application or presentation using the `process` kernel                  |
| `every-file-in-a-fixed-sublayer`           | files outside the sublayers above (only exception: a domain file's sibling `<name>/tests.rs`, declared `#[cfg(test)] mod tests;`) |
| `handlers-do-not-call-handlers`            | a handler using another handler                                         |
| `event-handlers-only-dispatch`             | event handlers using repositories, services (domain or application), application ports or infrastructure |
| `cross-module-only-contract`               | `lib.rs` re-exporting anything but the contract                         |
| `tests-only-in-domain`                     | `#[cfg(test)]` (or a `cfg` requiring `test`), `#[test]`, `#[tokio::test]` outside the domain; `#[cfg(any(test, feature = "test-support"))]` is not a test and is allowed |
| `repository-ports-in-domain`               | a `*Repository` trait outside `domain/repositories`; a `*Repository` type in infrastructure that implements none of them |
| `sublayer-naming`                          | see Naming: a file without its main type (or one concept's free functions), a handler file not `<action>_<name>_handler.rs` → `<Action><Name>Handler`, a `*Command`/`*Query`/`*Handler` type outside `application/{commands,queries,handlers}`, a unit struct used as a namespace, an `I`-prefixed trait |
| `module-wiring-only-in-module-adapters`    | another module's `wiring` (its handlers) used anywhere but `wiring.rs` and `infrastructure/services/module_*.rs` |
| `composition-root-only-wires`              | in the composition root (`apps/desktop/src-tauri/src`): a `*Handler`/`*Command`/`*Query` or `*Repository` type, a layer folder (`domain/`, …), or OS I/O (the list above, the `process` kernel, `portable_pty`) outside its adapter files (`activity`, `instance_lock`, `logging`, `login_environment`, `login_shell_environment`, `preview_host`, `relaunch`, `updater`, `window_theme`); `std::process::ExitCode` is allowed |

The scan reports a folder it cannot list (`unreadable-folder`) and a file it cannot read or parse
(`unparsable-file`); neither passes as empty.

Crate classes (by crate name): `shared` is the kernel (no layers; the crate part of `domain-is-pure`
and the two layer-free parts of `sublayer-naming`); `storage` and `process` are infrastructure
kernels, exempt from every rule (domains, `application` and `presentation` may not use them);
`arch-tests` and `test-support` are not scanned; every other crate is a module (every rule). The
composition root is scanned too: it holds every module's handlers and is no module, so only
`composition-root-only-wires` applies to it.

## Lints

The workspace lint set lives in the root `Cargo.toml` (`[workspace.lints]`; every crate has
`[lints] workspace = true`) and the gate runs clippy with `-D warnings`: `unsafe_code` forbidden,
no `unwrap` (deny) / `expect` / `panic` / `todo` / `dbg!` in production code (tests may, `clippy.toml`),
no lossy casts, plus idiom lints. Never loosen a lint to pass: when a suppression is truly justified,
`#[expect(lint, reason = "..")]` (reported once stale); an `#[allow]` without a reason is rejected
(`allow_attributes_without_reason`).

## Naming

Rust files `snake_case`. Each file holds **one main type, or the free functions of one stateless
concept**, and is named after it:

- A type: `create_session_handler.rs` → `CreateSessionHandler`. In `application/handlers`,
  `application/commands` and `application/queries` the type is mandatory; every handler file is
  `<action>_<name>_handler.rs`. `*Command`, `*Query` and `*Handler` types live only in those three
  sublayers (the domain may name its own concepts, e.g. a `LanguageServerCommand` command line).
- A stateless concept (pure rules, a parser, a composer, a codec, a mapper, an event handler, a
  gateway): module-level `fn`s and `const`s, no unit struct as a namespace (`pub struct X;` +
  `impl X { fn .. }` with no `self`, no `Self` built and no trait impl). The file keeps the
  concept's name and callers import the module, so the call still names it:
  `use crate::domain::services::port_allocator;` → `port_allocator::choose(..)`;
  `on_session_closed::start(events, handler)`; `agents_changed_gateway::start(app, events)`.
  Its doc is the module doc (`//!`).
- A conversion between types is a `From` impl, not a mapper function (`impl From<PathIoError<'_>> for
  FilesError`, so `?` converts).

A unit struct is right when it is a value (implements a trait, is injected as `Arc<dyn Port>`, is a
command/query payload, has `&self` methods). Traits use standard Rust naming, never an `I` prefix.
Domain events in past tense (`SessionRenamed`).

## Tests

- Domain: unit tests inline (`#[cfg(test)] mod tests { .. }`) or, when they outgrow the file, in a
  sibling `<name>/tests.rs` declared `#[cfg(test)] mod tests;` by `<name>.rs`. Nowhere else in `src/`.
- Everything else: `crates/<module>/tests/`, mirroring the layer (`tests/application/create_session.rs`),
  with in-memory fakes of the ports. Doubles other crates' tests need are gated
  `#[cfg(any(test, feature = "test-support"))]` (not an inline test).
- Infrastructure adapters: integration tests against the real thing (temp SQLite file, real PTY, temp dirs).

## Frontend

Full reference: `docs/TECHNICAL.md` §5. `apps/desktop/ui/src/` holds only `app/` (composition root),
`shared/`, `features/`, `bindings.ts` (generated, never edited) and `index.css`.

```
shared/      ui/{atoms,molecules,organisms,templates} · lib · hooks · state · adapters · i18n · shortcuts · testing
features/<x>/ domain/ · adapters/ · ui/{components,hooks,stores,actions,i18n}/ · index.ts · i18n.ts · testing.ts
```

- `domain/`: DTO aliases of the bindings, pure rules, ports (no React, zustand, Tauri, i18next values),
  `*.fixtures.ts`. `adapters/`: the only code that value-imports `@/bindings` or `@tauri-apps/*` (plus
  `shared/adapters/`), each with its `*.fake.ts`; no React or zustand. `ui/`: stores (state, `apply`
  backend events), one `use<Feature>Events()` root hook, actions (use cases), components.
- Other features and the app use a feature only through `@/features/<x>` (`index.ts`); tests also through
  `@/features/<x>/testing` and `vi.mock` of its adapters (inside the factory, `import("<adapter>.fake")`
  is part of the mock). `app/i18n` imports `features/<x>/i18n.ts`.
- Features form a DAG; `workbench` and `app` are sinks; `shared` knows no feature and no app.
- Design system: an atom uses no other level, a molecule atoms, an organism atoms/molecules/organisms, a
  template all; it imports only UI packages, `shared/lib` and `shared/hooks`, and takes text through props.
- Fakes, fixtures and `testing.ts` only in tests. Generic test helpers in `shared/testing`, a feature's
  fakes (the fake pane grid is `layout`'s) in its `testing.ts`, whole-app ones in `app/testing`.

Enforced strictly (no baseline) by `apps/desktop/ui/tests/architecture.test.ts` (rules R1–R10, §5),
`tests/duplicates.test.ts` (no 8-line copy) and ESLint (platform imports). `tsconfig.app.json` gives
production code no Node types; tests and tooling are checked by `tsconfig.node.json`.

xterm instances are never unmounted on tab switch. Shortcuts live in one registry (`shared/shortcuts`);
features register their handlers.
