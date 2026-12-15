use crate::domain::model::base_branch::BaseBranch;
use crate::domain::model::revision::Revision;
use crate::domain::types::changes_error::ChangesError;

/// A branch as `origin` had it the last time this repository pushed to it or fetched it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct RemoteBranch {
    /// Its remote-tracking ref.
    pushed: Revision,
    /// The local branch of the same name.
    local: Revision,
}

impl RemoteBranch {
    /// # Errors
    ///
    /// `InvalidBranchName` (or `InvalidRevision`, when too long) when `name` is no branch name.
    pub(crate) fn new(name: impl Into<String>) -> Result<Self, ChangesError> {
        let name = BaseBranch::new(name)?;
        Ok(Self {
            pushed: Revision::new(format!("refs/remotes/origin/{name}"))?,
            local: Revision::new(format!("refs/heads/{name}"))?,
        })
    }

    pub(crate) fn pushed(&self) -> &Revision {
        &self.pushed
    }

    pub(crate) fn local(&self) -> &Revision {
        &self.local
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_the_remote_tracking_ref_and_the_local_branch() {
        let branch = RemoteBranch::new("feature/login").expect("valid");
        assert_eq!(
            branch.pushed().as_str(),
            "refs/remotes/origin/feature/login"
        );
        assert_eq!(branch.local().as_str(), "refs/heads/feature/login");
    }

    #[test]
    fn refuses_what_is_no_branch_name() {
        for name in ["", "-x", "a b", "a..b", "a:b"] {
            assert_eq!(
                RemoteBranch::new(name),
                Err(ChangesError::InvalidBranchName(name.to_owned()))
            );
        }
    }
}
