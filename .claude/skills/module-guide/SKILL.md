---
name: module-guide
description: Step-by-step recipe to add a new module (crate) or a new use case end to end in Tack IDE — domain → application → infrastructure → presentation → wiring → bindings → React. Use when building any feature, "how do I add a use case", "new module", "new command", "new Tauri command".
---

# Module guide

Load `architecture-guide` first. Work tests-first at every step.

## A new use case in an existing module

1. **Domain** (`crates/<m>/src/domain/`)
   - Entity/value object changes in `model/`; the rule is a method on the entity.
   - New port? Trait in `repositories/` (persistence) or `services/` (anything else the domain knows).
   - New event? `events/<past_tense>.rs`.
   - Unit tests inline.
2. **Application** (`application/`)
   - `commands/<action>_<name>_command.rs` (or `queries/`): a plain struct, `#[derive(Debug, Clone, Deserialize, specta::Type)]`.
   - `handlers/<action>_<name>_handler.rs`: struct holding `Arc<dyn Port>`s; `pub fn handle(&self, cmd) -> Result<Out, AppError>` (`async` only if it awaits; blocking work stays sync, see `architecture-guide`).
   - Output for the UI: a view struct in `mappers/` (`SessionView`) with `Serialize + specta::Type`.
   - Test in `tests/application/` with fakes of the ports.
3. **Infrastructure** (`infrastructure/`) — only if a port is new or changes
   - Implementation in `repositories/` or `services/`; SQL migration in `/migrations` if needed.
   - Integration test against the real resource.
4. **Presentation** (`presentation/`)
   - `commands/<action>_<name>.rs`: `#[tauri::command] #[specta::specta]` fn that takes the command,
     gets the handler from managed state, calls it, maps the error.
   - Reacting to another module's event? `event_handlers/on_<event>.rs`: a module-level `start` fn
     (`on_<event>::start(events, handler)`) that builds one command and calls its handler.
   - Streams/events to the UI: `gateways/<name>_gateway.rs`, also a module-level `start` fn.
5. **Wiring** (`wiring.rs`): a new port goes in `<Module>Ports` (the real adapter in
   `<Module>Ports::new`, a fake in the tests); build the handler in `<Module>Handlers::build(ports)` and
   expose it as a field of `<Module>Handlers`. A port another module answers is an
   `infrastructure/services/module_<name>.rs` adapter (`Module<Name>`) on that module's handlers.
   Register the Tauri command in `apps/desktop/src-tauri/src/bindings.rs`.
6. **Bindings**: run `pnpm bindings` (repository root) to regenerate `apps/desktop/ui/src/bindings.ts`
   headless, and commit it. Never edit it by hand.
7. **UI** (`apps/desktop/ui/src/features/<x>/`, TECHNICAL.md §5): a DTO alias in `domain/types.ts`;
   the call in `adapters/<x>Api.ts` (with its `*.fake.ts` for tests); state in `ui/stores/`, the use case
   in `ui/actions/`, rendering in `ui/components/`, texts in `ui/i18n/{en,es}.ts`. Export from `index.ts`
   only what another feature or the app needs; fakes and fixtures go out through `testing.ts`. A new
   feature also gets `i18n.ts` (wired in `app/i18n/resources.ts`) and its place in the feature DAG.
   New shortcuts go in `shared/shortcuts` (menus, tooltips and the `F1` sheet read from there; global
   ones must follow the "Rule for global shortcuts" in TECHNICAL.md §5).
8. Run `arch-check`. Done only when it is green.

## A new module

```
crates/<m>/
├── Cargo.toml          # depends on `shared`; other modules only if you use their contract
└── src/
    ├── lib.rs          # pub mod for contract only; everything else pub(crate)
    ├── wiring.rs
    ├── domain/{model,repositories,services,types,events}/mod.rs
    ├── application/{commands,queries,handlers,services,ports,mappers,validations}/mod.rs
    ├── infrastructure/{repositories,services,mappers,jobs}/mod.rs
    └── presentation/{commands,event_handlers,gateways}/mod.rs
```

Create only the sublayers you use. Add the crate to the workspace (with `[lints] workspace = true`)
and to the composition root: build it in `lib.rs`, register its commands in `bindings.rs`, give it an
`AppModule` impl in `module_lifecycles.rs` (start its event handlers, jobs and UI forwarding;
release a page; shut down) and add it to `AppModules::of_this_app()`. Test doubles other crates need
go behind a `test-support` feature, enabled only from `[dev-dependencies]`.
