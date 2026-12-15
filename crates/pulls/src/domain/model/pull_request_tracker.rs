use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::path::{Path, PathBuf};
use std::time::Duration;

use shared::Timestamp;

use crate::domain::events::pull_request_changed::PullRequestChanged;
use crate::domain::model::branch_key::BranchKey;
use crate::domain::model::branch_pull_request::BranchPullRequest;
use crate::domain::model::host_backoff::{HostBackoff, after};
use crate::domain::model::pull_request_status::PullRequestStatus;
use crate::domain::types::checks_state::ChecksState;
use crate::domain::types::host_answer::HostAnswer;
use crate::domain::types::host_availability::HostAvailability;
use crate::domain::types::work_state::WorkState;

/// The worktrees sessions and subagents work in, the branch each one is on, and what the host
/// said about each branch's pull request.
///
/// Rules:
/// - The repository's default branch is never asked about (its worktrees stay tracked: they
///   may move to another branch).
/// - The host is asked once per branch (`BranchKey`), whatever the number of worktrees on it,
///   and never twice at the same time for the same branch (`begin_fetch`).
/// - A tracked branch is asked again every `POLL_EVERY`; a git change in its repository
///   (refs, `HEAD`: a push, a commit, a fetch) asks again `AFTER_GIT_CHANGE` later, but never
///   sooner than `GIT_CHANGE_SPACING` after the last time.
/// - A worktree that lands on a branch makes that branch due at once.
/// - A branch nobody works on any more (every worktree on it is `Finished`) is asked about once
///   more soon after the work ended (a pull request is often its last step), then every
///   `POLL_FINISHED_EVERY` — at the usual pace while its checks run — until its pull request is
///   merged or closed. What happens in its repository is then somebody else's: it asks nothing.
/// - A worktree whose branch cannot be read any more (it was removed) keeps the one it was on.
/// - After the host refuses for too many requests, nothing is asked until the backoff ends.
/// - A change is announced when what is known changes, or when the worktrees on the branch do.
#[derive(Debug, Default)]
pub struct PullRequestTracker {
    worktrees: BTreeMap<PathBuf, TrackedWorktree>,
    branches: HashMap<BranchKey, BranchEntry>,
    backoff: HostBackoff,
}

/// A worktree some session or subagent works in.
#[derive(Debug, Clone)]
struct TrackedWorktree {
    repository: PathBuf,
    /// `None`: detached `HEAD` (no pull request to look for).
    branch: Option<String>,
    /// Its repository's default branch: no pull request is looked for on it.
    default_branch: Option<String>,
    /// Its `HEAD` moved: the branch must be read again.
    branch_stale: bool,
    work: WorkState,
}

impl TrackedWorktree {
    /// The branch to ask about: none when detached or on the default branch.
    fn key(&self) -> Option<BranchKey> {
        self.branch
            .as_ref()
            .filter(|branch| self.default_branch.as_ref() != Some(*branch))
            .map(|branch| BranchKey::new(self.repository.clone(), branch.clone()))
    }
}

#[derive(Debug, Default)]
struct BranchEntry {
    known: Option<Known>,
    attempted_at: Option<Timestamp>,
    due_at: Option<Timestamp>,
    fetching: bool,
    /// The worktrees named by the last announcement.
    announced: Option<Vec<PathBuf>>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct Known {
    status: Option<PullRequestStatus>,
    availability: HostAvailability,
}

impl BranchEntry {
    fn is_fresh(&self, every: Option<Duration>, now: Timestamp) -> bool {
        self.known.is_some() && self.attempted_at.is_some() && !self.is_old(every, now)
    }

    fn is_due(&self, every: Option<Duration>, now: Timestamp) -> bool {
        !self.fetching
            && (self.due_at.is_some_and(|due| due <= now)
                || self.attempted_at.is_none()
                || self.is_old(every, now))
    }

    /// Whether it was asked about longer than `every` ago (`None`: that never makes it old).
    fn is_old(&self, every: Option<Duration>, now: Timestamp) -> bool {
        self.attempted_at
            .zip(every)
            .is_some_and(|(at, every)| after(at, every) <= now)
    }

    /// How often it is asked about once nobody works on it; `None`: never again.
    fn finished_pace(&self) -> Option<Duration> {
        match self.known.as_ref().and_then(|known| known.status.as_ref()) {
            Some(status) if !status.is_open() => None,
            Some(status) if status.checks_summary().state() == ChecksState::Pending => {
                Some(PullRequestTracker::POLL_EVERY)
            }
            _ => Some(PullRequestTracker::POLL_FINISHED_EVERY),
        }
    }

    /// When it can be asked about again after something happened at `now`: soon, but not sooner
    /// than `GIT_CHANGE_SPACING` after the last time.
    fn soon(&self, now: Timestamp) -> Timestamp {
        let soon = after(now, PullRequestTracker::AFTER_GIT_CHANGE);
        self.attempted_at.map_or(soon, |at| {
            soon.max(after(at, PullRequestTracker::GIT_CHANGE_SPACING))
        })
    }

    fn due_no_later_than(&mut self, at: Timestamp) {
        self.due_at = Some(self.due_at.map_or(at, |due| due.min(at)));
    }
}

impl PullRequestTracker {
    /// How often a tracked branch's pull request is asked for.
    pub const POLL_EVERY: Duration = Duration::from_secs(60);
    /// How often it is once every subagent that worked on it ended.
    pub const POLL_FINISHED_EVERY: Duration = Duration::from_secs(5 * 60);
    /// How long after a git change of its repository a branch is asked for again (the push
    /// lands on the host meanwhile).
    pub const AFTER_GIT_CHANGE: Duration = Duration::from_secs(2);
    /// The shortest time between two asks a git change triggers (agents commit often).
    pub const GIT_CHANGE_SPACING: Duration = Duration::from_secs(10);

    /// The roots of the tracked worktrees.
    pub fn tracked_roots(&self) -> Vec<PathBuf> {
        self.worktrees.keys().cloned().collect()
    }

    /// Some session or subagent works (or worked, by `work`) in the worktree at `root` of
    /// `repository`, on `branch` (`None`: detached); `default_branch` is its repository's.
    /// Tracking it again only updates its branches and `work`.
    pub fn track(
        &mut self,
        root: &Path,
        repository: &Path,
        branch: Option<String>,
        default_branch: Option<String>,
        work: WorkState,
        now: Timestamp,
    ) {
        self.worktrees.insert(
            root.to_path_buf(),
            TrackedWorktree {
                repository: repository.to_path_buf(),
                branch: None,
                default_branch,
                branch_stale: false,
                work,
            },
        );
        self.branch_found(root, branch, now);
    }

    /// The work in the worktree at `root` is `work` now; whether that is news. Work that ended
    /// has its branch asked about once more soon, unless its pull request is merged or closed;
    /// work that started again has its branch read again (its `HEAD` was not followed meanwhile).
    pub fn work_is(&mut self, root: &Path, work: WorkState, now: Timestamp) -> bool {
        let Some(worktree) = self.worktrees.get_mut(root) else {
            return false;
        };
        if worktree.work == work {
            return false;
        }
        worktree.work = work;
        if work.is_active() {
            worktree.branch_stale = true;
            return true;
        }
        if let Some(key) = worktree.key() {
            let entry = self.branches.entry(key).or_default();
            if entry.finished_pace().is_some() {
                entry.due_no_later_than(entry.soon(now));
            }
        }
        true
    }

    /// Nobody works in the worktree at `root` any more.
    pub fn untrack(&mut self, root: &Path) {
        self.worktrees.remove(root);
    }

    /// The `HEAD` of the worktree at `root` moved: its branch must be read again
    /// (`stale_branches`, then `branch_found`).
    pub fn head_moved(&mut self, root: &Path) {
        if let Some(worktree) = self.worktrees.get_mut(root) {
            worktree.branch_stale = true;
        }
    }

    /// The tracked worktrees whose branch must be read again.
    pub fn stale_branches(&self) -> Vec<PathBuf> {
        self.worktrees
            .iter()
            .filter(|(_, worktree)| worktree.branch_stale)
            .map(|(root, _)| root.clone())
            .collect()
    }

    /// The branch of the worktree at `root` could not be read (it was removed): the one it was
    /// on is kept.
    pub fn branch_unreadable(&mut self, root: &Path) {
        if let Some(worktree) = self.worktrees.get_mut(root) {
            worktree.branch_stale = false;
        }
    }

    /// The tracked worktree `folder` is in, with the branch looked up for it; `None` when it is
    /// in none, or in one with no branch to look up.
    pub fn branch_at(&self, folder: &Path) -> Option<(BranchKey, PathBuf)> {
        let root = folder
            .ancestors()
            .find(|ancestor| self.worktrees.contains_key(*ancestor))?;
        let key = self.worktrees.get(root)?.key()?;
        Some((key, root.to_path_buf()))
    }

    /// The worktree at `root` is on `branch` (`None`: detached). Landing on a branch makes it
    /// due at once.
    pub fn branch_found(&mut self, root: &Path, branch: Option<String>, now: Timestamp) {
        let Some(worktree) = self.worktrees.get_mut(root) else {
            return;
        };
        worktree.branch_stale = false;
        if worktree.branch == branch {
            return;
        }
        worktree.branch = branch;
        if let Some(key) = worktree.key() {
            self.branches.entry(key).or_default().due_no_later_than(now);
        }
    }

    /// The refs or a `HEAD` of `repository` changed at `now`: its branches someone works on are
    /// asked for again soon.
    pub fn git_changed(&mut self, repository: &Path, now: Timestamp) {
        for key in self.tracked_keys() {
            if !key.is_in(repository) || !self.is_worked_on(&key) {
                continue;
            }
            let entry = self.branches.entry(key).or_default();
            entry.due_no_later_than(entry.soon(now));
        }
    }

    /// Whether some worktree on `key` has active work.
    fn is_worked_on(&self, key: &BranchKey) -> bool {
        self.worktrees
            .values()
            .any(|worktree| worktree.work.is_active() && worktree.key().as_ref() == Some(key))
    }

    /// How often `key` is asked about; `None`: not any more. A branch only asked about, tracked
    /// by no worktree, goes by the usual pace.
    fn pace(&self, key: &BranchKey) -> Option<Duration> {
        if self.is_worked_on(key) || self.worktrees_on(key).is_empty() {
            return Some(Self::POLL_EVERY);
        }
        self.branches
            .get(key)
            .map_or(Some(Self::POLL_FINISHED_EVERY), BranchEntry::finished_pace)
    }

    /// The branches some tracked worktree is on.
    pub fn tracked_keys(&self) -> BTreeSet<BranchKey> {
        self.worktrees
            .values()
            .filter_map(TrackedWorktree::key)
            .collect()
    }

    /// The tracked worktrees on `key`, by root.
    pub fn worktrees_on(&self, key: &BranchKey) -> Vec<PathBuf> {
        self.worktrees
            .iter()
            .filter(|(_, worktree)| worktree.key().as_ref() == Some(key))
            .map(|(root, _)| root.clone())
            .collect()
    }

    /// The tracked branches to ask the host about at `now`, each with a worktree to ask from;
    /// none while the host is left alone.
    pub fn due(&self, now: Timestamp) -> Vec<(BranchKey, PathBuf)> {
        if self.is_backing_off(now) {
            return Vec::new();
        }
        self.tracked_keys()
            .into_iter()
            .filter(|key| {
                let every = self.pace(key);
                self.branches
                    .get(key)
                    .is_none_or(|entry| entry.is_due(every, now))
            })
            .filter_map(|key| {
                let worktree = self.worktrees_on(&key).into_iter().next()?;
                Some((key, worktree))
            })
            .collect()
    }

    /// Whether the host must not be asked at `now` (it refused for too many requests).
    pub fn is_backing_off(&self, now: Timestamp) -> bool {
        self.backoff.is_active(now)
    }

    /// Whether what is known about `key` is recent enough for how often it is asked about.
    pub fn is_fresh(&self, key: &BranchKey, now: Timestamp) -> bool {
        self.branches
            .get(key)
            .is_some_and(|entry| entry.is_fresh(self.pace(key), now))
    }

    pub fn is_fetching(&self, key: &BranchKey) -> bool {
        self.branches.get(key).is_some_and(|entry| entry.fetching)
    }

    /// The host is about to be asked about `key`; `false` when it already is (ask once).
    pub fn begin_fetch(&mut self, key: &BranchKey) -> bool {
        let entry = self.branches.entry(key.clone()).or_default();
        if entry.fetching {
            return false;
        }
        entry.fetching = true;
        true
    }

    /// The host was not asked about `key` after all (it is left alone).
    pub fn cancel_fetch(&mut self, key: &BranchKey) {
        if let Some(entry) = self.branches.get_mut(key) {
            entry.fetching = false;
        }
    }

    /// The host answered `answer` about `key` at `now`. `Some` when that is news: what is known
    /// changed, or the worktrees on the branch did since the last announcement.
    pub fn finish_fetch(
        &mut self,
        key: &BranchKey,
        answer: HostAnswer,
        now: Timestamp,
    ) -> Option<PullRequestChanged> {
        let known = match answer {
            HostAnswer::PullRequest(status) => Some(Known {
                status: Some(*status),
                availability: HostAvailability::Ok,
            }),
            HostAnswer::NoPullRequest => Some(Known {
                status: None,
                availability: HostAvailability::Ok,
            }),
            HostAnswer::Unavailable(availability) => Some(Known {
                status: None,
                availability,
            }),
            HostAnswer::RateLimited => {
                self.backoff.refused(now);
                None
            }
            HostAnswer::Failed(_) => None,
        };
        if known.is_some() {
            self.backoff.answered();
        }
        let worktrees = self.worktrees_on(key);
        let entry = self.branches.entry(key.clone()).or_default();
        entry.fetching = false;
        entry.attempted_at = Some(now);
        entry.due_at = None;
        let changed = match known {
            Some(known) if entry.known.as_ref() != Some(&known) => {
                entry.known = Some(known);
                true
            }
            _ => false,
        };
        let moved = entry.known.is_some() && entry.announced.as_ref() != Some(&worktrees);
        if !changed && !moved {
            return None;
        }
        entry.announced = Some(worktrees);
        self.snapshot(key)
            .map(|pull_request| PullRequestChanged { pull_request })
    }

    /// What is known about `key`; `None` before the host answered once.
    pub fn snapshot(&self, key: &BranchKey) -> Option<BranchPullRequest> {
        let known = self.branches.get(key)?.known.as_ref()?;
        Some(BranchPullRequest {
            key: key.clone(),
            worktrees: self.worktrees_on(key),
            status: known.status.clone(),
            availability: known.availability,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::model::pull_request_check::PullRequestCheck;
    use crate::domain::types::check_state::CheckState;
    use crate::domain::types::mergeable::Mergeable;
    use crate::domain::types::pull_request_state::PullRequestState;

    const REPO: &str = "/work/app/.git";
    const MAIN: &str = "/work/app";
    const FEATURE: &str = "/work/app/.claude/worktrees/login";
    const T0: Timestamp = Timestamp::from_millis(1_000_000);

    fn at(seconds: u64) -> Timestamp {
        after(T0, Duration::from_secs(seconds))
    }

    fn key(branch: &str) -> BranchKey {
        BranchKey::new(REPO, branch)
    }

    fn status(number: u32) -> HostAnswer {
        HostAnswer::PullRequest(Box::new(PullRequestStatus {
            number,
            title: "Add login".to_owned(),
            url: format!("https://github.com/acme/app/pull/{number}"),
            state: PullRequestState::Open,
            is_draft: false,
            head_branch: "login".to_owned(),
            base_branch: "main".to_owned(),
            head_commit: None,
            checks: Vec::new(),
            review_decision: None,
            unresolved_threads: None,
            mergeable: Mergeable::Unknown,
            updated_at: None,
        }))
    }

    fn tracker_on(worktrees: &[(&str, &str)]) -> PullRequestTracker {
        let mut tracker = PullRequestTracker::default();
        for (root, branch) in worktrees {
            tracker.track(
                Path::new(root),
                Path::new(REPO),
                Some((*branch).to_owned()),
                None,
                WorkState::Active,
                T0,
            );
        }
        tracker
    }

    fn fetch(tracker: &mut PullRequestTracker, branch: &str, answer: HostAnswer, now: Timestamp) {
        assert!(tracker.begin_fetch(&key(branch)));
        tracker.finish_fetch(&key(branch), answer, now);
    }

    fn due_branches(tracker: &PullRequestTracker, now: Timestamp) -> Vec<String> {
        tracker
            .due(now)
            .into_iter()
            .map(|(key, _)| key.branch().to_owned())
            .collect()
    }

    #[test]
    fn worktrees_on_the_same_branch_are_asked_about_once() {
        let tracker = tracker_on(&[(MAIN, "login"), (FEATURE, "login")]);
        let due = tracker.due(T0);
        assert_eq!(due, [(key("login"), PathBuf::from(MAIN))]);
        assert_eq!(
            tracker.worktrees_on(&key("login")),
            [PathBuf::from(MAIN), PathBuf::from(FEATURE)]
        );
    }

    #[test]
    fn a_worktree_on_the_default_branch_is_not_asked_about() {
        let mut tracker = PullRequestTracker::default();
        tracker.track(
            Path::new(MAIN),
            Path::new(REPO),
            Some("main".to_owned()),
            Some("main".to_owned()),
            WorkState::Active,
            T0,
        );
        assert!(tracker.due(T0).is_empty());
        assert!(tracker.tracked_keys().is_empty());
        assert_eq!(tracker.tracked_roots(), [PathBuf::from(MAIN)]);
    }

    #[test]
    fn leaving_the_default_branch_is_asked_about_and_coming_back_is_not() {
        let mut tracker = PullRequestTracker::default();
        tracker.track(
            Path::new(MAIN),
            Path::new(REPO),
            Some("main".to_owned()),
            Some("main".to_owned()),
            WorkState::Active,
            T0,
        );
        tracker.branch_found(Path::new(MAIN), Some("login".to_owned()), T0);
        assert_eq!(due_branches(&tracker, T0), ["login"]);

        tracker.branch_found(Path::new(MAIN), Some("main".to_owned()), at(1));
        assert!(due_branches(&tracker, at(600)).is_empty());
    }

    #[test]
    fn a_detached_worktree_has_no_branch_to_ask_about() {
        let mut tracker = PullRequestTracker::default();
        tracker.track(
            Path::new(MAIN),
            Path::new(REPO),
            None,
            None,
            WorkState::Active,
            T0,
        );
        assert!(tracker.due(T0).is_empty());
    }

    #[test]
    fn a_branch_being_fetched_is_not_fetched_again_nor_due() {
        let mut tracker = tracker_on(&[(MAIN, "login")]);
        assert!(tracker.begin_fetch(&key("login")));
        assert!(!tracker.begin_fetch(&key("login")));
        assert!(tracker.is_fetching(&key("login")));
        assert!(tracker.due(T0).is_empty());
        tracker.cancel_fetch(&key("login"));
        assert!(!tracker.is_fetching(&key("login")));
    }

    #[test]
    fn a_tracked_branch_is_due_again_a_minute_after_it_was_asked_about() {
        let mut tracker = tracker_on(&[(MAIN, "login")]);
        fetch(&mut tracker, "login", status(7), T0);
        assert!(due_branches(&tracker, at(59)).is_empty());
        assert!(tracker.is_fresh(&key("login"), at(59)));
        assert_eq!(due_branches(&tracker, at(60)), ["login"]);
        assert!(!tracker.is_fresh(&key("login"), at(60)));
    }

    #[test]
    fn an_untracked_branch_is_never_due() {
        let mut tracker = tracker_on(&[(MAIN, "login")]);
        fetch(&mut tracker, "login", status(7), T0);
        tracker.untrack(Path::new(MAIN));
        assert!(due_branches(&tracker, at(600)).is_empty());
        assert!(tracker.snapshot(&key("login")).is_some());
    }

    #[test]
    fn a_git_change_asks_again_soon_but_not_sooner_than_the_spacing() {
        let mut tracker = tracker_on(&[(MAIN, "login")]);
        fetch(&mut tracker, "login", status(7), T0);
        tracker.git_changed(Path::new(REPO), at(1));
        assert!(due_branches(&tracker, at(9)).is_empty());
        assert_eq!(due_branches(&tracker, at(10)), ["login"]);

        fetch(&mut tracker, "login", status(7), at(30));
        tracker.git_changed(Path::new(REPO), at(45));
        assert!(due_branches(&tracker, at(46)).is_empty());
        assert_eq!(due_branches(&tracker, at(47)), ["login"]);
    }

    #[test]
    fn a_git_change_in_another_repository_changes_nothing() {
        let mut tracker = tracker_on(&[(MAIN, "login")]);
        fetch(&mut tracker, "login", status(7), T0);
        tracker.git_changed(Path::new("/elsewhere/.git"), at(1));
        assert!(due_branches(&tracker, at(30)).is_empty());
    }

    #[test]
    fn a_moved_head_is_read_again_and_landing_on_a_branch_makes_it_due() {
        let mut tracker = tracker_on(&[(MAIN, "login")]);
        fetch(&mut tracker, "login", status(7), T0);
        tracker.head_moved(Path::new(MAIN));
        assert_eq!(tracker.stale_branches(), [PathBuf::from(MAIN)]);

        tracker.branch_found(Path::new(MAIN), Some("signup".to_owned()), at(5));

        assert!(tracker.stale_branches().is_empty());
        assert_eq!(due_branches(&tracker, at(5)), ["signup"]);
        assert!(tracker.worktrees_on(&key("login")).is_empty());
    }

    #[test]
    fn joining_a_known_branch_makes_it_due_and_its_next_answer_names_the_worktrees() {
        let mut tracker = tracker_on(&[(MAIN, "login")]);
        fetch(&mut tracker, "login", status(7), T0);
        tracker.track(
            Path::new(FEATURE),
            Path::new(REPO),
            Some("login".to_owned()),
            None,
            WorkState::Active,
            at(5),
        );
        assert_eq!(due_branches(&tracker, at(5)), ["login"]);

        assert!(tracker.begin_fetch(&key("login")));
        let changed = tracker
            .finish_fetch(&key("login"), status(7), at(5))
            .expect("the worktrees on the branch changed");
        assert_eq!(
            changed.pull_request.worktrees,
            [PathBuf::from(MAIN), PathBuf::from(FEATURE)]
        );
    }

    #[test]
    fn only_news_is_announced() {
        let mut tracker = tracker_on(&[(MAIN, "login")]);
        assert!(tracker.begin_fetch(&key("login")));
        let first = tracker.finish_fetch(&key("login"), status(7), T0);
        assert!(first.is_some());

        assert!(tracker.begin_fetch(&key("login")));
        assert_eq!(tracker.finish_fetch(&key("login"), status(7), at(60)), None);

        assert!(tracker.begin_fetch(&key("login")));
        let gone = tracker
            .finish_fetch(&key("login"), HostAnswer::NoPullRequest, at(120))
            .expect("the pull request is gone");
        assert_eq!(gone.pull_request.status, None);
        assert_eq!(gone.pull_request.availability, HostAvailability::Ok);
    }

    #[test]
    fn an_unavailable_host_is_known_and_announced() {
        let mut tracker = tracker_on(&[(MAIN, "login")]);
        assert!(tracker.begin_fetch(&key("login")));
        let changed = tracker
            .finish_fetch(
                &key("login"),
                HostAnswer::Unavailable(HostAvailability::NotAuthenticated),
                T0,
            )
            .expect("news");
        assert_eq!(
            changed.pull_request.availability,
            HostAvailability::NotAuthenticated
        );
        assert_eq!(changed.pull_request.status, None);
    }

    #[test]
    fn a_failure_keeps_what_was_known_and_waits_for_the_next_poll() {
        let mut tracker = tracker_on(&[(MAIN, "login")]);
        fetch(&mut tracker, "login", status(7), T0);
        assert!(tracker.begin_fetch(&key("login")));
        let failed = tracker.finish_fetch(
            &key("login"),
            HostAnswer::Failed("network".to_owned()),
            at(60),
        );
        assert_eq!(failed, None);
        let known = tracker.snapshot(&key("login")).expect("still known");
        assert!(known.status.is_some());
        assert!(due_branches(&tracker, at(119)).is_empty());
    }

    #[test]
    fn nothing_is_known_before_a_first_answer() {
        let mut tracker = tracker_on(&[(MAIN, "login")]);
        assert!(tracker.begin_fetch(&key("login")));
        let failed = tracker.finish_fetch(&key("login"), HostAnswer::Failed("x".to_owned()), T0);
        assert_eq!(failed, None);
        assert_eq!(tracker.snapshot(&key("login")), None);
        assert!(!tracker.is_fresh(&key("login"), T0));
    }

    #[test]
    fn a_refusal_leaves_the_host_alone_then_an_answer_resumes() {
        let mut tracker = tracker_on(&[(MAIN, "login"), (FEATURE, "signup")]);
        fetch(&mut tracker, "login", HostAnswer::RateLimited, T0);
        assert!(tracker.is_backing_off(at(59)));
        assert!(tracker.due(at(59)).is_empty());
        assert_eq!(due_branches(&tracker, at(60)), ["login", "signup"]);

        fetch(&mut tracker, "login", status(7), at(60));
        assert!(!tracker.is_backing_off(at(60)));
    }

    fn end_work(tracker: &mut PullRequestTracker, root: &str, now: Timestamp) {
        assert!(tracker.work_is(Path::new(root), WorkState::Finished, now));
    }

    /// The pull request #7 with `change` made to it.
    fn status_with(change: impl FnOnce(&mut PullRequestStatus)) -> HostAnswer {
        match status(7) {
            HostAnswer::PullRequest(mut status) => {
                change(&mut status);
                HostAnswer::PullRequest(status)
            }
            other => other,
        }
    }

    #[test]
    fn a_branch_whose_work_ended_is_asked_about_soon_then_every_five_minutes() {
        let mut tracker = tracker_on(&[(FEATURE, "login")]);
        fetch(&mut tracker, "login", HostAnswer::NoPullRequest, T0);

        end_work(&mut tracker, FEATURE, at(20));
        assert!(due_branches(&tracker, at(21)).is_empty());
        assert_eq!(due_branches(&tracker, at(22)), ["login"]);

        fetch(&mut tracker, "login", status(7), at(22));
        assert!(due_branches(&tracker, at(22 + 299)).is_empty());
        assert!(tracker.is_fresh(&key("login"), at(22 + 299)));
        assert_eq!(due_branches(&tracker, at(22 + 300)), ["login"]);
    }

    #[test]
    fn a_branch_whose_work_ended_keeps_the_usual_pace_while_its_checks_run() {
        let mut tracker = tracker_on(&[(FEATURE, "login")]);
        let pending = status_with(|status| {
            status.checks = vec![PullRequestCheck {
                name: "build".to_owned(),
                state: CheckState::Pending,
                conclusion: None,
                url: None,
                started_at: None,
                completed_at: None,
            }];
        });
        fetch(&mut tracker, "login", pending.clone(), T0);
        end_work(&mut tracker, FEATURE, T0);
        fetch(&mut tracker, "login", pending, at(10));

        assert!(due_branches(&tracker, at(69)).is_empty());
        assert_eq!(due_branches(&tracker, at(70)), ["login"]);
    }

    #[test]
    fn a_merged_or_closed_pull_request_nobody_works_on_is_never_asked_about_again() {
        for state in [PullRequestState::Merged, PullRequestState::Closed] {
            let mut tracker = tracker_on(&[(FEATURE, "login")]);
            fetch(
                &mut tracker,
                "login",
                status_with(|status| status.state = state),
                T0,
            );
            assert_eq!(due_branches(&tracker, at(60)), ["login"], "still worked on");

            end_work(&mut tracker, FEATURE, at(1));

            assert!(due_branches(&tracker, at(100_000)).is_empty());
            assert!(tracker.is_fresh(&key("login"), at(100_000)));
            let known = tracker.snapshot(&key("login")).expect("still listed");
            assert_eq!(known.worktrees, [PathBuf::from(FEATURE)]);
        }
    }

    #[test]
    fn a_git_change_asks_nothing_about_a_branch_whose_work_ended() {
        let mut tracker = tracker_on(&[(MAIN, "signup"), (FEATURE, "login")]);
        fetch(&mut tracker, "login", status(7), T0);
        fetch(&mut tracker, "signup", status(8), T0);
        end_work(&mut tracker, FEATURE, T0);
        fetch(&mut tracker, "login", status(7), at(10));

        tracker.git_changed(Path::new(REPO), at(20));

        assert_eq!(due_branches(&tracker, at(22)), ["signup"]);
    }

    #[test]
    fn a_branch_someone_else_still_works_on_keeps_the_usual_pace() {
        let mut tracker = tracker_on(&[(MAIN, "login"), (FEATURE, "login")]);
        fetch(&mut tracker, "login", status(7), T0);
        end_work(&mut tracker, FEATURE, T0);
        fetch(&mut tracker, "login", status(7), at(10));
        assert_eq!(due_branches(&tracker, at(70)), ["login"]);
    }

    #[test]
    fn work_that_starts_again_has_its_branch_read_again_and_the_usual_pace() {
        let mut tracker = tracker_on(&[(FEATURE, "login")]);
        fetch(&mut tracker, "login", status(7), T0);
        end_work(&mut tracker, FEATURE, T0);
        fetch(&mut tracker, "login", status(7), at(10));

        assert!(tracker.work_is(Path::new(FEATURE), WorkState::Active, at(20)));
        assert!(!tracker.work_is(Path::new(FEATURE), WorkState::Active, at(20)));

        assert_eq!(tracker.stale_branches(), [PathBuf::from(FEATURE)]);
        assert!(due_branches(&tracker, at(69)).is_empty());
        assert_eq!(due_branches(&tracker, at(70)), ["login"]);
    }

    #[test]
    fn a_removed_worktree_keeps_the_branch_it_was_on() {
        let mut tracker = tracker_on(&[(FEATURE, "login")]);
        tracker.head_moved(Path::new(FEATURE));
        tracker.branch_unreadable(Path::new(FEATURE));

        assert!(tracker.stale_branches().is_empty());
        assert_eq!(
            tracker.branch_at(&Path::new(FEATURE).join("src")),
            Some((key("login"), PathBuf::from(FEATURE)))
        );
        assert_eq!(tracker.branch_at(Path::new(MAIN)), None);
    }
}
