use std::io::Write;
use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;

use resources::wiring::{ResourceHandlers, ResourcePorts};
use resources::{
    ProcessSnapshot, ProcessStats, ResourceDetailView, ResourceError, ResourceOwners,
    ResourceUsageQuery, ResourceUsageSampled, ResourcesCommandError, ResourcesErrorKind,
    SessionProcess, TerminalProcess, WatchResourceUsageCommand, resource_usage,
    watch_resource_usage,
};
use shared::{BroadcastEventBus, FixedClock, Timestamp};
use tauri::test::{MockRuntime, mock_builder, mock_context, noop_assets};
use tauri::{App, Manager};
use tracing_subscriber::fmt::MakeWriter;

/// A system whose `/proc` is readable or fails as the test says.
struct FakeStats {
    failure: Option<fn() -> ResourceError>,
}

impl ProcessStats for FakeStats {
    fn snapshot(&self) -> Result<ProcessSnapshot, ResourceError> {
        match self.failure {
            Some(failure) => Err(failure()),
            None => Ok(ProcessSnapshot::new(
                Duration::from_secs(1),
                100,
                1,
                std::iter::empty(),
            )),
        }
    }

    fn proportional_memory(&self, _pid: u32) -> Option<u64> {
        None
    }

    fn own_pid(&self) -> u32 {
        1
    }
}

/// Nothing open, nothing running.
struct NoOwners;

impl ResourceOwners for NoOwners {
    fn sessions(&self) -> Vec<SessionProcess> {
        Vec::new()
    }

    fn terminals(&self) -> Vec<TerminalProcess> {
        Vec::new()
    }
}

fn no_proc() -> ResourceError {
    ResourceError::Unavailable("no /proc".to_owned())
}

fn proc_unreadable() -> ResourceError {
    ResourceError::Unreadable {
        path: "/proc".to_owned(),
        source: std::io::Error::new(std::io::ErrorKind::PermissionDenied, "proc is locked away"),
    }
}

fn app(failure: Option<fn() -> ResourceError>) -> App<MockRuntime> {
    let handlers = ResourceHandlers::build(ResourcePorts {
        stats: Arc::new(FakeStats { failure }),
        owners: Arc::new(NoOwners),
        clock: Arc::new(FixedClock::new(Timestamp::from_millis(1_000))),
        sampled: Arc::new(BroadcastEventBus::<ResourceUsageSampled>::default()),
    });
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
fn watching_at_an_interval_out_of_range_logs_one_failure_as_that_command() {
    let app = app(None);

    let log = logged(|| {
        let refused = watch_resource_usage(
            app.state::<ResourceHandlers>(),
            WatchResourceUsageCommand {
                detail: ResourceDetailView::Full,
                interval_ms: 1,
            },
        );
        assert_eq!(
            refused.map_err(|error| error.kind),
            Err(ResourcesErrorKind::InvalidInput)
        );
    });

    assert_eq!(log.matches("command failed").count(), 1, "logged: {log}");
    assert!(
        log.contains("command=\"watch_resource_usage\""),
        "logged: {log}"
    );
}

#[test]
fn sampling_without_proc_logs_one_failure_as_that_command() {
    let app = app(Some(no_proc));

    let log = logged(|| {
        let failed = tauri::async_runtime::block_on(resource_usage(
            app.state::<ResourceHandlers>(),
            ResourceUsageQuery {},
        ));
        assert_eq!(
            failed.map_err(|error| error.kind),
            Err(ResourcesErrorKind::Unavailable)
        );
    });

    assert_eq!(log.matches("command failed").count(), 1, "logged: {log}");
    assert!(log.contains("command=\"resource_usage\""), "logged: {log}");
}

#[test]
fn a_failure_caused_by_io_is_logged_with_its_cause() {
    let app = app(Some(proc_unreadable));

    let log = logged(|| {
        let failed = tauri::async_runtime::block_on(resource_usage(
            app.state::<ResourceHandlers>(),
            ResourceUsageQuery {},
        ));
        assert_eq!(
            failed.map_err(|error| error.kind),
            Err(ResourcesErrorKind::Unavailable)
        );
    });

    assert_eq!(log.matches("command failed").count(), 1, "logged: {log}");
    assert!(log.contains("proc is locked away"), "logged: {log}");
}

#[test]
fn a_command_that_succeeds_logs_no_failure() {
    let app = app(None);

    let log = logged(|| {
        let sampled = tauri::async_runtime::block_on(resource_usage(
            app.state::<ResourceHandlers>(),
            ResourceUsageQuery {},
        ));
        assert!(sampled.is_ok(), "sampled: {sampled:?}");
    });

    assert!(!log.contains("command failed"), "logged: {log}");
}

#[test]
fn mapping_a_module_error_alone_logs_nothing() {
    let log = logged(|| {
        let mapped: ResourcesCommandError =
            ResourceError::Unavailable("no /proc".to_owned()).into();
        assert_eq!(mapped.kind, ResourcesErrorKind::Unavailable);
        assert_eq!(
            mapped.message,
            "process information is unavailable: no /proc"
        );
        let internal = ResourcesCommandError::from(shared::SharedError::NoAsyncRuntime);
        assert_eq!(internal.kind, ResourcesErrorKind::Internal);
    });

    assert!(log.is_empty(), "logged: {log}");
}
