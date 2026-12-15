use std::io;

use thiserror::Error;

/// Why `NotifyAgentTranscriptWatcher` could not start following a transcript; the cause of
/// `AgentError::WatchFailed`. Its own cause is `source()`, not in `Display`.
#[derive(Debug, Error)]
pub(crate) enum TranscriptWatchError {
    #[error("cannot open the transcript")]
    Open(#[source] io::Error),
    #[error("cannot start the file watcher")]
    Watcher(#[source] notify::Error),
    #[error("cannot start the watch thread")]
    Thread(#[source] io::Error),
}
