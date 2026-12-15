/// How a session's CLI took a message: shown at once, or queued behind its agent's turn.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MessageDelivery {
    Delivered,
    Queued,
}
