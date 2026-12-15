use std::collections::HashMap;
use std::sync::{Arc, Condvar, Mutex, MutexGuard, PoisonError};

use crate::domain::model::server_key::ServerKey;
use crate::domain::types::language_error::LanguageError;

/// The servers being located and started, by key, so that slow work happens outside the
/// lifecycle lock without ever launching one key twice: the first open of a key leads its start,
/// the opens of that key meanwhile join it and learn how it ended.
///
/// Turns are taken under the lifecycle lock, and a successful lead finishes right after
/// registering its server under it: a key is always either starting or registered, never neither. Closed
/// (under the same lock) when every server stops: no turn is given after that.
#[derive(Default)]
pub(crate) struct LanguageServerStarts {
    state: Mutex<StartsState>,
    idle: Condvar,
}

#[derive(Default)]
struct StartsState {
    starting: HashMap<ServerKey, Arc<PendingStart>>,
    closed: bool,
}

/// What an open of a key not registered yet does.
pub(crate) enum StartTurn<'a> {
    /// Locate and start it, then finish the lease.
    Lead(StartLease<'a>),
    /// Another open is starting it: wait for its outcome.
    Join(Arc<PendingStart>),
    /// Every server was stopped (the app is exiting): start none.
    Closed,
}

/// How a start ended, as the opens that joined it learn it.
#[derive(Debug, Clone)]
pub(crate) enum StartOutcome {
    /// It ran: registered, unless it already exited. Look it up again.
    Started,
    NotInstalled,
    Failed(LanguageError),
}

impl LanguageServerStarts {
    pub(crate) fn take_turn(&self, key: &ServerKey) -> StartTurn<'_> {
        let mut state = self.state();
        if state.closed {
            return StartTurn::Closed;
        }
        if let Some(pending) = state.starting.get(key) {
            return StartTurn::Join(pending.clone());
        }
        let pending = Arc::new(PendingStart::default());
        state.starting.insert(key.clone(), pending.clone());
        StartTurn::Lead(StartLease {
            starts: self,
            key: key.clone(),
            pending,
        })
    }

    /// Gives no turn any more: the starts in flight go on, no new one begins. Idempotent.
    pub(crate) fn close(&self) {
        self.state().closed = true;
    }

    /// Blocks until no start is in flight (a server being started is registered by then).
    pub(crate) fn wait_until_idle(&self) {
        let mut state = self.state();
        while !state.starting.is_empty() {
            state = self
                .idle
                .wait(state)
                .unwrap_or_else(PoisonError::into_inner);
        }
    }

    fn end(&self, key: &ServerKey) {
        let mut state = self.state();
        state.starting.remove(key);
        if state.starting.is_empty() {
            self.idle.notify_all();
        }
    }

    fn state(&self) -> MutexGuard<'_, StartsState> {
        // Every update is a single call: the state stays consistent after a panic.
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

/// The duty to start one key. Dropped without `finish` (a panic), the opens that joined it learn
/// that it failed.
pub(crate) struct StartLease<'a> {
    starts: &'a LanguageServerStarts,
    key: ServerKey,
    pending: Arc<PendingStart>,
}

impl StartLease<'_> {
    pub(crate) fn finish(self, outcome: StartOutcome) {
        self.pending.settle(outcome);
    }
}

impl Drop for StartLease<'_> {
    fn drop(&mut self) {
        self.pending
            .settle(StartOutcome::Failed(LanguageError::Process(
                "the language server start was abandoned".to_owned(),
            )));
        self.starts.end(&self.key);
    }
}

/// One start in flight, as the opens that joined it see it.
#[derive(Default)]
pub(crate) struct PendingStart {
    outcome: Mutex<Option<StartOutcome>>,
    settled: Condvar,
}

impl PendingStart {
    /// Blocks until the start ends.
    pub(crate) fn wait(&self) -> StartOutcome {
        let mut outcome = self.outcome();
        loop {
            if let Some(outcome) = outcome.as_ref() {
                return outcome.clone();
            }
            outcome = self
                .settled
                .wait(outcome)
                .unwrap_or_else(PoisonError::into_inner);
        }
    }

    /// The first outcome wins.
    fn settle(&self, outcome: StartOutcome) {
        self.outcome().get_or_insert(outcome);
        self.settled.notify_all();
    }

    fn outcome(&self) -> MutexGuard<'_, Option<StartOutcome>> {
        self.outcome.lock().unwrap_or_else(PoisonError::into_inner)
    }
}
