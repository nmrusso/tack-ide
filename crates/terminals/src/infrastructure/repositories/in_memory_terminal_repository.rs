use std::collections::HashMap;
use std::sync::{Mutex, MutexGuard};

use shared::MutexExt;

use crate::domain::model::terminal::{Terminal, TerminalId};
use crate::domain::repositories::terminal_repository::TerminalRepository;

/// Terminals in memory: they only live as long as the app.
#[derive(Default)]
pub(crate) struct InMemoryTerminalRepository {
    terminals: Mutex<HashMap<TerminalId, Terminal>>,
}

impl InMemoryTerminalRepository {
    fn terminals(&self) -> MutexGuard<'_, HashMap<TerminalId, Terminal>> {
        // The map stays consistent even if a holder panicked: every update is a single call.
        self.terminals.lock_unpoisoned()
    }
}

impl TerminalRepository for InMemoryTerminalRepository {
    fn save(&self, terminal: Terminal) {
        self.terminals().insert(terminal.id(), terminal);
    }

    fn get(&self, id: TerminalId) -> Option<Terminal> {
        self.terminals().get(&id).cloned()
    }

    fn remove(&self, id: TerminalId) -> Option<Terminal> {
        self.terminals().remove(&id)
    }

    fn all(&self) -> Vec<Terminal> {
        self.terminals().values().cloned().collect()
    }
}
