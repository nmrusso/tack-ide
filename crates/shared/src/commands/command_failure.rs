use std::fmt::Debug;
use std::panic::Location;
use std::path::Path;

use tracing::Level;

use crate::commands::command_error::CommandError;

/// The kind of a command's error, as each module's command error names it: whether the UI asked
/// about a state that is a normal answer (no workflow profile, a folder outside git, a name
/// already taken) rather than something that went wrong.
pub trait CommandFailureKind: Debug {
    /// An answer the UI expects and shows (logged at DEBUG), not a failure (WARN).
    fn is_expected(&self) -> bool;
}

/// Logs a failed Tauri command: the command's name, the error's kind and message. At WARN when
/// something went wrong; at DEBUG when the kind is an expected answer (`is_expected`).
///
/// The caller is the command that failed: by convention each command lives in
/// `presentation/commands/<command name>.rs`, and that file's name is the command's. Commands
/// whose error is a `command_error!` call it once, through `ReportCommandFailure::report_failure`
/// on their result; module errors not yet declared with `command_error!` still call it where they
/// are built (their `From` and constructors, marked `#[track_caller]`).
#[track_caller]
pub fn report_command_failure(kind: &dyn CommandFailureKind, message: &str) {
    let command = command_name(Location::caller().file());
    if failure_level(kind) == Level::WARN {
        tracing::warn!(command, ?kind, message, "command failed");
    } else {
        tracing::debug!(
            command,
            ?kind,
            message,
            "command answered an expected state"
        );
    }
}

/// The command boundary: a command calls `report_failure` on its result, once, as its last step.
/// An error is converted to the command's error (`From`, a pure mapping) and logged as this
/// command's failure (`report_command_failure`); success passes through untouched.
///
/// The logged message is the command error's: its `From<ModuleError>` builds it with
/// `shared::error_chain(&error)`, so the module error and every cause in its `source()` chain are
/// logged, each once (a module error's `Display` never repeats its cause).
///
/// ```ignore
/// use shared::ReportCommandFailure;
///
/// resources.watch_resource_usage.handle(command).report_failure()
/// ```
pub trait ReportCommandFailure<T, E> {
    /// The result with its error as the command's error, logged once if it failed.
    ///
    /// # Errors
    ///
    /// The original error, converted into the command's error.
    #[track_caller]
    fn report_failure<C>(self) -> Result<T, C>
    where
        C: CommandError + From<E>;
}

impl<T, E> ReportCommandFailure<T, E> for Result<T, E> {
    #[track_caller]
    fn report_failure<C>(self) -> Result<T, C>
    where
        C: CommandError + From<E>,
    {
        // A `match`, not `map_err`: a closure would not pass the command's location on.
        match self {
            Ok(value) => Ok(value),
            Err(error) => {
                let failure = C::from(error);
                report_command_failure(failure.kind(), failure.message());
                Err(failure)
            }
        }
    }
}

/// The level a command error of `kind` is logged at.
fn failure_level(kind: &dyn CommandFailureKind) -> Level {
    if kind.is_expected() {
        Level::DEBUG
    } else {
        Level::WARN
    }
}

/// The command a source file holds: its file name without `.rs`.
fn command_name(file: &str) -> &str {
    Path::new(file)
        .file_stem()
        .and_then(|stem| stem.to_str())
        .unwrap_or(file)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Debug)]
    enum Kind {
        NoProfile,
        Io,
    }

    impl CommandFailureKind for Kind {
        fn is_expected(&self) -> bool {
            matches!(self, Self::NoProfile)
        }
    }

    #[test]
    fn an_expected_answer_is_logged_at_debug_an_unexpected_failure_at_warn() {
        assert_eq!(failure_level(&Kind::NoProfile), Level::DEBUG);
        assert_eq!(failure_level(&Kind::Io), Level::WARN);
    }

    #[test]
    fn the_command_is_the_name_of_its_file() {
        assert_eq!(
            command_name("crates/sessions/src/presentation/commands/create_session.rs"),
            "create_session"
        );
        assert_eq!(command_name("odd"), "odd");
    }

    #[track_caller]
    fn caller_file() -> &'static str {
        Location::caller().file()
    }

    fn fails() -> Result<(), Tracked> {
        Err(Raw)?
    }

    struct Raw;
    struct Tracked(&'static str);

    impl From<Raw> for Tracked {
        #[track_caller]
        fn from(_: Raw) -> Self {
            Self(caller_file())
        }
    }

    #[test]
    fn a_question_mark_in_a_command_is_where_the_error_is_built() {
        let Err(Tracked(file)) = fails() else {
            panic!("it fails");
        };
        assert_eq!(command_name(file), "command_failure");
    }
}

#[cfg(test)]
mod boundary_tests {
    use std::io::Write;
    use std::sync::{Arc, Mutex, PoisonError};

    use tracing_subscriber::fmt::MakeWriter;

    use super::ReportCommandFailure;
    use crate::SharedError;

    #[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, specta::Type)]
    #[serde(rename_all = "camelCase")]
    pub enum ProbeErrorKind {
        NoProfile,
        Io,
        Internal,
    }

    impl crate::CommandFailureKind for ProbeErrorKind {
        fn is_expected(&self) -> bool {
            matches!(self, Self::NoProfile)
        }
    }

    crate::command_error!(ProbeCommandError, ProbeErrorKind);

    /// A module error, mapped (purely) to the command's.
    #[derive(Debug)]
    enum ModuleError {
        Io,
        NoProfile,
    }

    impl From<ModuleError> for ProbeCommandError {
        fn from(error: ModuleError) -> Self {
            match error {
                ModuleError::Io => Self::new(ProbeErrorKind::Io, "disk on fire"),
                ModuleError::NoProfile => Self::new(ProbeErrorKind::NoProfile, "no profile"),
            }
        }
    }

    /// A module error with a cause, following the convention: its `Display` is only itself.
    #[derive(Debug, thiserror::Error)]
    #[error("cannot read the profile")]
    struct Unreadable(#[source] std::io::Error);

    impl From<Unreadable> for ProbeCommandError {
        fn from(error: Unreadable) -> Self {
            Self::new(ProbeErrorKind::Io, crate::error_chain(&error))
        }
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

    /// What `work` logs on this thread.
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
    fn a_failed_result_is_logged_once_as_the_callers_command() {
        let log = logged(|| {
            let failed: Result<(), ProbeCommandError> = Err(ModuleError::Io).report_failure();
            assert_eq!(
                failed.map_err(|error| error.kind),
                Err(ProbeErrorKind::Io),
                "mapped by From"
            );
        });
        assert_eq!(log.matches("command failed").count(), 1, "logged: {log}");
        assert!(log.contains("WARN"), "logged: {log}");
        assert!(log.contains("command=\"command_failure\""), "logged: {log}");
        assert!(log.contains("disk on fire"), "logged: {log}");
    }

    #[test]
    fn a_cause_is_logged_once_with_its_error() {
        let log = logged(|| {
            let cause = std::io::Error::other("disk on fire");
            let failed: Result<(), ProbeCommandError> = Err(Unreadable(cause)).report_failure();
            assert_eq!(
                failed.map_err(|error| error.message),
                Err("cannot read the profile: disk on fire".to_owned())
            );
        });
        assert_eq!(log.matches("disk on fire").count(), 1, "logged: {log}");
        assert!(
            log.contains("cannot read the profile: disk on fire"),
            "logged: {log}"
        );
    }

    #[test]
    fn an_expected_answer_is_reported_at_debug() {
        let log = logged(|| {
            let answered: Result<(), ProbeCommandError> =
                Err(ModuleError::NoProfile).report_failure();
            assert!(answered.is_err());
        });
        assert!(!log.contains("WARN"), "logged: {log}");
        assert_eq!(
            log.matches("command answered an expected state").count(),
            1,
            "logged: {log}"
        );
    }

    #[test]
    fn an_error_already_the_commands_is_reported_as_is() {
        let log = logged(|| {
            let failed: Result<(), ProbeCommandError> =
                Err(ProbeCommandError::from(SharedError::NoAsyncRuntime)).report_failure();
            assert_eq!(
                failed.map_err(|error| error.kind),
                Err(ProbeErrorKind::Internal)
            );
        });
        assert_eq!(log.matches("command failed").count(), 1, "logged: {log}");
    }

    #[test]
    fn converting_alone_or_succeeding_logs_nothing() {
        let log = logged(|| {
            let converted: ProbeCommandError = ModuleError::Io.into();
            assert_eq!(converted.kind, ProbeErrorKind::Io);
            let from_kernel = ProbeCommandError::from(SharedError::EventBusClosed);
            assert_eq!(from_kernel.kind, ProbeErrorKind::Internal);
            let done: Result<u8, ProbeCommandError> = Ok::<u8, ModuleError>(7).report_failure();
            assert_eq!(done, Ok(7));
        });
        assert!(log.is_empty(), "logged: {log}");
    }
}
