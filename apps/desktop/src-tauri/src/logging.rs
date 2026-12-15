//! Structured logs (`tracing`) to a daily-rolling file in `~/.local/share/tack-ide/logs`
//! (the OS data dir on other platforms), plus stderr in debug builds. Level from `RUST_LOG`,
//! `info` by default. Panics are logged before the default hook runs. The folder and its files
//! are private to the user.

use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use storage::{create_private_dir, make_files_private};
use tracing::Subscriber;
use tracing_appender::non_blocking::WorkerGuard;
use tracing_appender::rolling::{InitError, RollingFileAppender, Rotation};
use tracing_subscriber::EnvFilter;
use tracing_subscriber::fmt;
use tracing_subscriber::layer::SubscriberExt;
use tracing_subscriber::util::{SubscriberInitExt, TryInitError};

const APP_DIR: &str = "tack-ide";
const LOG_FILE_PREFIX: &str = "tack-ide";
const MAX_LOG_FILES: usize = 14;
const DEFAULT_FILTER: &str = "info";

#[derive(Debug, thiserror::Error)]
pub enum LoggingError {
    #[error("no data directory on this platform")]
    NoDataDir,
    #[error("cannot create the log directory {dir}: {source}")]
    CreateDir { dir: PathBuf, source: io::Error },
    #[error("cannot open the log file: {0}")]
    Appender(#[from] InitError),
    #[error("a global logger is already installed: {0}")]
    AlreadyInstalled(#[from] TryInitError),
}

/// `<data_dir>/tack-ide/logs`.
pub fn log_dir_in(data_dir: &Path) -> PathBuf {
    data_dir.join(APP_DIR).join("logs")
}

/// The log dir under the OS data dir (`~/.local/share` on Linux).
pub fn default_log_dir() -> Result<PathBuf, LoggingError> {
    dirs::data_dir()
        .map(|data_dir| log_dir_in(&data_dir))
        .ok_or(LoggingError::NoDataDir)
}

/// A subscriber writing to a rolling file in `dir` with the given default filter (overridden by
/// `RUST_LOG`). Keep the guard alive: dropping it flushes and stops the writer thread.
pub fn subscriber(
    dir: &Path,
    default_filter: &str,
) -> Result<(impl Subscriber + Send + Sync + use<>, WorkerGuard), LoggingError> {
    create_private_dir(dir).map_err(|source| LoggingError::CreateDir {
        dir: dir.to_path_buf(),
        source,
    })?;
    let appender = RollingFileAppender::builder()
        .rotation(Rotation::DAILY)
        .filename_prefix(LOG_FILE_PREFIX)
        .filename_suffix("log")
        .max_log_files(MAX_LOG_FILES)
        .build(dir)?;
    let (writer, guard) =
        tracing_appender::non_blocking(PrivateLogFiles::new(appender, dir, today));

    let filter =
        EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new(default_filter));
    let file_layer = fmt::layer().with_writer(writer).with_ansi(false);
    let stderr_layer = cfg!(debug_assertions).then(|| fmt::layer().with_writer(io::stderr));

    let subscriber = tracing_subscriber::registry()
        .with(filter)
        .with(file_layer)
        .with(stderr_layer);
    Ok((subscriber, guard))
}

/// Writes to `log`, which starts a file a day in `dir` with the umask's mode, and makes the new one
/// private to the user after its first line.
pub struct PrivateLogFiles<W> {
    log: W,
    dir: PathBuf,
    /// The day it is (days since the Unix epoch, UTC, as the rotation counts them).
    today: fn() -> u64,
    /// The last day whose file was made private.
    day: u64,
}

impl<W: Write> PrivateLogFiles<W> {
    /// Over `log`, whose file of today exists already.
    pub fn new(log: W, dir: &Path, today: fn() -> u64) -> Self {
        let files = Self {
            log,
            dir: dir.to_path_buf(),
            today,
            day: today(),
        };
        files.make_private();
        files
    }

    fn make_private(&self) {
        // Not logged: this is the log. The folder is private already.
        make_files_private(&self.dir).ok();
    }
}

impl<W: Write> Write for PrivateLogFiles<W> {
    fn write(&mut self, line: &[u8]) -> io::Result<usize> {
        let written = self.log.write(line)?;
        let day = (self.today)();
        if day != self.day {
            self.day = day;
            self.make_private();
        }
        Ok(written)
    }

    fn flush(&mut self) -> io::Result<()> {
        self.log.flush()
    }
}

fn today() -> u64 {
    const DAY_SECONDS: u64 = 24 * 60 * 60;
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |since| since.as_secs() / DAY_SECONDS)
}

/// Installs the global logger on `default_log_dir()` and the panic hook.
pub fn init() -> Result<WorkerGuard, LoggingError> {
    init_in(&default_log_dir()?)
}

/// Installs the global logger writing to `dir` and the panic hook. Keep the guard until the end:
/// dropping it writes the lines still queued.
pub fn init_in(dir: &Path) -> Result<WorkerGuard, LoggingError> {
    let (subscriber, guard) = subscriber(dir, DEFAULT_FILTER)?;
    // Also bridges `log` records (Tauri and its plugins log through `log`).
    subscriber.try_init()?;
    log_panics();
    tracing::info!(dir = %dir.display(), "logging to file");
    Ok(guard)
}

fn log_panics() {
    let default_hook = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        tracing::error!(%info, "panic");
        default_hook(info);
    }));
}
