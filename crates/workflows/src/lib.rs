//! Workflows module (TECHNICAL.md §3.5 Workflows (SDD)): shows, next to a session, the artifacts
//! its workflow skills produce — the ticket, the task progress and the documents — live.
//!
//! - The app does not know the skills: a declarative, versioned profile (`version` 1 or 2) says
//!   where the artifacts are (`path` or `glob`, with `{ticket}`, `{branch}`, `{session_name}`,
//!   `{feature}`) and how to read them (`doc` or `tasks`, with configurable checkbox markers —
//!   matched in any letter case, a Kiro `*` after one ignored — and an optional `section`
//!   heading). The ticket is the profile regex's (or a ticket-like token anywhere in the branch,
//!   any case) whose ticket folder exists, else the ticket folders the branch changed since its
//!   base (the latest; all of them are candidates to pick from), else the regex's; the feature
//!   (`[feature] dir`, `from = "branch" | "latest"`) is the folder named like the branch, else the
//!   most recently changed one, unless the user picked one.
//! - Where the profile comes from, in order: the repository's `.tack/workflow.toml` (else the
//!   legacy file of builds before the rename, read and watched but never written; either always
//!   wins and is never rewritten by the app), the project's setting in the app
//!   (`workflow_profiles`: a bundled preset, a profile of the user's own, or Off), the convention detected in the
//!   repository (Spec Kit `specs/<feature>/`, Kiro `.kiro/specs/<feature>/`, SDD
//!   `.CHANGELOG/<id>/PLAN.md` → the bundled preset), or none. A working tree's project (and so
//!   its app setting) comes from the Project module (`WorkflowProjects`). "Export to repo" writes
//!   the profile in effect to `.tack/workflow.toml` only when asked, never over one.
//! - What one answer reads and keeps is bounded whatever the repository holds (`artifact_limits`,
//!   `ListingBudget`): every artifact, file and working tree in it shares one budget, and the
//!   answer says when it was cut.
//! - A change of the app setting publishes `ArtifactsChanged` (no paths) for every working tree
//!   of the project, so panels refetch.
//! - Use cases take a working tree (`root`) and an optional branch (asked to git when absent);
//!   the caller passes where the session works now, so the panel follows it into worktrees.
//! - Task lists are parsed in the domain (`TaskList`): checkbox list items at any depth, outside
//!   fenced code blocks.
//! - git is read through the Changes module's git port (`Git`, with a timeout); when it
//!   cannot tell, the branch (and ticket) is unknown rather than an error.
//! - `WatchArtifacts` follows the profile's folder and the artifacts' top-level folders and
//!   publishes `ArtifactsChanged` (debounced, within a second); the UI refetches.
//! - Handlers are synchronous and blocking (filesystem, git): the Tauri commands run them on a
//!   blocking thread.
//! - Files are read and watched through the Files module's contract (`FileSystem`, the shared
//!   `EntryWatcher`), behind this module's own ports (`ArtifactFiles`, `ArtifactWatcher`).
//!
//! Contract: the event, the ports, the commands/queries, the domain types the ports and views
//! name, the Tauri commands and `wiring`.

mod application;
mod domain;
mod infrastructure;
mod presentation;
pub mod wiring;

pub use application::commands::artifact_draft::ArtifactDraft;
pub use application::commands::create_workflow_profile_command::CreateWorkflowProfileCommand;
pub use application::commands::export_workflow_to_repo_command::ExportWorkflowToRepoCommand;
pub use application::commands::feature_draft::FeatureDraft;
pub use application::commands::save_workflow_profile_command::SaveWorkflowProfileCommand;
pub use application::commands::set_workflow_off_command::SetWorkflowOffCommand;
pub use application::commands::task_markers_draft::TaskMarkersDraft;
pub use application::commands::ticket_draft::TicketDraft;
pub use application::commands::unwatch_all_artifacts_command::UnwatchAllArtifactsCommand;
pub use application::commands::unwatch_artifacts_command::UnwatchArtifactsCommand;
pub use application::commands::watch_artifacts_command::WatchArtifactsCommand;
pub use application::commands::workflow_profile_draft::WorkflowProfileDraft;
pub use application::mappers::artifact_kind_view::ArtifactKindView;
pub use application::mappers::workflow_preset_view::WorkflowPresetView;
pub use application::mappers::workflow_profile_form_view::WorkflowProfileFormView;
pub use application::mappers::workflow_source_view::WorkflowSourceView;
pub use application::ports::artifact_change_listener::ArtifactChangeListener;
pub use application::ports::artifact_files::ArtifactFiles;
pub use application::ports::artifact_watcher::ArtifactWatcher;
pub use application::ports::workflow_profile_source::WorkflowProfileSource;
pub use application::ports::workflow_projects::WorkflowProjects;
pub use application::ports::worktree_inspector::WorktreeInspector;
pub use application::queries::get_workflow_setup_query::GetWorkflowSetupQuery;
pub use application::queries::list_artifacts_query::ListArtifactsQuery;
pub use application::queries::list_plans_across_worktrees_query::ListPlansAcrossWorktreesQuery;
pub use application::queries::list_workflow_features_query::ListWorkflowFeaturesQuery;
pub use application::queries::preview_workflow_query::PreviewWorkflowQuery;
pub use application::queries::read_artifact_document_query::ReadArtifactDocumentQuery;
pub use application::queries::read_plan_progress_query::ReadPlanProgressQuery;
pub use application::queries::read_task_lists_query::{ReadTaskListsQuery, TaskListFile};
pub use application::queries::resolve_session_workflow_query::ResolveSessionWorkflowQuery;
pub use domain::events::artifacts_changed::ArtifactsChanged;
pub use domain::model::listing_budget::ListingBudget;
pub use domain::model::relative_artifact_path::RelativeArtifactPath;
pub use domain::model::watch_scope::WatchScope;
pub use domain::model::worktree::Worktree;
pub use domain::types::artifact_limits::{
    MAX_CURRENT_TASK_CHARS, MAX_FILE_BYTES, MAX_FILES, MAX_PATH_BYTES, MAX_READ_BYTES,
    MAX_TASK_TEXT_CHARS, MAX_TASKS, MAX_TASKS_PER_FILE, MAX_WALK_FILES,
};
pub use domain::types::feature_folder::FeatureFolder;
pub use domain::types::task_state::TaskState;
pub use domain::types::workflow_error::WorkflowError;
pub use domain::types::workflow_preset::WorkflowPreset;
pub use presentation::commands::create_workflow_profile::create_workflow_profile;
pub use presentation::commands::export_workflow_to_repo::export_workflow_to_repo;
pub use presentation::commands::get_workflow_setup::get_workflow_setup;
pub use presentation::commands::list_artifacts::list_artifacts;
pub use presentation::commands::list_plans_across_worktrees::list_plans_across_worktrees;
pub use presentation::commands::list_workflow_features::list_workflow_features;
pub use presentation::commands::preview_workflow::preview_workflow;
pub use presentation::commands::read_artifact_document::read_artifact_document;
pub use presentation::commands::read_plan_progress::read_plan_progress;
pub use presentation::commands::read_task_lists::read_task_lists;
pub use presentation::commands::resolve_session_workflow::resolve_session_workflow;
pub use presentation::commands::save_workflow_profile::save_workflow_profile;
pub use presentation::commands::set_workflow_off::set_workflow_off;
pub use presentation::commands::unwatch_artifacts::unwatch_artifacts;
pub use presentation::commands::watch_artifacts::watch_artifacts;
