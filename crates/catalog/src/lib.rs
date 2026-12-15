//! Catalog module (TECHNICAL.md §3.5 Catalog): every skill, slash command, agent definition and
//! Codex prompt a session can use — the working tree's own (`.claude/`), the user's
//! (`~/.claude/`), the enabled Claude Code plugins' (namespaced `plugin:name`) and Codex's
//! (`~/.codex/prompts`, `~/.codex/skills`, the project's `AGENTS.md`) — read from disk and
//! followed live.
//!
//! - Frontmatter is parsed tolerantly in the domain (`Frontmatter`: a YAML subset, values as
//!   text); an item's name, qualified name, description and what to type to use it come from
//!   it and from where the file is.
//! - Precedence (`Catalog`): skills and commands share Claude's `/name` namespace, agents have
//!   their own; the project's definition wins over the user's, a skill over a command of the
//!   same source. Both are listed; the loser is marked with the winner.
//! - Only files a listing returned can be read (`ReadCatalogItem`); roots are restricted to the
//!   ones the UI may ask about.
//! - `WatchCatalog` follows the catalog folders through the Files module's shared
//!   `EntryWatcher` and publishes `CatalogChanged` (debounced).
//! - Handlers touch the disk: the Tauri commands run them on a blocking thread.
//!
//! Contract: the event, the ports, the commands/queries, the views, the domain types the ports
//! name, the Tauri commands and `wiring`.

mod application;
mod domain;
mod infrastructure;
mod presentation;
pub mod wiring;

pub use application::commands::unwatch_all_catalogs_command::UnwatchAllCatalogsCommand;
pub use application::commands::unwatch_catalog_command::UnwatchCatalogCommand;
pub use application::commands::watch_catalog_command::WatchCatalogCommand;
pub use application::mappers::catalog_item_kind_view::CatalogItemKindView;
pub use application::mappers::catalog_item_view::CatalogItemView;
pub use application::mappers::catalog_source_view::CatalogSourceView;
pub use application::mappers::frontmatter_entry_view::FrontmatterEntryView;
pub use application::mappers::shadowing_view::ShadowingView;
pub use application::ports::catalog_change_listener::CatalogChangeListener;
pub use application::ports::catalog_sources::CatalogSources;
pub use application::ports::catalog_watcher::CatalogWatcher;
pub use application::queries::list_catalog_query::ListCatalogQuery;
pub use application::queries::read_catalog_item_query::ReadCatalogItemQuery;
pub use domain::events::catalog_changed::CatalogChanged;
pub use domain::types::catalog_error::CatalogError;
pub use domain::types::catalog_file::CatalogFile;
pub use domain::types::catalog_item_kind::CatalogItemKind;
pub use domain::types::catalog_scope::CatalogScope;
pub use domain::types::catalog_source::CatalogSource;
pub use domain::types::watch_target::WatchTarget;
#[cfg(any(test, feature = "test-support"))]
pub use presentation::commands::catalog_command_error::{CatalogCommandError, CatalogErrorKind};
pub use presentation::commands::list_catalog::list_catalog;
pub use presentation::commands::read_catalog_item::read_catalog_item;
pub use presentation::commands::unwatch_catalog::unwatch_catalog;
pub use presentation::commands::watch_catalog::watch_catalog;
