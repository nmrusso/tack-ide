use std::io::Write;
use std::sync::{Arc, Mutex, PoisonError};

use sessions::wiring::SessionHandlers;
use sessions::{
    NextWaitingSessionQuery, RenameSessionCommand, SessionCommandError, SessionError,
    SessionErrorKind, SessionId, next_waiting_session, rename_session,
};
use tauri::test::{MockRuntime, mock_builder, mock_context, noop_assets};
use tauri::{App, Manager};
use tracing_subscriber::fmt::MakeWriter;

use crate::fakes::fixture;

fn app() -> App<MockRuntime> {
    let handlers = SessionHandlers::clone(&fixture().handlers);
    mock_builder()
        .manage(handlers)
        .build(mock_context(noop_assets()))
        .expect("mock app builds")
}

/// Every line logged, at every level.
#[derive(Clone, Default)]
struct Captured(Arc<Mutex<Vec<u8>>>);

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

/// What `work` logs on this thread, at every level.
fn logged(work: impl FnOnce()) -> String {
    let captured = Captured::default();
    let subscriber = tracing_subscriber::fmt()
        .with_max_level(tracing::Level::DEBUG)
        .with_ansi(false)
        .with_writer(captured.clone())
        .finish();
    tracing::subscriber::with_default(subscriber, work);
    let bytes = captured.0.lock().unwrap_or_else(PoisonError::into_inner);
    String::from_utf8_lossy(&bytes).into_owned()
}

#[test]
fn renaming_an_unknown_session_logs_one_failure_as_that_command() {
    let app = app();

    let log = logged(|| {
        let refused = tauri::async_runtime::block_on(rename_session(
            app.state::<SessionHandlers>(),
            RenameSessionCommand {
                session_id: SessionId::new().to_string(),
                name: "api".to_owned(),
            },
        ));
        assert_eq!(
            refused.map_err(|error| error.kind),
            Err(SessionErrorKind::NotFound)
        );
    });

    assert_eq!(log.matches("command failed").count(), 1, "logged: {log}");
    assert!(log.contains("command=\"rename_session\""), "logged: {log}");
}

#[test]
fn a_synchronous_command_reports_its_failure_as_that_command() {
    let app = app();

    let log = logged(|| {
        let refused = next_waiting_session(
            app.state::<SessionHandlers>(),
            NextWaitingSessionQuery {
                active_session_id: Some("not-a-session-id".to_owned()),
            },
        );
        assert_eq!(
            refused.map_err(|error| error.kind),
            Err(SessionErrorKind::InvalidInput)
        );
    });

    assert_eq!(log.matches("command failed").count(), 1, "logged: {log}");
    assert!(
        log.contains("command=\"next_waiting_session\""),
        "logged: {log}"
    );
}

#[test]
fn a_worktree_refused_or_left_elsewhere_tells_the_ui_only_its_path() {
    let linked: SessionCommandError =
        SessionError::WorktreesFolderLinked("/work/app/.claude".to_owned()).into();
    let outside: SessionCommandError =
        SessionError::WorktreeOutsideProject("/elsewhere/x".to_owned()).into();

    assert_eq!(linked.kind, SessionErrorKind::WorktreesFolderLinked);
    assert_eq!(linked.message, "/work/app/.claude");
    assert_eq!(outside.kind, SessionErrorKind::WorktreeOutsideProject);
    assert_eq!(outside.message, "/elsewhere/x");
}

#[test]
fn mapping_a_module_error_alone_logs_nothing() {
    let log = logged(|| {
        let mapped: SessionCommandError = SessionError::StillStarting("s1".to_owned()).into();
        assert_eq!(mapped.kind, SessionErrorKind::StillStarting);
        let internal = SessionCommandError::from(shared::SharedError::NoAsyncRuntime);
        assert_eq!(internal.kind, SessionErrorKind::Internal);
    });

    assert!(log.is_empty(), "logged: {log}");
}
