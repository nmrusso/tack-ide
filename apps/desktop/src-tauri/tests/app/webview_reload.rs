//! A reloaded page releases what the previous one held: the watchers it started stop; the
//! backend's own (the projects' worktree registries) keep running. Driven on Tauri's mock runtime.

use std::fs;
use std::path::Path;
use std::sync::Arc;

use changes::wiring::ChangesHandlers;
use changes::{FollowChangesCommand, UnfollowAllChangesCommand};
use files::wiring::FileHandlers;
use files::{EntryWatcher, UnwatchAllRootsCommand, WatchRootCommand};
use projects::wiring::ProjectHandlers;
use projects::{OpenProjectCommand, SyncWorktreeWatchesCommand, UnwatchAllWorktreesCommand};
use shared::SystemClock;
use tack_ide_lib::webview_reload::release_page_resources;
use tauri::Manager;
use tauri::test::{mock_builder, mock_context, noop_assets};
use test_support::{git, open_migrated_database, scratch_dir, trusting_everything};
use workflows::wiring::WorkflowHandlers;
use workflows::{UnwatchAllArtifactsCommand, WatchArtifactsCommand};

/// The Workflows module as the app builds it, its database in `data`.
fn workflow_handlers(data: &Path, entries: Arc<dyn EntryWatcher>) -> WorkflowHandlers {
    let database = open_migrated_database(data);
    let projects = ProjectHandlers::new(database.pool().clone(), Arc::new(SystemClock));
    WorkflowHandlers::new(database.pool().clone(), projects, entries)
}

#[test]
fn a_page_load_stops_the_watchers_the_previous_page_started() {
    let scratch = scratch_dir();
    let root = scratch.path().to_path_buf();
    let data = scratch_dir();
    let app = mock_builder()
        .manage(FileHandlers::new())
        .manage(workflow_handlers(
            data.path(),
            files::wiring::entry_watcher(),
        ))
        .build(mock_context(noop_assets()))
        .expect("mock app builds");
    let files = app.state::<FileHandlers>();
    files
        .watch_root
        .handle(WatchRootCommand {
            root: root.display().to_string(),
        })
        .expect("watching the root");
    let workflows = app.state::<WorkflowHandlers>();
    workflows
        .watch_artifacts
        .handle(WatchArtifactsCommand {
            root: root.display().to_string(),
            branch: Some("main".to_owned()),
            session_name: None,
            feature: None,
            ticket: None,
        })
        .expect("watching the artifacts");

    release_page_resources(app.handle());

    assert_eq!(files.unwatch_all_roots.handle(UnwatchAllRootsCommand), 0);
    assert_eq!(
        workflows
            .unwatch_all_artifacts
            .handle(UnwatchAllArtifactsCommand),
        0
    );
}

#[test]
fn a_page_load_leaves_the_projects_worktree_watches_running() {
    let scratch = scratch_dir();
    let base = scratch.path().to_path_buf();
    let root = base.join("app");
    fs::create_dir_all(&root).expect("project folder");
    git(&root, &["init", "-q", "-b", "main"]);
    let database = open_migrated_database(&base);
    let projects = ProjectHandlers::new(database.pool().clone(), Arc::new(SystemClock));
    projects
        .open_project
        .handle(OpenProjectCommand {
            path: root.display().to_string(),
        })
        .expect("project opened");
    projects
        .sync_worktree_watches
        .handle(SyncWorktreeWatchesCommand {});
    let app = mock_builder()
        .manage(projects)
        .build(mock_context(noop_assets()))
        .expect("mock app builds");

    // The first page load of every run, too: worktrees are the backend's, not the page's.
    release_page_resources(app.handle());

    let projects = app.state::<ProjectHandlers>();
    assert_eq!(
        projects
            .unwatch_all_worktrees
            .handle(UnwatchAllWorktreesCommand {}),
        1,
        "still watched after the page load"
    );
}

#[test]
fn a_page_load_stops_following_the_changes_it_showed() {
    let scratch = scratch_dir();
    let base = scratch.path().to_path_buf();
    let root = base.join("app");
    fs::create_dir_all(&root).expect("project folder");
    git(&root, &["init", "-q", "-b", "main"]);
    let app = mock_builder()
        .manage(ChangesHandlers::new(trusting_everything()))
        .build(mock_context(noop_assets()))
        .expect("mock app builds");
    let changes = app.state::<ChangesHandlers>();
    changes
        .follow_changes
        .handle(FollowChangesCommand { root })
        .expect("following");

    release_page_resources(app.handle());

    assert_eq!(
        changes
            .unfollow_all_changes
            .handle(UnfollowAllChangesCommand),
        0
    );
}
