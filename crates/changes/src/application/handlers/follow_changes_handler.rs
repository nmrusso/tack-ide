use std::sync::{Arc, Mutex};

use shared::MutexExt;

use crate::application::commands::follow_changes_command::FollowChangesCommand;
use crate::application::ports::git::Git;
use crate::application::ports::git_state_watcher::GitStateWatcher;
use crate::application::services::changes_announcer::ChangesAnnouncer;
use crate::domain::model::followed_worktrees::{FollowedWorktrees, Following};
use crate::domain::types::changes_error::ChangesError;

/// Follows the changes of a shown worktree: its git state is watched and every change announces
/// `ChangesUpdated` (`ChangesAnnouncer`). Following one already followed changes nothing (it is
/// the most recent again); past `FollowedWorktrees::CAPACITY` the one shown longest ago stops
/// being followed. Blocking (git, the watcher), never with the followed worktrees locked: the
/// other worktrees' changes are noted meanwhile.
#[derive(Clone)]
pub struct FollowChangesHandler {
    git: Arc<dyn Git>,
    watcher: Arc<dyn GitStateWatcher>,
    followed: Arc<Mutex<FollowedWorktrees>>,
    announcer: ChangesAnnouncer,
}

impl FollowChangesHandler {
    pub(crate) fn new(
        git: Arc<dyn Git>,
        watcher: Arc<dyn GitStateWatcher>,
        followed: Arc<Mutex<FollowedWorktrees>>,
        announcer: ChangesAnnouncer,
    ) -> Self {
        Self {
            git,
            watcher,
            followed,
            announcer,
        }
    }

    pub fn handle(&self, command: FollowChangesCommand) -> Result<(), ChangesError> {
        {
            let mut followed = self.followed.lock_unpoisoned();
            if followed.is_followed(&command.root) {
                followed.follow(&command.root);
                return Ok(());
            }
        }
        // Git may be slow (a cold repository, a login shell resolving it): located without the
        // followed worktrees locked.
        let location = self.git.locate(&command.root)?;
        // Re-checked now that it is locked again: a concurrent follow may have started it.
        {
            let mut followed = self.followed.lock_unpoisoned();
            let Following::Started { evicted } = followed.follow(&location.root) else {
                return Ok(());
            };
            // Under the lock, so a follow of the evicted one starting now watches after this.
            if let Some(evicted) = evicted {
                self.watcher.unwatch(&evicted);
                tracing::info!(root = %evicted.display(), "stopped following a worktree's changes (shown longest ago)");
            }
        }
        // Starting a watch may be slow too (inotify over the git dirs): unlocked as well.
        if let Err(error) = self
            .watcher
            .watch(&location, Arc::new(self.announcer.clone()))
        {
            self.followed.lock_unpoisoned().forget(&location.root);
            return Err(error);
        }
        // Unfollowed while its watch started (evicted, or every worktree released): whoever
        // unfollowed it found nothing to unwatch yet. Unwatched under the lock, so a follow of
        // it starting now watches after this.
        let followed = self.followed.lock_unpoisoned();
        if !followed.is_followed(&location.root) {
            self.watcher.unwatch(&location.root);
            return Ok(());
        }
        drop(followed);
        tracing::info!(root = %location.root.display(), "following a worktree's changes");
        Ok(())
    }
}
