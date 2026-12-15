/// The app is quitting: every session whose CLI is starting or running becomes `Interrupted`
/// (still open, restorable on the next start). Not exposed to the UI: the composition root
/// sends it before the terminals are killed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct InterruptSessionsCommand;
