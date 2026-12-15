use std::path::Path;
use std::sync::{Arc, Condvar, Mutex};
use std::time::Duration;

use shared::{EventBus, MutexExt};

use crate::domain::events::runs_changed::RunsChanged;
use crate::domain::model::run::{Run, RunId};
use crate::domain::model::run_configuration_key::RunConfigurationKey;
use crate::domain::repositories::run_repository::RunRepository;
use crate::domain::types::run_error::RunError;
use crate::domain::types::terminal_ref::TerminalRef;

/// The runs, reached only through a transaction: `change` (read, decide, save) or `read`, one
/// at a time, so two changes never interleave. A change that saved or removed a run publishes
/// `RunsChanged` (every run) once, before the next one begins. It also counts the terminals
/// that exited, so a wait for what an old process holds wakes when it ends. Clones share them.
#[derive(Clone)]
pub(crate) struct RunRegistry {
    repository: Arc<Mutex<Arc<dyn RunRepository>>>,
    events: Arc<dyn EventBus<RunsChanged>>,
    exits: Arc<(Mutex<u64>, Condvar)>,
}

impl RunRegistry {
    pub(crate) fn new(
        repository: Arc<dyn RunRepository>,
        events: Arc<dyn EventBus<RunsChanged>>,
    ) -> Self {
        Self {
            repository: Arc::new(Mutex::new(repository)),
            events,
            exits: Arc::default(),
        }
    }

    /// A terminal exited (any terminal: whether it was a run's is for its transaction to
    /// tell): wakes every `wait_for_exit`.
    pub(crate) fn terminal_exited(&self) {
        let (count, exited) = &*self.exits;
        *count.lock_unpoisoned() += 1;
        exited.notify_all();
    }

    /// How many terminals exited so far: the mark `wait_for_exit` waits past.
    pub(crate) fn exits_seen(&self) -> u64 {
        *self.exits.0.lock_unpoisoned()
    }

    /// Blocks until a terminal exits after mark `seen` (by `exits_seen`), at most `timeout`.
    pub(crate) fn wait_for_exit(&self, seen: u64, timeout: Duration) {
        let (count, exited) = &*self.exits;
        let guard = count.lock_unpoisoned();
        drop(
            exited
                .wait_timeout_while(guard, timeout, |count| *count == seen)
                .unwrap_or_else(std::sync::PoisonError::into_inner),
        );
    }

    /// Runs `change` alone with the runs (no other change or read meanwhile); publishes when it
    /// saved or removed one. Its result. Never call the registry again from inside it.
    pub(crate) fn change<T>(&self, change: impl FnOnce(&mut RunTransaction<'_>) -> T) -> T {
        let repository = self.repository.lock_unpoisoned();
        let mut tx = RunTransaction {
            repository: repository.as_ref(),
            changed: false,
        };
        let result = change(&mut tx);
        if tx.changed {
            self.events.publish(RunsChanged {
                runs: repository.list(),
            });
        }
        result
    }

    /// Runs `read` with the runs as they are (no change meanwhile); it cannot save.
    pub(crate) fn read<T>(&self, read: impl FnOnce(&RunTransaction<'_>) -> T) -> T {
        self.change(|tx| read(tx))
    }

    /// Applies `change` to run `id` in one transaction; saves it (and publishes) when it says
    /// it changed something. Whether it did.
    pub(crate) fn update(&self, id: RunId, change: impl FnOnce(&mut Run) -> bool) -> bool {
        self.change(|tx| {
            let Some(mut run) = tx.repository.find(id) else {
                return false;
            };
            if !change(&mut run) {
                return false;
            }
            tx.save(run);
            true
        })
    }
}

/// The runs inside one `RunRegistry` transaction: the only way to find, list, save or remove
/// them.
pub(crate) struct RunTransaction<'a> {
    repository: &'a dyn RunRepository,
    changed: bool,
}

impl RunTransaction<'_> {
    pub(crate) fn find(&self, id: RunId) -> Result<Run, RunError> {
        self.repository
            .find(id)
            .ok_or_else(|| RunError::RunNotFound(id))
    }

    pub(crate) fn find_by_configuration(
        &self,
        key: &RunConfigurationKey,
        worktree: &Path,
    ) -> Option<Run> {
        self.repository.find_by_configuration(key, worktree)
    }

    pub(crate) fn find_by_terminal(&self, terminal: &TerminalRef) -> Option<Run> {
        self.repository.find_by_terminal(terminal)
    }

    /// Every run, oldest first.
    pub(crate) fn list(&self) -> Vec<Run> {
        self.repository.list()
    }

    /// The ports live runs other than `except` hold.
    pub(crate) fn held_ports(&self, except: Option<RunId>) -> Vec<u16> {
        self.list()
            .into_iter()
            .filter(|run| run.is_live() && Some(run.id()) != except)
            .filter_map(|run| run.port())
            .collect()
    }

    pub(crate) fn save(&mut self, run: Run) {
        self.repository.save(run);
        self.changed = true;
    }

    pub(crate) fn remove(&mut self, id: RunId) -> Option<Run> {
        let removed = self.repository.remove(id);
        self.changed |= removed.is_some();
        removed
    }
}
