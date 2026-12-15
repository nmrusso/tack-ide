use std::path::Path;

use crate::application::ports::branch_lookup::BranchLookup;

/// `BranchLookup` that knows no branch: every folder is taken to be outside git (sessions built
/// without the Changes module's git reader: the application tests that do not need branches).
pub(crate) struct UnknownBranches;

impl BranchLookup for UnknownBranches {
    fn current_branch(&self, _folder: &Path) -> Option<String> {
        None
    }
}
