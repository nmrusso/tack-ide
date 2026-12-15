/// How a message written to a session's CLI is taken.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum InputDelivery {
    /// Its agent was not working: the message starts its next turn now.
    Delivered,
    /// Its agent is working on a turn: the CLI queues the message for when the turn ends.
    Queued,
}
