//! A command that answers an expected state (no workflow profile, a folder outside git) is not a
//! failure: it is logged at DEBUG, never as a WARN "command failed". Driven on Tauri's mock
//! runtime, with the log captured.

use std::io::Write;
use std::path::Path;
use std::sync::{Arc, Mutex, PoisonError};

use changes::wiring::ChangesHandlers;
use changes::{ListChangesQuery, list_changes};
use files::EntryWatcher;
use projects::wiring::ProjectHandlers;
use shared::SystemClock;
use tauri::Manager;
use tauri::test::{mock_builder, mock_context, noop_assets};
use test_support::{open_migrated_database, scratch_dir, trusting_everything};
use tracing_subscriber::fmt::MakeWriter;
use workflows::wiring::WorkflowHandlers;
use workflows::{ListArtifactsQuery, list_artifacts};

/// Every line logged, at every level.
#[derive(Clone, Default)]
struct Captured(Arc<Mutex<Vec<u8>>>);

impl Captured {
    fn text(&self) -> String {
        String::from_utf8_lossy(&self.0.lock().unwrap_or_else(PoisonError::into_inner)).into_owned()
    }
}

impl Write for Captured {
    fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
        self.0
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .extend_from_slice(bytes);
        Ok(bytes.len())
    }

    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}

impl<'a> MakeWriter<'a> for Captured {
    type Writer = Self;

    fn make_writer(&'a self) -> Self::Writer {
        self.clone()
    }
}

/// Runs `work` with every log line of this thread captured.
///
/// Whether a log call is enabled is cached per call site for the whole process. While only one
/// scoped subscriber is registered, a call site first reached on another thread (another test
/// failing a command reaches the same `report_command_failure` line) is cached from that thread's
/// no-op subscriber as "never", which would silence it here too. With a second subscriber
/// registered (`_keeper`), every call site asks all the registered ones, this capture included.
fn logged(work: impl FnOnce()) -> String {
    let _keeper = tracing::Dispatch::new(tracing::subscriber::NoSubscriber::new());
    let captured = Captured::default();
    let subscriber = tracing_subscriber::fmt()
        .with_max_level(tracing::Level::DEBUG)
        .with_ansi(false)
        .with_writer(captured.clone())
        .finish();
    tracing::subscriber::with_default(subscriber, work);
    captured.text()
}

/// The Workflows module as the app builds it, its database in `data`.
fn workflow_handlers(data: &Path, entries: Arc<dyn EntryWatcher>) -> WorkflowHandlers {
    let database = open_migrated_database(data);
    let projects = ProjectHandlers::new(database.pool().clone(), Arc::new(SystemClock));
    WorkflowHandlers::new(database.pool().clone(), projects, entries)
}

#[test]
fn listing_artifacts_without_a_workflow_profile_is_not_a_warning() {
    let scratch = scratch_dir();
    let root = scratch.path().to_path_buf();
    let data = scratch_dir();
    let app = mock_builder()
        .manage(workflow_handlers(
            data.path(),
            files::wiring::entry_watcher(),
        ))
        .build(mock_context(noop_assets()))
        .expect("mock app builds");

    let log = logged(|| {
        let answer = tauri::async_runtime::block_on(list_artifacts(
            app.state::<WorkflowHandlers>(),
            ListArtifactsQuery {
                root: root.display().to_string(),
                branch: None,
                session_name: None,
                feature: None,
                ticket: None,
            },
        ));
        assert!(answer.is_err(), "no profile");
    });

    assert!(log.contains("list_artifacts"), "logged: {log}");
    assert!(!log.contains("WARN"), "logged: {log}");
}

#[test]
fn listing_the_changes_of_a_folder_outside_git_is_not_a_warning() {
    let scratch = scratch_dir();
    let root = scratch.path().to_path_buf();
    let app = mock_builder()
        .manage(ChangesHandlers::new(trusting_everything()))
        .build(mock_context(noop_assets()))
        .expect("mock app builds");

    let log = logged(|| {
        let answer = tauri::async_runtime::block_on(list_changes(
            app.state::<ChangesHandlers>(),
            ListChangesQuery {
                directory: root.display().to_string(),
            },
        ));
        assert!(answer.is_err(), "outside git");
    });

    assert!(log.contains("list_changes"), "logged: {log}");
    assert!(!log.contains("WARN"), "logged: {log}");
}
