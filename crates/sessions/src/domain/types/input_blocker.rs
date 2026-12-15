use std::fmt;

/// Why a session's CLI cannot take a message now.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum InputBlocker {
    /// Its CLI is still starting: it may not read its input yet.
    Starting,
    /// Its CLI exited.
    Exited,
    /// Its CLI could not be started.
    Failed,
    /// Nothing runs its CLI now (the app quit while it ran): restore it first.
    NotRunning,
    /// Its agent waits for an answer to a prompt of its own (a permission, a question, a plan
    /// to approve): a message would answer that prompt instead.
    AwaitingAnswer,
}

impl fmt::Display for InputBlocker {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(match self {
            Self::Starting => "its CLI is still starting",
            Self::Exited => "its CLI exited",
            Self::Failed => "its CLI could not be started",
            Self::NotRunning => "its CLI is not running",
            Self::AwaitingAnswer => "its agent is waiting for an answer to its own prompt",
        })
    }
}
