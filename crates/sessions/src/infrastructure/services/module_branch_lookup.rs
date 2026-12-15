use std::path::Path;
use std::sync::Arc;

use changes::Git;

use crate::application::ports::branch_lookup::BranchLookup;

/// `BranchLookup` on the Changes module's contract: its `Git` port (the `git` CLI with
/// `GIT_OPTIONAL_LOCKS=0`, each call killed past its timeout).
pub(crate) struct ModuleBranchLookup {
    git: Arc<dyn Git>,
}

impl ModuleBranchLookup {
    pub(crate) fn new(git: Arc<dyn Git>) -> Self {
        Self { git }
    }
}

impl BranchLookup for ModuleBranchLookup {
    fn current_branch(&self, folder: &Path) -> Option<String> {
        match self.git.current_branch(folder) {
            Ok(branch) => branch,
            Err(error) => {
                tracing::debug!(%error, folder = %folder.display(), "no branch for a session's folder");
                None
            }
        }
    }
}
