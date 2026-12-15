//! Breaks the rule: a use case (handler and its query) defined in the root, not in a module.
pub struct RefreshRootsQuery;

pub struct RefreshRootsHandler {
    count: usize,
}

impl RefreshRootsHandler {
    pub fn handle(&self, _query: RefreshRootsQuery) -> usize {
        self.count
    }
}
