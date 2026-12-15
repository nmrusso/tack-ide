use std::path::{Path, PathBuf};

use shared::Timestamp;

use crate::domain::types::location_source::LocationSource;

/// Where a session's agent works (TECHNICAL.md §3.5 Project, "Following the session"): the
/// folder its CLI is launched and resumed at, the folder its main agent last moved to, the
/// worktree of its project it works on, and what placed it there and when. Only the launch
/// folder is saved: a session read back is at its launch folder.
///
/// Rules:
/// - It works at its launch folder until something moves it elsewhere; moving it to where it
///   already works changes nothing (not even what placed it there, nor when).
/// - Its worktree changes only when it moves into another one, never by moving its folder.
/// - A relaunch (a new CLI session) puts it back at its launch folder, out of its worktree.
/// - Resuming keeps where its main agent's own signals had placed it; otherwise it is back at
///   its launch folder, `Restored`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct SessionPlacement {
    /// Where its CLI is launched and resumed.
    launch_cwd: PathBuf,
    /// Where its current CLI last reported working (a worktree it moved to); `None` until it
    /// reports one.
    reported_cwd: Option<PathBuf>,
    /// The worktree its main agent last moved to; `None` until it moved into one.
    active_worktree: Option<PathBuf>,
    /// What placed it where it works now.
    source: LocationSource,
    /// When it was placed there.
    located_at: Timestamp,
}

impl SessionPlacement {
    /// Launched (created) at `cwd` at `at`.
    pub(crate) fn launched(cwd: PathBuf, at: Timestamp) -> Self {
        Self::at_launch(cwd, LocationSource::Launched, at)
    }

    /// Brought back by the app at `cwd`, as of `at`: whatever had moved it before is forgotten.
    pub(crate) fn restored(cwd: PathBuf, at: Timestamp) -> Self {
        Self::at_launch(cwd, LocationSource::Restored, at)
    }

    const fn at_launch(cwd: PathBuf, source: LocationSource, at: Timestamp) -> Self {
        Self {
            launch_cwd: cwd,
            reported_cwd: None,
            active_worktree: None,
            source,
            located_at: at,
        }
    }

    /// Where its CLI is launched and resumed.
    pub(crate) fn launch_cwd(&self) -> &Path {
        &self.launch_cwd
    }

    /// Where its agent works now: the folder it last moved to, else its launch folder.
    pub(crate) fn current_cwd(&self) -> &Path {
        self.reported_cwd.as_deref().unwrap_or(&self.launch_cwd)
    }

    /// The worktree of its project its main agent last moved to.
    pub(crate) fn active_worktree(&self) -> Option<&Path> {
        self.active_worktree.as_deref()
    }

    /// What placed it where it works now.
    pub(crate) const fn source(&self) -> &LocationSource {
        &self.source
    }

    /// When it was placed where it works now.
    pub(crate) const fn located_at(&self) -> Timestamp {
        self.located_at
    }

    /// It works in `cwd` now, as `source` says, since `at`; `false` (nothing changes) when it
    /// already did.
    pub(crate) fn move_to(&mut self, cwd: &Path, source: LocationSource, at: Timestamp) -> bool {
        if cwd == self.current_cwd() {
            return false;
        }
        self.reported_cwd = Some(cwd.to_path_buf());
        self.source = source;
        self.located_at = at;
        true
    }

    /// Its main agent moved into `worktree`; `false` (nothing changes) when it already was its
    /// worktree.
    pub(crate) fn enter_worktree(&mut self, worktree: &Path) -> bool {
        if self.active_worktree.as_deref() == Some(worktree) {
            return false;
        }
        self.active_worktree = Some(worktree.to_path_buf());
        true
    }

    /// A new CLI session was launched at `at`: back at its launch folder, out of its worktree.
    pub(crate) fn relaunch(&mut self, at: Timestamp) {
        self.back_at_launch(LocationSource::Launched, at);
    }

    /// Its CLI session resumed at `at`: where its main agent had placed it, else back at its
    /// launch folder.
    pub(crate) fn resume(&mut self, at: Timestamp) {
        if !self.source.is_its_agents_own() {
            self.back_at_launch(LocationSource::Restored, at);
        }
    }

    fn back_at_launch(&mut self, source: LocationSource, at: Timestamp) {
        self.reported_cwd = None;
        self.active_worktree = None;
        self.source = source;
        self.located_at = at;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const AT: Timestamp = Timestamp::from_millis(1_000);
    const LATER: Timestamp = Timestamp::from_millis(2_000);
    const LAUNCH: &str = "/work/app";
    const WORKTREE: &str = "/work/app/.claude/worktrees/x";

    fn by_agent(tool: &str) -> LocationSource {
        LocationSource::Agent {
            tool: Some(tool.to_owned()),
        }
    }

    fn launched() -> SessionPlacement {
        SessionPlacement::launched(PathBuf::from(LAUNCH), AT)
    }

    fn moved_by_its_agent() -> SessionPlacement {
        let mut placement = launched();
        assert!(placement.move_to(Path::new(WORKTREE), by_agent("EnterWorktree"), AT));
        assert!(placement.enter_worktree(Path::new(WORKTREE)));
        placement
    }

    #[test]
    fn a_launched_placement_works_at_its_launch_folder() {
        let placement = launched();

        assert_eq!(placement.launch_cwd(), Path::new(LAUNCH));
        assert_eq!(placement.current_cwd(), Path::new(LAUNCH));
        assert_eq!(placement.active_worktree(), None);
        assert_eq!(placement.source(), &LocationSource::Launched);
        assert_eq!(placement.located_at(), AT);
    }

    #[test]
    fn a_restored_placement_works_at_its_launch_folder() {
        let placement = SessionPlacement::restored(PathBuf::from(LAUNCH), LATER);

        assert_eq!(placement.current_cwd(), Path::new(LAUNCH));
        assert_eq!(placement.active_worktree(), None);
        assert_eq!(placement.source(), &LocationSource::Restored);
        assert_eq!(placement.located_at(), LATER);
    }

    #[test]
    fn moving_records_the_folder_what_moved_it_and_when_but_keeps_the_launch_folder() {
        let mut placement = launched();

        assert!(placement.move_to(Path::new(WORKTREE), LocationSource::ProcessDirectory, LATER));

        assert_eq!(placement.current_cwd(), Path::new(WORKTREE));
        assert_eq!(placement.launch_cwd(), Path::new(LAUNCH));
        assert_eq!(placement.source(), &LocationSource::ProcessDirectory);
        assert_eq!(placement.located_at(), LATER);
        assert_eq!(
            placement.active_worktree(),
            None,
            "its folder is not its worktree"
        );
    }

    #[test]
    fn moving_to_where_it_already_works_changes_nothing() {
        let mut placement = moved_by_its_agent();
        let before = placement.clone();

        assert!(!placement.move_to(Path::new(WORKTREE), by_agent("Read"), LATER));
        assert_eq!(placement, before);

        let mut at_launch = launched();
        let before = at_launch.clone();
        assert!(!at_launch.move_to(Path::new(LAUNCH), by_agent("Bash"), LATER));
        assert_eq!(at_launch, before);
    }

    #[test]
    fn moving_back_to_its_launch_folder_is_a_move() {
        let mut placement = moved_by_its_agent();

        assert!(placement.move_to(Path::new(LAUNCH), by_agent("ExitWorktree"), LATER));
        assert_eq!(placement.current_cwd(), Path::new(LAUNCH));
        assert_eq!(placement.source(), &by_agent("ExitWorktree"));
    }

    #[test]
    fn entering_a_worktree_changes_it_once_and_does_not_move_its_folder() {
        let mut placement = launched();

        assert!(placement.enter_worktree(Path::new(WORKTREE)));
        assert!(
            !placement.enter_worktree(Path::new(WORKTREE)),
            "already there"
        );
        assert_eq!(placement.active_worktree(), Some(Path::new(WORKTREE)));
        assert_eq!(placement.current_cwd(), Path::new(LAUNCH));
        assert_eq!(placement.source(), &LocationSource::Launched);
        assert!(placement.enter_worktree(Path::new(LAUNCH)));
    }

    #[test]
    fn a_relaunch_puts_it_back_at_its_launch_folder_out_of_its_worktree() {
        let mut placement = moved_by_its_agent();

        placement.relaunch(LATER);

        assert_eq!(placement.current_cwd(), Path::new(LAUNCH));
        assert_eq!(placement.active_worktree(), None);
        assert_eq!(placement.source(), &LocationSource::Launched);
        assert_eq!(placement.located_at(), LATER);
    }

    #[test]
    fn resuming_keeps_where_its_own_agent_placed_it() {
        for source in [by_agent("EnterWorktree"), LocationSource::ProcessDirectory] {
            let mut placement = launched();
            placement.move_to(Path::new(WORKTREE), source, AT);
            placement.enter_worktree(Path::new(WORKTREE));
            let before = placement.clone();

            placement.resume(LATER);

            assert_eq!(placement, before);
        }
    }

    #[test]
    fn resuming_where_the_app_placed_it_is_back_at_its_launch_folder_restored() {
        for mut placement in [
            launched(),
            SessionPlacement::restored(PathBuf::from(LAUNCH), AT),
        ] {
            placement.enter_worktree(Path::new(WORKTREE));

            placement.resume(LATER);

            assert_eq!(placement.current_cwd(), Path::new(LAUNCH));
            assert_eq!(placement.active_worktree(), None);
            assert_eq!(placement.source(), &LocationSource::Restored);
            assert_eq!(placement.located_at(), LATER);
        }
    }
}
