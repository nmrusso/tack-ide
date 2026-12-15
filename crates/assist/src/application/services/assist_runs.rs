use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Condvar, Mutex, PoisonError};
use std::time::Duration;

use shared::{EventBus, MutexExt};

use crate::application::ports::assist_engine::{AssistEngine, EngineReport};
use crate::domain::events::assist_progressed::AssistProgressed;
use crate::domain::model::assist_cancellation::AssistCancellation;
use crate::domain::model::assist_request::{AssistRequest, AssistRequestId};
use crate::domain::services::assist_response_parser;
use crate::domain::types::assist_error::AssistError;
use crate::domain::types::assist_progress::AssistProgress;
use crate::domain::types::engine_event::EngineEvent;
use crate::domain::types::engine_run::EngineRun;

/// The running requests: each one's cancellation, until its last step. A run's events are
/// published as `AssistProgressed` in order; its final answer is parsed into the result
/// (`assist_response_parser`); nothing is published after its last step.
#[derive(Clone)]
pub(crate) struct AssistRuns {
    running: Arc<Running>,
    progress: Arc<dyn EventBus<AssistProgressed>>,
}

/// Each running request's cancellation, and a signal raised when the last one ends.
#[derive(Default)]
struct Running {
    // Entries are inserted and removed whole: the map stays consistent after a panic.
    requests: Mutex<HashMap<AssistRequestId, AssistCancellation>>,
    none_left: Condvar,
}

impl Running {
    fn insert(&self, id: AssistRequestId, cancellation: AssistCancellation) {
        self.requests.lock_unpoisoned().insert(id, cancellation);
    }

    /// Forgets `id`; wakes the waiters once nothing is running.
    fn remove(&self, id: &AssistRequestId) {
        let mut requests = self.requests.lock_unpoisoned();
        requests.remove(id);
        if requests.is_empty() {
            self.none_left.notify_all();
        }
    }
}

impl AssistRuns {
    pub(crate) fn new(progress: Arc<dyn EventBus<AssistProgressed>>) -> Self {
        Self {
            running: Arc::default(),
            progress,
        }
    }

    /// Starts `run` for `request` on `engine`. A CLI that cannot start refuses the request
    /// (`NotStarted`) and leaves nothing running.
    pub(crate) fn launch(
        &self,
        request: &AssistRequest,
        engine: &dyn AssistEngine,
        run: EngineRun,
    ) -> Result<(), AssistError> {
        let id = request.id;
        self.running.insert(id, run.cancellation.clone());
        let report = self.report_of(request);
        engine.start(run, report).inspect_err(|_| {
            self.running.remove(&id);
        })
    }

    /// Asks the request to stop; `false` when it is not running (it ended, or never was).
    pub(crate) fn cancel(&self, id: &AssistRequestId) -> bool {
        self.running
            .requests
            .lock_unpoisoned()
            .get(id)
            .inspect(|cancellation| cancellation.cancel())
            .is_some()
    }

    /// Asks every running request to stop; returns how many.
    pub(crate) fn cancel_all(&self) -> usize {
        let running = self.running.requests.lock_unpoisoned();
        for cancellation in running.values() {
            cancellation.cancel();
        }
        running.len()
    }

    /// Waits until no request is running, up to `bound`; `false` when some still are. Woken
    /// by the end of the last one.
    pub(crate) fn wait_until_none_running(&self, bound: Duration) -> bool {
        let requests = self.running.requests.lock_unpoisoned();
        let (requests, _) = self
            .running
            .none_left
            .wait_timeout_while(requests, bound, |requests| !requests.is_empty())
            .unwrap_or_else(PoisonError::into_inner);
        requests.is_empty()
    }

    fn report_of(&self, request: &AssistRequest) -> EngineReport {
        let id = request.id;
        let mode = request.mode;
        let markers = request.markers();
        let running = self.running.clone();
        let progress = self.progress.clone();
        let ended = AtomicBool::new(false);
        Arc::new(move |event: EngineEvent| {
            if ended.load(Ordering::SeqCst) {
                return;
            }
            let step = match event {
                EngineEvent::Text(text) => AssistProgress::Text(text),
                EngineEvent::Tool { tool, target } => AssistProgress::Tool { tool, target },
                EngineEvent::Finished(answer) => {
                    match assist_response_parser::parse(mode, &markers, &answer) {
                        Ok(outcome) => AssistProgress::Done(outcome),
                        Err(failure) => AssistProgress::Failed(failure),
                    }
                }
                EngineEvent::Failed(failure) => AssistProgress::Failed(failure),
            };
            let last = step.is_final();
            if last && ended.swap(true, Ordering::SeqCst) {
                return;
            }
            progress.publish(AssistProgressed {
                request_id: id,
                progress: step,
            });
            // After its last step is out: whoever waits for the end sees it published.
            if last {
                running.remove(&id);
            }
        })
    }
}
