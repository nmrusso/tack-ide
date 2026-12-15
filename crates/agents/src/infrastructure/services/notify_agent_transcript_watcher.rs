use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::mpsc::{self, Receiver, RecvTimeoutError, Sender};
use std::time::Duration;

use notify::{RecommendedWatcher, RecursiveMode, Watcher};

use crate::application::ports::agent_transcript_watcher::AgentTranscriptWatcher;
use crate::application::ports::transcript_lines::TranscriptLines;
use crate::application::ports::transcript_watch::TranscriptWatch;
use crate::domain::types::agent_error::AgentError;
use crate::domain::types::transcript_page::TranscriptPage;
use crate::infrastructure::mappers::transcript_line_mapper;
use crate::infrastructure::services::jsonl_cursor::{JsonlCursor, ReadLimit};
use crate::infrastructure::services::transcript_watch_error::TranscriptWatchError;

/// `AgentTranscriptWatcher` with `notify` on the transcript's folder (`subagents/`), plus a
/// read every `poll_every` as a backstop (the folder may not exist yet, or events may be
/// missed). One thread per watch; new complete lines go out in pages of at most `PAGE_LINES`.
pub(crate) struct NotifyAgentTranscriptWatcher {
    poll_every: Duration,
}

enum Wake {
    Changed,
    Stop,
}

impl NotifyAgentTranscriptWatcher {
    pub(crate) const POLL_EVERY: Duration = Duration::from_secs(1);
    pub(crate) const PAGE_LINES: u32 = 200;

    pub(crate) fn new(poll_every: Duration) -> Self {
        Self { poll_every }
    }
}

impl Default for NotifyAgentTranscriptWatcher {
    fn default() -> Self {
        Self::new(Self::POLL_EVERY)
    }
}

impl AgentTranscriptWatcher for NotifyAgentTranscriptWatcher {
    fn watch(
        &self,
        path: &Path,
        from_line: Option<u32>,
        lines: Arc<dyn TranscriptLines>,
    ) -> Result<Box<dyn TranscriptWatch>, AgentError> {
        let failed = |error: TranscriptWatchError| AgentError::WatchFailed(Box::new(error));
        let cursor = match from_line {
            Some(line) => JsonlCursor::at_line(path, line),
            None => JsonlCursor::at_end(path),
        }
        .map_err(|error| failed(TranscriptWatchError::Open(error)))?;
        let (wake, wakes) = mpsc::channel();
        let file_name = path.file_name().map(OsString::from);
        let on_event = wake.clone();
        let watcher = notify::recommended_watcher(move |event: notify::Result<notify::Event>| {
            let ours = event.is_ok_and(|event| {
                event
                    .paths
                    .iter()
                    .any(|changed| changed.file_name() == file_name.as_deref())
            });
            if ours {
                on_event.send(Wake::Changed).ok();
            }
        })
        .map_err(|error| failed(TranscriptWatchError::Watcher(error)))?;
        let follower = Follower {
            path: path.to_path_buf(),
            cursor,
            lines,
            watcher,
            watching: false,
            poll_every: self.poll_every,
        };
        std::thread::Builder::new()
            .name("agents-transcript-watch".to_owned())
            .spawn(move || follower.run(&wakes))
            .map_err(|error| failed(TranscriptWatchError::Thread(error)))?;
        Ok(Box::new(NotifyTranscriptWatch { wake }))
    }
}

/// The watch thread's state.
struct Follower {
    path: PathBuf,
    cursor: JsonlCursor,
    lines: Arc<dyn TranscriptLines>,
    watcher: RecommendedWatcher,
    watching: bool,
    poll_every: Duration,
}

impl Follower {
    fn run(mut self, wakes: &Receiver<Wake>) {
        loop {
            self.watch_folder();
            if !self.send_new_lines() {
                return;
            }
            match wakes.recv_timeout(self.poll_every) {
                Ok(Wake::Changed) | Err(RecvTimeoutError::Timeout) => {}
                Ok(Wake::Stop) | Err(RecvTimeoutError::Disconnected) => return,
            }
            // Coalesce a burst of writes into one read.
            while let Ok(wake) = wakes.try_recv() {
                if matches!(wake, Wake::Stop) {
                    return;
                }
            }
        }
    }

    /// Starts `notify` on the folder once it exists.
    fn watch_folder(&mut self) {
        if self.watching {
            return;
        }
        if let Some(folder) = self.path.parent().filter(|folder| folder.is_dir()) {
            match self.watcher.watch(folder, RecursiveMode::NonRecursive) {
                Ok(()) => self.watching = true,
                Err(error) => tracing::debug!(%error, "transcript folder not watched; polling"),
            }
        }
    }

    /// `false` when nobody listens any more.
    fn send_new_lines(&mut self) -> bool {
        loop {
            let from_line = self.cursor.line();
            let mut entries = Vec::new();
            let read = self.cursor.advance(
                &self.path,
                ReadLimit::Page(NotifyAgentTranscriptWatcher::PAGE_LINES),
                |line, text| {
                    entries.extend(transcript_line_mapper::entries(line, text));
                },
            );
            if let Err(error) = read {
                tracing::debug!(%error, path = %self.path.display(), "transcript not read");
                return true;
            }
            let next_line = self.cursor.line();
            if next_line == from_line {
                return true;
            }
            let page = TranscriptPage {
                from_line,
                next_line,
                entries,
            };
            if !self.lines.send(page) {
                return false;
            }
        }
    }
}

/// Stops its thread on `stop` or drop.
struct NotifyTranscriptWatch {
    wake: Sender<Wake>,
}

impl TranscriptWatch for NotifyTranscriptWatch {
    fn stop(&self) {
        self.wake.send(Wake::Stop).ok();
    }
}

impl Drop for NotifyTranscriptWatch {
    fn drop(&mut self) {
        self.stop();
    }
}
