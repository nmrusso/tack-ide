/// Reports of the sessions' CLIs were lost (the activity feed fell behind): stop trusting what
/// they last said. Not exposed to the UI.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ResyncSessionActivityCommand {
    pub skipped: u64,
}
