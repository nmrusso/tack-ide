use crate::domain::model::terminal::{Terminal, TerminalId};

/// Port: where terminals live while the app runs (they are not persisted across restarts).
pub(crate) trait TerminalRepository: Send + Sync {
    fn save(&self, terminal: Terminal);
    fn get(&self, id: TerminalId) -> Option<Terminal>;
    fn remove(&self, id: TerminalId) -> Option<Terminal>;
    /// Every terminal it holds (running or exited), in no given order.
    fn all(&self) -> Vec<Terminal>;
}
