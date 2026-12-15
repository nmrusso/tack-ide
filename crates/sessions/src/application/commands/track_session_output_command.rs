/// Look at every running session's terminal output count now: printing is work, a long quiet
/// spell is idle (for the sessions whose status follows their output). Sent periodically by a
/// job; not exposed to the UI.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct TrackSessionOutputCommand {}
