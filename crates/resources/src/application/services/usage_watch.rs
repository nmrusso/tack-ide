use std::sync::{Condvar, Mutex, MutexGuard, PoisonError};
use std::time::Duration;

use shared::{MutexExt, Timestamp};

use crate::domain::model::sampling_schedule::SamplingSchedule;
use crate::domain::types::sample_detail::SampleDetail;

/// Who watches now (`SamplingSchedule`), shared by the watch commands and the sampling job,
/// which sleeps until the next sample is due or the watchers change.
#[derive(Default)]
pub(crate) struct UsageWatch {
    state: Mutex<WatchState>,
    changed: Condvar,
}

/// A sample `take_due` found due: its detail, for the watchers of that moment.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct DueSample {
    pub(crate) detail: SampleDetail,
    generation: u64,
}

#[derive(Default)]
struct WatchState {
    schedule: SamplingSchedule,
    /// Bumped on every change of the watchers (and on close).
    generation: u64,
    closed: bool,
}

impl UsageWatch {
    pub(crate) fn watch(&self, detail: SampleDetail, every: Duration) {
        self.change(|schedule| schedule.watch(detail, every));
    }

    pub(crate) fn unwatch(&self, detail: SampleDetail) {
        self.change(|schedule| schedule.unwatch(detail));
    }

    pub(crate) fn is_watched(&self) -> bool {
        self.state().schedule.is_watched()
    }

    pub(crate) fn due_in(&self, now: Timestamp) -> Option<Duration> {
        self.state().schedule.due_in(now)
    }

    /// The sample due at `now`, at the detail wanted then (decided in one go, so a watch change
    /// cannot slip in between); `None` when none is due or nobody watches.
    pub(crate) fn take_due(&self, now: Timestamp) -> Option<DueSample> {
        let state = self.state();
        let due = state.schedule.due_in(now)?;
        let (detail, _) = state.schedule.wanted()?;
        due.is_zero().then_some(DueSample {
            detail,
            generation: state.generation,
        })
    }

    /// Records the `due` sample as taken at `at`, unless the watchers changed since it was due:
    /// then it was taken for watchers that are gone, and the new ones get theirs at once.
    pub(crate) fn sampled(&self, due: DueSample, at: Timestamp, measured_cpu: bool) {
        let mut state = self.state();
        if state.generation == due.generation {
            state.schedule.sampled(due.detail, at, measured_cpu);
        }
    }

    /// Changes so far (to wait for the next one).
    pub(crate) fn generation(&self) -> u64 {
        self.state().generation
    }

    /// Sleeps until the watchers change after `seen`, `timeout` passes (`None`: no timeout) or
    /// it is closed. `false` once closed.
    pub(crate) fn wait(&self, seen: u64, timeout: Option<Duration>) -> bool {
        let state = self.state();
        let unchanged = |state: &mut WatchState| !state.closed && state.generation == seen;
        let state = match timeout {
            Some(timeout) => {
                self.changed
                    .wait_timeout_while(state, timeout, unchanged)
                    .unwrap_or_else(PoisonError::into_inner)
                    .0
            }
            None => self
                .changed
                .wait_while(state, unchanged)
                .unwrap_or_else(PoisonError::into_inner),
        };
        !state.closed
    }

    /// Wakes the job up for good: it stops.
    pub(crate) fn close(&self) {
        let mut state = self.state();
        state.closed = true;
        state.generation += 1;
        drop(state);
        self.changed.notify_all();
    }

    fn change(&self, apply: impl FnOnce(&mut SamplingSchedule)) {
        let mut state = self.state();
        apply(&mut state.schedule);
        state.generation += 1;
        drop(state);
        self.changed.notify_all();
    }

    fn state(&self) -> MutexGuard<'_, WatchState> {
        self.state.lock_unpoisoned()
    }
}
