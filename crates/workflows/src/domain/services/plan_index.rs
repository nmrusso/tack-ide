//! The index of plans across a repository's working trees: every worktree carries copies of the
//! plans it inherited, so each plan (artifact + path) is shown once, from the working tree that
//! owns it, else the main one, else the first where it was found.

use std::collections::BTreeMap;
use std::collections::btree_map::Entry;

use crate::domain::types::plan_candidate::PlanCandidate;

/// The plans found so far, one candidate each (the copies that lost are not kept).
#[derive(Debug, Default)]
pub(crate) struct PlanIndex {
    /// By path and artifact.
    plans: BTreeMap<(String, String), PlanCandidate>,
}

impl PlanIndex {
    /// Keeps `candidate` if it is the best copy of its plan so far; a plan not seen before only
    /// when `has_room` says so (asked once per plan).
    pub(crate) fn add(
        &mut self,
        candidate: PlanCandidate,
        has_room: impl FnOnce(&PlanCandidate) -> bool,
    ) {
        let key = (candidate.path.clone(), candidate.artifact_id.clone());
        match self.plans.entry(key) {
            Entry::Occupied(mut kept) => {
                if rank(&candidate) < rank(kept.get()) {
                    kept.insert(candidate);
                }
            }
            Entry::Vacant(place) => {
                if has_room(&candidate) {
                    place.insert(candidate);
                }
            }
        }
    }

    /// One candidate per plan, ordered by path.
    pub(crate) fn into_plans(self) -> impl Iterator<Item = PlanCandidate> {
        self.plans.into_values()
    }
}

/// Lower is better: owned, then main, then the earliest working tree.
fn rank(candidate: &PlanCandidate) -> (bool, bool, usize) {
    (!candidate.owned, !candidate.is_main, candidate.worktree)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn found(path: &str, worktree: usize, is_main: bool, owned: bool) -> PlanCandidate {
        PlanCandidate {
            artifact_id: "plan".to_owned(),
            path: path.to_owned(),
            worktree,
            is_main,
            owned,
            ticket: None,
        }
    }

    fn pick(candidates: Vec<PlanCandidate>) -> Vec<PlanCandidate> {
        let mut index = PlanIndex::default();
        for candidate in candidates {
            index.add(candidate, |_| true);
        }
        index.into_plans().collect()
    }

    #[test]
    fn without_room_only_the_plans_already_known_are_improved() {
        let mut index = PlanIndex::default();
        index.add(found("a/PLAN.md", 0, true, false), |_| true);
        index.add(found("a/PLAN.md", 1, false, true), |_| false);
        index.add(found("b/PLAN.md", 1, false, true), |_| false);
        assert_eq!(
            index.into_plans().collect::<Vec<_>>(),
            vec![found("a/PLAN.md", 1, false, true)]
        );
    }

    #[test]
    fn the_owning_worktree_wins_over_the_main_copy() {
        let picked = pick(vec![
            found(".CHANGELOG/A/PLAN.md", 0, true, false),
            found(".CHANGELOG/A/PLAN.md", 1, false, true),
            found(".CHANGELOG/A/PLAN.md", 2, false, false),
        ]);
        assert_eq!(picked, vec![found(".CHANGELOG/A/PLAN.md", 1, false, true)]);
    }

    #[test]
    fn without_an_owner_the_main_copy_wins() {
        let picked = pick(vec![
            found(".CHANGELOG/old/PLAN.md", 2, false, false),
            found(".CHANGELOG/old/PLAN.md", 0, true, false),
        ]);
        assert_eq!(
            picked,
            vec![found(".CHANGELOG/old/PLAN.md", 0, true, false)]
        );
    }

    #[test]
    fn otherwise_the_first_worktree_wins() {
        let picked = pick(vec![
            found(".CHANGELOG/x/PLAN.md", 3, false, false),
            found(".CHANGELOG/x/PLAN.md", 2, false, false),
        ]);
        assert_eq!(picked, vec![found(".CHANGELOG/x/PLAN.md", 2, false, false)]);
    }

    #[test]
    fn keeps_one_entry_per_plan_ordered_by_path() {
        let picked = pick(vec![
            found(".CHANGELOG/b/PLAN.md", 0, true, false),
            found(".CHANGELOG/a/PLAN.md", 0, true, false),
            found(".CHANGELOG/b/PLAN.md", 1, false, true),
        ]);
        let paths: Vec<_> = picked.iter().map(|plan| plan.path.as_str()).collect();
        assert_eq!(paths, vec![".CHANGELOG/a/PLAN.md", ".CHANGELOG/b/PLAN.md"]);
    }
}
