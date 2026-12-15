use std::collections::VecDeque;
use std::sync::Mutex;

use shared::MutexExt;

use crate::domain::model::terminal::TerminalId;

/// How many exited terminals are remembered: enough for every late call (input, a resize, a
/// kill racing the exit), few enough that a long-lived app does not grow with its exits.
const REMEMBERED_EXITS: usize = 256;

/// The ids of the terminals whose process exited lately (their records are gone), so a call on
/// one is told it no longer runs instead of that it never existed. Bounded: the oldest exit is
/// forgotten first.
#[derive(Default)]
pub(crate) struct ExitedTerminals {
    ids: Mutex<VecDeque<TerminalId>>,
}

impl ExitedTerminals {
    /// Remembers that `terminal_id`'s process exited (once, however often it is told).
    pub(crate) fn remember(&self, terminal_id: TerminalId) {
        let mut ids = self.ids.lock_unpoisoned();
        if ids.contains(&terminal_id) {
            return;
        }
        if ids.len() == REMEMBERED_EXITS {
            ids.pop_front();
        }
        ids.push_back(terminal_id);
    }

    /// Whether `terminal_id`'s process is remembered to have exited.
    pub(crate) fn contains(&self, terminal_id: TerminalId) -> bool {
        self.ids.lock_unpoisoned().contains(&terminal_id)
    }
}
