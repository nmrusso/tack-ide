use crate::domain::model::run::Run;

/// A run started, stopped, ended, restarted, found its URL or was forgotten: every run known
/// now, oldest first.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RunsChanged {
    pub runs: Vec<Run>,
}
