/// The projects opened most recently (open or closed), for the welcome screen: most recent
/// first, at most `LIMIT`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct ListRecentProjectsQuery {}

impl ListRecentProjectsQuery {
    /// How many recent projects are listed.
    pub const LIMIT: usize = 10;
}
