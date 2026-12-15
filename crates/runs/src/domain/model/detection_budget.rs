use std::collections::BTreeSet;

use crate::domain::types::detection_limit::DetectionLimit;

/// What is left of each `DetectionLimit` while one worktree's files are read, and the limits that
/// were reached.
#[derive(Debug)]
pub struct DetectionBudget {
    left: [usize; DetectionLimit::COUNT],
    reached: BTreeSet<DetectionLimit>,
}

impl Default for DetectionBudget {
    fn default() -> Self {
        let mut budget = Self {
            left: [0; DetectionLimit::COUNT],
            reached: BTreeSet::new(),
        };
        for limit in [
            DetectionLimit::Packages,
            DetectionLimit::ManifestBytes,
            DetectionLimit::Runs,
        ] {
            budget.refill(limit);
        }
        budget.start_search();
        budget
    }
}

impl DetectionBudget {
    /// A search for packages starts: what one search may cost is whole again, so one that looked
    /// everywhere leaves the next its own.
    pub fn start_search(&mut self) {
        for limit in [
            DetectionLimit::Folders,
            DetectionLimit::FolderEntries,
            DetectionLimit::GlobSteps,
        ] {
            self.refill(limit);
        }
    }

    /// One more of `limit`; `None` (and the limit is reached) when none is left.
    #[must_use]
    pub fn take(&mut self, limit: DetectionLimit) -> Option<()> {
        self.check(limit)?;
        self.spend(limit, 1);
        Some(())
    }

    /// Whether any of `limit` is left; `None` (and the limit is reached) when not.
    #[must_use]
    pub fn check(&mut self, limit: DetectionLimit) -> Option<()> {
        if self.left[limit as usize] == 0 {
            self.reach(limit);
            return None;
        }
        Some(())
    }

    /// `amount` of `limit` is used, which is known only afterwards: it may be more than was left.
    pub fn spend(&mut self, limit: DetectionLimit, amount: usize) {
        let left = &mut self.left[limit as usize];
        *left = left.saturating_sub(amount);
    }

    /// Something was left out because of `limit`.
    pub fn reach(&mut self, limit: DetectionLimit) {
        self.reached.insert(limit);
    }

    pub fn reached(&self) -> impl Iterator<Item = DetectionLimit> + '_ {
        self.reached.iter().copied()
    }

    fn refill(&mut self, limit: DetectionLimit) {
        self.left[limit as usize] = limit.allowed();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_limit_is_reached_by_the_first_one_over_it() {
        let mut budget = DetectionBudget::default();

        for _ in 0..DetectionLimit::Packages.allowed() {
            assert!(budget.take(DetectionLimit::Packages).is_some());
        }
        assert_eq!(budget.reached().count(), 0, "everything fitted");

        assert!(budget.take(DetectionLimit::Packages).is_none());
        assert_eq!(
            budget.reached().collect::<Vec<_>>(),
            [DetectionLimit::Packages]
        );
    }

    #[test]
    fn what_was_read_may_pass_the_limit_once() {
        let mut budget = DetectionBudget::default();

        budget.spend(DetectionLimit::ManifestBytes, usize::MAX);

        assert!(budget.check(DetectionLimit::ManifestBytes).is_none());
    }

    #[test]
    fn each_search_has_its_own_folders_but_packages_are_shared() {
        let mut budget = DetectionBudget::default();
        budget.spend(DetectionLimit::Folders, usize::MAX);
        budget.spend(DetectionLimit::Packages, usize::MAX);

        budget.start_search();

        assert!(budget.take(DetectionLimit::Folders).is_some());
        assert!(budget.take(DetectionLimit::Packages).is_none());
    }
}
