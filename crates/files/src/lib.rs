//! Files module (TECHNICAL.md §3.5 Files): the tree of a root folder and its files — lazy
//! listing honoring `.gitignore`, reading and saving with version control, management (create,
//! rename, move, duplicate, delete to the trash), search by name, a debounced watcher and
//! "show in file manager".
//!
//! - **Nothing outside the root**: every path is resolved by the filesystem (`..` and symlinks)
//!   and compared with the root's canonical path (`PathGuard`). Content operations follow
//!   symlinks and refuse targets outside the root; operations on an entry act on the entry
//!   itself (a symlink as a link) and require its folder to be inside the root. The root itself
//!   is never renamed, moved or deleted. What is then read or changed is reached through open
//!   folders (`FolderHandle`), so a folder another process swaps for a symlink after the check
//!   makes the operation fail instead of redirecting it.
//! - **Delete goes to the system trash** (`trash` crate), never a direct removal.
//! - **Saving never overwrites an agent's change silently**: `ReadFile` returns a `FileVersion`
//!   (content hash + mtime); `WriteFile` with the expected hash fails with
//!   `FileChangedSinceRead` when the content on disk is another one.
//! - Files over 5 MiB, or binary (NUL bytes / not UTF-8), are not opened as text. An image (told
//!   by its first bytes) is shown up to 32 MiB.
//! - The root is passed by the UI with every call (for now, the active project's root). The
//!   watcher publishes `FilesChanged` on the bus given to `wiring` (one per burst of changes,
//!   within a second); ignored folders (`node_modules`, `target`) and `.git` are not watched.
//! - Other modules follow some entries of their folders through one shared `EntryWatcher`
//!   (`wiring::entry_watcher`, built once by the composition root): one watch per folder however
//!   many modules subscribe to it, each told only about its own entries. Links under those entries
//!   are followed within `WatchLimits`; the tree's watcher follows none.
//! - Other modules follow a whole root too (`HoldRoot` / `LetGoRoot`), on the page's own watch of it,
//!   and read a file outside every root that they vouch for (`ReadExactFile`, read only: the
//!   documents of a session).
//! - Every handler touches the disk: Tauri commands run them on a blocking thread.
//!
//! Contract: the event, the ports, the commands/queries, the domain model and types the ports
//! and events name, the Tauri commands and `wiring`.

mod application;
mod domain;
mod infrastructure;
mod presentation;
pub mod wiring;

pub use application::commands::create_directory_command::CreateDirectoryCommand;
pub use application::commands::create_file_command::CreateFileCommand;
pub use application::commands::delete_entry_command::DeleteEntryCommand;
pub use application::commands::duplicate_entry_command::DuplicateEntryCommand;
pub use application::commands::hold_root_command::HoldRootCommand;
pub use application::commands::let_go_root_command::LetGoRootCommand;
pub use application::commands::move_entry_command::MoveEntryCommand;
pub use application::commands::rename_entry_command::RenameEntryCommand;
pub use application::commands::reveal_in_system_command::RevealInSystemCommand;
pub use application::commands::unwatch_all_roots_command::UnwatchAllRootsCommand;
pub use application::commands::unwatch_root_command::UnwatchRootCommand;
pub use application::commands::watch_root_command::WatchRootCommand;
pub use application::commands::write_file_command::WriteFileCommand;
pub use application::mappers::entry_kind_view::EntryKindView;
pub use application::mappers::file_content_view::FileContentView;
pub use application::ports::entry_change_listener::EntryChangeListener;
pub use application::ports::entry_watcher::EntryWatcher;
pub use application::ports::file_operations::FileOperations;
pub use application::ports::file_system::FileSystem;
pub use application::ports::file_watcher::FileWatcher;
pub use application::ports::system_revealer::SystemRevealer;
pub use application::queries::find_files_query::FindFilesQuery;
pub use application::queries::list_directory_query::ListDirectoryQuery;
pub use application::queries::read_exact_file_query::ReadExactFileQuery;
pub use application::queries::read_file_query::ReadFileQuery;
pub use domain::events::files_changed::FilesChanged;
pub use domain::model::directory_entry::DirectoryEntry;
pub use domain::model::file_root::FileRoot;
pub use domain::types::entry_changes::EntryChanges;
pub use domain::types::entry_kind::EntryKind;
pub use domain::types::entry_metadata::EntryMetadata;
pub use domain::types::entry_subscription_id::EntrySubscriptionId;
pub use domain::types::file_bytes::FileBytes;
pub use domain::types::files_error::FilesError;
pub use domain::types::listing_options::ListingOptions;
pub use presentation::commands::create_directory::create_directory;
pub use presentation::commands::create_file::create_file;
pub use presentation::commands::delete_entry::delete_entry;
pub use presentation::commands::duplicate_entry::duplicate_entry;
pub use presentation::commands::find_files::find_files;
pub use presentation::commands::list_directory::list_directory;
pub use presentation::commands::move_entry::move_entry;
pub use presentation::commands::read_file::read_file;
pub use presentation::commands::rename_entry::rename_entry;
pub use presentation::commands::reveal_in_system::reveal_in_system;
pub use presentation::commands::unwatch_root::unwatch_root;
pub use presentation::commands::watch_root::watch_root;
pub use presentation::commands::write_file::write_file;
