use std::collections::HashMap;
use std::sync::{Arc, Mutex};

use shared::{MutexExt, OutputTail};

use crate::application::ports::run_output::RunOutput;
use crate::domain::model::run::RunId;
use crate::domain::model::url_pattern::UrlPattern;
use crate::domain::model::url_scanner::UrlScanner;

/// Called once with the URL a run's process announced.
pub(crate) type UrlFound = Arc<dyn Fn(String) + Send + Sync>;

/// The output of every run: its recent bytes (the last `RECENT`, replayed to a view that
/// attaches later), the view it streams to now, and the scan for its URL. A run's process gets
/// a fresh tap at each (re)start; what an older process still prints is dropped. Clones share
/// them.
#[derive(Clone, Default)]
pub(crate) struct RunOutputs {
    streams: Arc<Mutex<HashMap<RunId, Stream>>>,
}

struct Stream {
    generation: u64,
    recent: OutputTail,
    view: Option<Arc<dyn RunOutput>>,
    scanner: UrlScanner,
    found: Option<UrlFound>,
    /// Its process ended (until it starts again).
    ended: bool,
}

impl RunOutputs {
    /// How much recent output a run keeps for a view that attaches later.
    pub(crate) const RECENT: usize = 512 * 1024;

    /// The sink for a new process of run `run_id`: from now on only its output counts. Its URL
    /// (by `pattern`, else the first loopback URL) goes to `found`, once.
    pub(crate) fn tap(
        &self,
        run_id: RunId,
        pattern: Option<UrlPattern>,
        found: UrlFound,
    ) -> Arc<dyn RunOutput> {
        let mut streams = self.streams.lock_unpoisoned();
        let stream = streams.entry(run_id).or_insert_with(|| Stream {
            generation: 0,
            recent: OutputTail::new(Self::RECENT),
            view: None,
            scanner: UrlScanner::new(None),
            found: None,
            ended: false,
        });
        stream.generation += 1;
        stream.scanner = UrlScanner::new(pattern);
        stream.found = Some(found);
        stream.ended = false;
        Arc::new(RunTap {
            outputs: self.clone(),
            run_id,
            generation: stream.generation,
        })
    }

    /// Streams run `run_id`'s output to `view` from now on, after its recent output (the view
    /// it streamed to before is released and gets nothing more; a chunk waiting for it is among
    /// the recent output). Whether the run has output to stream.
    pub(crate) fn attach(&self, run_id: RunId, view: Arc<dyn RunOutput>) -> bool {
        let previous = {
            let mut streams = self.streams.lock_unpoisoned();
            let Some(stream) = streams.get_mut(&run_id) else {
                return false;
            };
            if !stream.recent.is_empty() {
                // Under the lock, so what is printed meanwhile comes after; the first chunk of
                // a view never waits.
                view.send(stream.recent.contiguous().to_vec());
            }
            if stream.ended {
                view.process_ended();
            }
            stream.view.replace(view)
        };
        if let Some(previous) = previous {
            previous.release();
        }
        true
    }

    /// Drops what run `run_id` kept.
    pub(crate) fn forget(&self, run_id: RunId) {
        let stream = self.streams.lock_unpoisoned().remove(&run_id);
        if let Some(view) = stream.and_then(|stream| stream.view) {
            view.release();
        }
    }

    fn receive(&self, run_id: RunId, generation: u64, chunk: Vec<u8>) {
        let (view, url) = {
            let mut streams = self.streams.lock_unpoisoned();
            let Some(stream) = streams.get_mut(&run_id) else {
                return;
            };
            if stream.generation != generation {
                return;
            }
            stream.recent.push(&chunk);
            let url = stream
                .scanner
                .push(&chunk)
                .and_then(|url| Some((url, stream.found.take()?)));
            (stream.view.clone(), url)
        };
        // Before the chunk: a view with too much unread holds the process back, not its URL.
        if let Some((url, found)) = url {
            found(url);
        }
        // Outside the lock: it may wait.
        if let Some(view) = view {
            view.send(chunk);
        }
    }

    fn process_ended(&self, run_id: RunId, generation: u64) {
        let view = {
            let mut streams = self.streams.lock_unpoisoned();
            // An older process's end says nothing about the one that runs now.
            let Some(stream) = streams
                .get_mut(&run_id)
                .filter(|stream| stream.generation == generation)
            else {
                return;
            };
            stream.ended = true;
            stream.view.clone()
        };
        if let Some(view) = view {
            view.process_ended();
        }
    }
}

/// The sink one process of a run writes to.
struct RunTap {
    outputs: RunOutputs,
    run_id: RunId,
    generation: u64,
}

impl RunOutput for RunTap {
    fn send(&self, chunk: Vec<u8>) {
        self.outputs.receive(self.run_id, self.generation, chunk);
    }

    fn process_ended(&self) {
        self.outputs.process_ended(self.run_id, self.generation);
    }
}
