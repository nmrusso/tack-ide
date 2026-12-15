use std::path::Path;
use std::sync::Mutex;

use shared::MutexExt;

use crate::domain::model::run::{Run, RunId};
use crate::domain::model::run_configuration_key::RunConfigurationKey;
use crate::domain::repositories::run_repository::RunRepository;
use crate::domain::types::terminal_ref::TerminalRef;

/// The runs of this app's run, in memory, oldest first.
#[derive(Default)]
pub(crate) struct InMemoryRunRepository {
    runs: Mutex<Vec<Run>>,
}

impl RunRepository for InMemoryRunRepository {
    fn save(&self, run: Run) {
        let mut runs = self.runs.lock_unpoisoned();
        match runs.iter_mut().find(|saved| saved.id() == run.id()) {
            Some(saved) => *saved = run,
            None => runs.push(run),
        }
    }

    fn find(&self, id: RunId) -> Option<Run> {
        self.runs
            .lock_unpoisoned()
            .iter()
            .find(|run| run.id() == id)
            .cloned()
    }

    fn find_by_configuration(&self, key: &RunConfigurationKey, worktree: &Path) -> Option<Run> {
        self.runs
            .lock_unpoisoned()
            .iter()
            .find(|run| run.runs(key, worktree))
            .cloned()
    }

    fn find_by_terminal(&self, terminal: &TerminalRef) -> Option<Run> {
        self.runs
            .lock_unpoisoned()
            .iter()
            .find(|run| run.terminal() == Some(terminal))
            .cloned()
    }

    fn list(&self) -> Vec<Run> {
        self.runs.lock_unpoisoned().clone()
    }

    fn remove(&self, id: RunId) -> Option<Run> {
        let mut runs = self.runs.lock_unpoisoned();
        let index = runs.iter().position(|run| run.id() == id)?;
        Some(runs.remove(index))
    }
}
