/// The sessions the previous run left open that wait to be restored or discarded, in tab
/// order, each with whether it can be restored and why not.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct ListRestorableSessionsQuery {}
