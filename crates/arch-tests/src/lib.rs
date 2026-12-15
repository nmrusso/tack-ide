//! The architecture gate of Tack IDE (`docs/TECHNICAL.md` §3.6), run by `cargo test`.
//!
//! # What is scanned
//!
//! Every `crates/<name>/src/**/*.rs` under the given root. Each crate is classified by name
//! ([`CrateKind`](crate_kind::CrateKind)):
//!
//! - `shared` is the **kernel**: not a layered module, so the layer, sublayer, handler and contract
//!   rules do not apply. Every domain depends on it, so it is held to the external part of
//!   `domain-is-pure` (no `sqlx`, `tauri`, `portable_pty`, no OS I/O: `rules::OS_IO`), and to the
//!   part of `sublayer-naming` that needs no sublayer (no unit-struct namespaces, no `I`-prefixed
//!   traits). Its inline tests are allowed (`tests-only-in-domain` covers module crates).
//! - `storage` is the **storage kernel** (the SQLite file, embedded migrations, backups): not a
//!   layered module either, and infrastructure itself, so it is exempt from every rule (it uses
//!   `sqlx` and `std::fs` by design). `domain-is-pure` forbids domains (and the kernel) from
//!   depending on it; `storage-only-in-infrastructure` forbids `application` and `presentation`
//!   (only `infrastructure` and `wiring.rs` reach the database).
//! - `process` is the **process kernel** (PATH resolution, bounded child processes, process
//!   groups): like `storage`, infrastructure itself and exempt from every rule (it uses
//!   `std::process` and `nix` by design). `domain-is-pure` forbids domains (and the kernel) from
//!   depending on it; `process-only-in-infrastructure` forbids `application` and `presentation`.
//! - `arch-tests` is a **tool** and is not scanned (it reads files by design).
//! - `test-support` is **test support**: dev-only helpers the crates' tests share (never a
//!   normal dependency), not scanned.
//! - Every other crate is a **module** with the four layers, and every rule applies. Another
//!   module's handlers (its `wiring`) are used only by `wiring.rs` and the
//!   `infrastructure/services/module_*.rs` adapters (`module-wiring-only-in-module-adapters`).
//!
//! The Tauri composition root (`apps/desktop/src-tauri/src/**/*.rs`) is scanned as its own class
//! with a reduced rule set (`composition-root-only-wires`): it may hold every module's handlers,
//! but defines no use case and no domain type, has no layer folders, and reaches the OS only in
//! its listed adapter files. Module internals are already out of its reach (`pub(crate)` +
//! `cross-module-only-contract`).
//!
//! A folder that cannot be listed (`crates/` included) is reported as `unreadable-folder`, a
//! file that cannot be read or parsed as `unparsable-file`: neither passes as empty.
//!
//! # How files are read
//!
//! Each file is parsed with `syn` (comments, strings and multi-line imports cannot fool it).
//! The collector records every `use` (flattening groups, renames and globs, `extern crate`) and
//! every path of two or more segments written in code, types, patterns, attributes and macro
//! names (`sqlx::query!`). Paths are resolved against the file's module path, derived from its
//! location: `crate::`, `self::`, `super::` (also inside inline `mod tests`) and bare names of
//! modules declared in the file become crate-local paths; anything else is an external crate.
//! Not seen: paths inside macro arguments (`matches!(x, crate::infrastructure::Y)`).
//!
//! # Adding a rule
//!
//! 1. Write its fixture first: `fixtures/<rule-name>/crates/<crate>/src/**` that breaks the rule
//!    and only that rule (plus a case in `fixtures/clean` for what the rule must still allow).
//! 2. Add a test in `tests/fixtures.rs` naming the offending files.
//! 3. Add `src/rules/<rule_name>.rs` with `NAME` and
//!    `check(&SourceFile, &SourceIndex) -> Vec<Violation>` (the index holds every parsed file:
//!    a rule never reads the disk), and register it in `rules::ALL`. [`RULES`] is derived from
//!    it.

mod crate_kind;
mod layout;
mod path_collector;
mod path_ref;
mod report;
mod rules;
mod source_file;
mod source_index;
mod tree_scan;
mod violation;

use std::path::Path;

pub use report::Report;
pub use violation::Violation;

/// The names of every architecture rule, as they appear in violation messages.
pub const RULES: [&str; rules::ALL.len()] = rules::names();

/// Runs every rule on the crates under `root/crates` and the composition root under
/// `root/apps/desktop/src-tauri`.
pub fn check_tree(root: &Path) -> Report {
    let scan = tree_scan::scan(root);
    let mut violations = scan.errors;
    for file in scan.index.files() {
        for rule in rules::ALL {
            violations.extend((rule.check)(file, &scan.index));
        }
    }
    Report::new(scan.files_scanned, violations)
}
