//! Project module (TECHNICAL.md §3.5 Project): the root folders the user opens. Every session
//! belongs to a project and starts at its root.
//!
//! - A project's root is the canonical path of an existing folder (symlinks and `..` resolved,
//!   checked behind the `DirectoryInspector` port); its name is the folder's name.
//! - Opening the same root twice returns the existing project; closing keeps it (and its id), so
//!   opening it again reopens it. `ProjectOpened` / `ProjectClosed` are published on the buses
//!   given to `wiring`.
//! - Projects are saved in SQLite (`projects` table) and loaded when the module is built: the
//!   projects open when the app quit are open again. Closing keeps the row (`is_open = 0`);
//!   reopening updates `last_opened_at` and keeps `created_at`. `ListRecentProjects` lists the
//!   10 most recently opened, open ones included and flagged.
//! - A database that only accepts reads (newer than the app, failed startup) makes every change
//!   fail with `StorageReadOnly` (`storageReadOnly` for the UI); nothing changes in memory either.
//! - Worktrees (TECHNICAL.md §3.5 Project, "Work delegated to a worktree"): every open
//!   project in git lists its repository's worktrees (`ListProjectWorktrees`, through the
//!   Changes module's git port: one git runner, one `git worktree list` parser); the registry
//!   (`<git-common-dir>/worktrees`, `HEAD`) is watched while the project is open and a change
//!   publishes `ProjectWorktreesChanged` (`project-worktrees-changed`). `CreateProjectWorktree`
//!   adds `<root>/.claude/worktrees/<name>` on a new branch `<name>`, unless `.claude` or
//!   `.claude/worktrees` is a link (the repository would choose where). `KnownProjectWorktrees`
//!   serves the last listing to other modules; `FindContainingWorktree` tells them which
//!   worktree a path is in (the `worktree_attribution` rule stays inside the module).
//! - Settings: `worktree_mode` (`off` by default, `create`, `ask`) and `worktree_name_template`
//!   (`{session}` by default; `{session}`, `{provider}` and literal text), changed with
//!   `UpdateProjectSettings` and saved with the project. A new project starts with the default
//!   worktree mode of Settings (`NewProjectDefaults`, read on each first open; `wiring`'s
//!   `reading_defaults_from` reads the Settings module).
//! - Folder trust (TECHNICAL.md §3.5 Folder trust): a project is untrusted until the user trusts it
//!   (`SetProjectTrust`, saved with the project, announced as `ProjectTrustChanged`); the decision
//!   covers its worktrees (the `folder_trust` rule). Other modules ask through
//!   `shared::TrustedRoots` (`ProjectHandlers::trusted_roots`); `GetFolderTrust` tells the UI which
//!   project decides about a folder.
//! - `OpenProjectHandler` touches the filesystem: async entry points run it on a blocking thread.
//!   Close writes one row (local SQLite) and lists read memory: synchronous.
//!
//! Contract: the events, the ports, the commands/queries, the views, the domain model and error the
//! port and events name, the Tauri commands and `wiring`.

mod application;
mod domain;
mod infrastructure;
mod presentation;
pub mod wiring;

pub use application::commands::close_project_command::CloseProjectCommand;
pub use application::commands::create_project_worktree_command::CreateProjectWorktreeCommand;
pub use application::commands::open_project_command::OpenProjectCommand;
pub use application::commands::set_project_trust_command::SetProjectTrustCommand;
pub use application::commands::sync_worktree_watches_command::SyncWorktreeWatchesCommand;
pub use application::commands::unwatch_all_worktrees_command::UnwatchAllWorktreesCommand;
pub use application::commands::update_project_settings_command::UpdateProjectSettingsCommand;
pub use application::mappers::folder_trust_view::FolderTrustView;
pub use application::mappers::project_view::ProjectView;
pub use application::mappers::project_worktree_view::ProjectWorktreeView;
pub use application::mappers::recent_project_view::RecentProjectView;
pub use application::mappers::worktree_mode_view::WorktreeModeView;
pub use application::ports::directory_inspector::DirectoryInspector;
pub use application::ports::new_project_defaults::NewProjectDefaults;
pub use application::ports::project_git::ProjectGit;
pub use application::ports::worktree_change_listener::WorktreeChangeListener;
pub use application::ports::worktree_watcher::WorktreeWatcher;
pub use application::queries::find_containing_worktree_query::FindContainingWorktreeQuery;
pub use application::queries::get_folder_trust_query::GetFolderTrustQuery;
pub use application::queries::known_project_worktrees_query::KnownProjectWorktreesQuery;
pub use application::queries::list_open_projects_query::ListOpenProjectsQuery;
pub use application::queries::list_project_worktrees_query::ListProjectWorktreesQuery;
pub use application::queries::list_recent_projects_query::ListRecentProjectsQuery;
pub use domain::events::project_closed::ProjectClosed;
pub use domain::events::project_opened::ProjectOpened;
pub use domain::events::project_trust_changed::ProjectTrustChanged;
pub use domain::events::project_worktrees_changed::ProjectWorktreesChanged;
pub use domain::model::project::{Project, ProjectId};
pub use domain::model::project_root::ProjectRoot;
pub use domain::model::worktree_name::WorktreeName;
pub use domain::model::worktree_name_template::WorktreeNameTemplate;
pub use domain::types::project_error::ProjectError;
pub use domain::types::project_worktree::ProjectWorktree;
pub use domain::types::worktree_mode::WorktreeMode;
pub use domain::types::worktree_settings::WorktreeSettings;
pub use presentation::commands::close_project::close_project;
pub use presentation::commands::create_project_worktree::create_project_worktree;
pub use presentation::commands::get_folder_trust::get_folder_trust;
pub use presentation::commands::list_open_projects::list_open_projects;
pub use presentation::commands::list_project_worktrees::list_project_worktrees;
pub use presentation::commands::list_recent_projects::list_recent_projects;
pub use presentation::commands::open_project::open_project;
pub use presentation::commands::set_project_trust::set_project_trust;
pub use presentation::commands::update_project_settings::update_project_settings;
