use std::io::Write;
use std::sync::{Arc, Mutex, PoisonError};

use shared::OutputFlows;
use tauri::ipc::Channel;
use tauri::test::{MockRuntime, mock_builder, mock_context, noop_assets};
use tauri::{App, Manager};
use terminals::wiring::TerminalHandlers;
use terminals::{
    KillTerminalCommand, SpawnTerminalCommand, TerminalCommandError, TerminalError,
    TerminalErrorKind, TerminalId, kill_terminal, spawn_terminal,
};
use tracing_subscriber::fmt::MakeWriter;

fn app() -> App<MockRuntime> {
    let handlers = TerminalHandlers::with_shell("/bin/sh");
    mock_builder()
        .manage(handlers)
        .manage(OutputFlows::default())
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
fn killing_an_unknown_terminal_logs_one_failure_as_that_command() {
    let app = app();

    let log = logged(|| {
        let refused = kill_terminal(
            app.state::<TerminalHandlers>(),
            KillTerminalCommand {
                terminal_id: TerminalId::new().to_string(),
            },
        );
        assert_eq!(
            refused.map_err(|error| error.kind),
            Err(TerminalErrorKind::NotFound)
        );
    });

    assert_eq!(log.matches("command failed").count(), 1, "logged: {log}");
    assert!(log.contains("command=\"kill_terminal\""), "logged: {log}");
}

#[test]
fn spawning_at_an_invalid_size_logs_one_failure_as_that_command() {
    let app = app();

    let log = logged(|| {
        let refused = tauri::async_runtime::block_on(spawn_terminal(
            app.state::<TerminalHandlers>(),
            app.state::<OutputFlows>(),
            SpawnTerminalCommand {
                session_id: TerminalId::new().to_string(),
                cwd: "/".to_owned(),
                cols: 0,
                rows: 0,
            },
            Channel::new(|_| Ok(())),
        ));
        assert_eq!(
            refused.map_err(|error| error.kind),
            Err(TerminalErrorKind::InvalidInput)
        );
    });

    assert_eq!(log.matches("command failed").count(), 1, "logged: {log}");
    assert!(log.contains("command=\"spawn_terminal\""), "logged: {log}");
}

#[test]
fn mapping_a_module_error_alone_logs_nothing() {
    let log = logged(|| {
        let id = TerminalId::parse("00000000-0000-4000-8000-000000000001").expect("uuid");
        let mapped: TerminalCommandError = TerminalError::NotRunning(id).into();
        assert_eq!(mapped.kind, TerminalErrorKind::NotRunning);
        assert_eq!(
            mapped.message,
            "terminal 00000000-0000-4000-8000-000000000001 is not running"
        );
        let internal = TerminalCommandError::from(shared::SharedError::NoAsyncRuntime);
        assert_eq!(internal.kind, TerminalErrorKind::Internal);
    });

    assert!(log.is_empty(), "logged: {log}");
}
