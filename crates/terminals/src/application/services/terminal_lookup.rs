use std::sync::Arc;

use crate::application::services::exited_terminals::ExitedTerminals;
use crate::domain::model::terminal::{Terminal, TerminalId};
use crate::domain::repositories::terminal_repository::TerminalRepository;
use crate::domain::types::terminal_error::TerminalError;

/// Finds a terminal from the id the UI sent.
pub(crate) struct TerminalLookup {
    repository: Arc<dyn TerminalRepository>,
    exited: Arc<ExitedTerminals>,
}

impl TerminalLookup {
    pub(crate) fn new(
        repository: Arc<dyn TerminalRepository>,
        exited: Arc<ExitedTerminals>,
    ) -> Self {
        Self { repository, exited }
    }

    /// The running terminal `raw_id` names.
    ///
    /// # Errors
    ///
    /// `InvalidId` when `raw_id` is not an id, `NotRunning` when its process exited, `NotFound`
    /// when no terminal has it.
    pub(crate) fn find(&self, raw_id: &str) -> Result<Terminal, TerminalError> {
        let id = Self::parse(raw_id)?;
        self.locate(id)?.ok_or(TerminalError::NotRunning(id))
    }

    /// The running terminal `raw_id` names; `None` when its process exited.
    ///
    /// # Errors
    ///
    /// `InvalidId` when `raw_id` is not an id, `NotFound` when no terminal has it.
    pub(crate) fn find_running(&self, raw_id: &str) -> Result<Option<Terminal>, TerminalError> {
        self.locate(Self::parse(raw_id)?)
    }

    fn locate(&self, id: TerminalId) -> Result<Option<Terminal>, TerminalError> {
        if let Some(terminal) = self.repository.get(id) {
            return Ok(Some(terminal));
        }
        if self.exited.contains(id) {
            return Ok(None);
        }
        Err(TerminalError::NotFound(id))
    }

    fn parse(raw_id: &str) -> Result<TerminalId, TerminalError> {
        TerminalId::parse(raw_id).map_err(|_| TerminalError::InvalidId(raw_id.to_owned()))
    }
}
