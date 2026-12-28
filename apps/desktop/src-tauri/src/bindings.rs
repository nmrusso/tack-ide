//! The Rust ↔ TypeScript contract: every command the UI may call and every typed event it may
//! listen to is registered once here, and tauri-specta generates `apps/desktop/ui/src/bindings.ts` from it.
//!
//! The file is exported on every debug run of the app (`pnpm -C apps/desktop tauri dev`) and is
//! **committed**, so the UI type-checks without building Rust. Never edit it by hand: the test
//! `tests/app/bindings.rs` fails when the committed file differs from what the commands generate;
//! regenerate it headless with `pnpm bindings` (repository root) and commit it.

use std::path::{Path, PathBuf};

use shared::OutputFlow;
use specta_typescript::Typescript;
use tauri::Runtime;
use tauri_specta::{Builder, collect_commands, collect_events};

use crate::commands::{
    acknowledge_output, check_for_update, get_storage_status, install_update, open_web_page, ping,
    restart_app, set_notification_texts, set_window_theme,
};
use crate::updater::UpdateAvailable;

/// Every command and event exposed to the UI, ready for `tauri::Builder::invoke_handler` and
/// `mount_events`.
#[expect(
    clippy::too_many_lines,
    reason = "one `collect_commands!` invocation lists every command, grouped by module"
)]
pub fn specta_builder<R: Runtime>() -> Builder<R> {
    Builder::<R>::new()
        .commands(collect_commands![
            // The app's own.
            ping::ping,
            get_storage_status::get_storage_status,
            // The sessions' and the subagents' OS notification texts, in one call.
            set_notification_texts::set_notification_texts,
            // The window's color behind the page, and at the next start.
            set_window_theme::set_window_theme::<R>,
            // In-app updates (AppImage).
            check_for_update::check_for_update,
            install_update::install_update,
            restart_app::restart_app::<R>,
            // Links, in the user's browser.
            open_web_page::open_web_page::<R>,
            // What the page took of any output channel (terminals, sessions, runs, language).
            acknowledge_output::acknowledge_output,
            // Terminals.
            terminals::spawn_terminal,
            terminals::write_terminal,
            terminals::resize_terminal,
            terminals::kill_terminal,
            // Providers.
            providers::list_providers,
            providers::list_provider_models,
            // Projects.
            projects::open_project,
            projects::close_project,
            projects::list_open_projects,
            projects::list_recent_projects,
            projects::update_project_settings,
            projects::set_project_trust,
            projects::get_folder_trust,
            projects::list_project_worktrees,
            projects::create_project_worktree,
            // Sessions, session sets and the status bar's location.
            sessions::create_session,
            sessions::suggest_session_name,
            sessions::rename_session,
            sessions::close_session,
            sessions::reorder_sessions,
            sessions::restart_session,
            sessions::attach_session_output,
            sessions::list_open_sessions,
            sessions::list_restorable_sessions,
            sessions::restore_session,
            sessions::discard_restorable_sessions,
            sessions::save_session_set,
            sessions::save_session_for_later,
            sessions::update_session_set,
            sessions::rename_session_set,
            sessions::delete_session_set,
            sessions::list_session_sets,
            sessions::restore_session_set,
            sessions::next_waiting_session,
            sessions::set_active_session,
            sessions::session_location,
            sessions::type_into_session,
            // Settings.
            settings::default_launch_options,
            settings::get_ui_language,
            settings::set_ui_language,
            settings::get_settings,
            settings::update_settings,
            settings::reset_settings,
            // Agents (subagents).
            agents::list_session_agents,
            agents::dismiss_agent,
            agents::dismiss_finished_agents,
            agents::read_agent_transcript,
            agents::watch_agent_transcript,
            agents::unwatch_agent_transcript,
            // Files.
            files::list_directory,
            files::read_file,
            files::write_file,
            files::find_files,
            files::create_file,
            files::create_directory,
            files::rename_entry,
            files::move_entry,
            files::duplicate_entry,
            files::delete_entry,
            files::watch_root,
            files::unwatch_root,
            files::reveal_in_system,
            // The documents of each session.
            documents::list_documents,
            documents::read_document,
            documents::record_printed_path,
            documents::preview_printed_image,
            documents::open_document,
            documents::reveal_document,
            // Changes.
            changes::list_changes,
            changes::read_file_at_revision,
            changes::set_base_branch,
            changes::list_worktree_changes,
            changes::compare_worktrees,
            changes::list_pushed_changes,
            changes::refresh_changes,
            changes::worktree_file_status,
            changes::file_line_changes,
            // Workflows (artifacts and their setup).
            workflows::resolve_session_workflow,
            workflows::list_artifacts,
            workflows::read_plan_progress,
            workflows::read_task_lists,
            workflows::read_artifact_document,
            workflows::list_plans_across_worktrees,
            workflows::watch_artifacts,
            workflows::unwatch_artifacts,
            workflows::create_workflow_profile,
            workflows::get_workflow_setup,
            workflows::save_workflow_profile,
            workflows::set_workflow_off,
            workflows::export_workflow_to_repo,
            workflows::preview_workflow,
            workflows::list_workflow_features,
            // Reviews.
            reviews::add_review_comment,
            reviews::update_review_comment,
            reviews::delete_review_comment,
            reviews::list_review_comments,
            reviews::preview_review,
            reviews::send_review,
            // Pulls.
            pulls::pull_request_for,
            pulls::refresh_pull_request,
            // Catalog.
            catalog::list_catalog,
            catalog::read_catalog_item,
            catalog::watch_catalog,
            catalog::unwatch_catalog,
            // Assist.
            assist::start_assist,
            assist::cancel_assist,
            // Language (the LSP bridge).
            language::open_language_document,
            language::close_language_document,
            language::connect_language_server,
            language::send_to_language_server,
            language::stop_language_server,
            language::list_language_servers,
            language::language_server_defaults,
            // Inbox.
            inbox::list_pending_requests,
            inbox::answer_pending_request,
            // Resources.
            resources::resource_usage,
            resources::watch_resource_usage,
            resources::unwatch_resource_usage,
            // Runs and their previews.
            runs::list_run_configurations,
            runs::save_run_configuration,
            runs::delete_run_configuration,
            runs::list_runs,
            runs::start_run,
            runs::stop_run,
            runs::restart_run,
            runs::stop_all_runs,
            runs::forget_run,
            runs::attach_run_output,
            runs::open_preview,
            runs::close_preview,
            runs::set_preview_bounds,
            runs::set_preview_visible,
            runs::suspend_previews,
            runs::navigate_preview,
            runs::start_preview_picking,
            runs::stop_preview_picking,
            runs::capture_preview,
            runs::send_preview_annotations,
            runs::read_preview_snapshot,
        ])
        .events(
            terminals::wiring::ui_events()
                .merge(sessions::wiring::ui_events())
                .merge(projects::wiring::ui_events())
                .merge(agents::wiring::ui_events())
                .merge(files::wiring::ui_events())
                .merge(changes::wiring::ui_events())
                .merge(workflows::wiring::ui_events())
                .merge(pulls::wiring::ui_events())
                .merge(settings::wiring::ui_events())
                .merge(inbox::wiring::ui_events())
                .merge(reviews::wiring::ui_events())
                .merge(catalog::wiring::ui_events())
                .merge(assist::wiring::ui_events())
                .merge(resources::wiring::ui_events())
                .merge(runs::wiring::ui_events())
                .merge(documents::wiring::ui_events())
                // In-app updates.
                .merge(collect_events![UpdateAvailable]),
        )
        // When the page says what it took of a channel (`acknowledge_output`).
        .constant("OUTPUT_TAKE_EVERY_BYTES", OutputFlow::TAKE_EVERY_BYTES)
        .constant("OUTPUT_TAKE_EVERY_MESSAGES", OutputFlow::TAKE_EVERY_MESSAGES)
}

/// `apps/desktop/ui/src/bindings.ts`, resolved from this crate's manifest dir.
pub fn bindings_path() -> PathBuf {
    let src_tauri = Path::new(env!("CARGO_MANIFEST_DIR"));
    src_tauri
        .parent()
        .unwrap_or(src_tauri)
        .join("ui/src/bindings.ts")
}

/// Writes the TypeScript bindings of `builder` to `path`.
pub fn export_bindings<R: Runtime>(
    builder: &Builder<R>,
    path: &Path,
) -> Result<(), specta_typescript::Error> {
    builder.export(typescript(), path)
}

fn typescript() -> Typescript {
    Typescript::default()
}
