use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use sessions::SessionId;
use shared::{MutexExt, Timestamp};

use crate::application::ports::folder_watch::FolderWatch;
use crate::domain::types::document_session::DocumentSession;

/// A change is told a moment after it happened: one of a turn that just ended is still its own.
const AFTER_A_TURN: Duration = Duration::from_secs(2);

/// The folders of the Codex sessions that run, each followed while its CLI does: Codex does not
/// say which files it writes, so what changes in its folder during a turn is taken as its own.
///
/// The lock is never held while a folder is held or let go: holding one walks its tree, and the
/// changes of every other folder, and the app's exit, would wait for it.
#[derive(Clone)]
pub(crate) struct FollowedFolders {
    watch: Arc<dyn FolderWatch>,
    followed: Arc<Mutex<HashMap<SessionId, Followed>>>,
    next_ticket: Arc<AtomicU64>,
}

struct Followed {
    /// The folder as the session names it.
    folder: PathBuf,
    hold: Hold,
    turn: Turn,
}

enum Hold {
    /// Its hold has not ended; the ticket tells it from any other.
    Starting(u64),
    /// The canonical root its changes name.
    Root(PathBuf),
}

impl Followed {
    fn root(&self) -> Option<&Path> {
        match &self.hold {
            Hold::Starting(_) => None,
            Hold::Root(root) => Some(root),
        }
    }

    fn is_starting(&self, ticket: u64) -> bool {
        matches!(self.hold, Hold::Starting(own) if own == ticket)
    }
}

/// Where its agent is in its work.
#[derive(Clone, Copy)]
enum Turn {
    Working,
    EndedAt(Timestamp),
    None,
}

impl Turn {
    fn next(self, working: bool, now: Timestamp) -> Self {
        match self {
            _ if working => Self::Working,
            Self::Working => Self::EndedAt(now),
            ended => ended,
        }
    }

    fn covers(self, now: Timestamp) -> bool {
        match self {
            Self::Working => true,
            Self::EndedAt(at) => now.saturating_duration_since(at) <= AFTER_A_TURN,
            Self::None => false,
        }
    }
}

impl FollowedFolders {
    pub(crate) fn new(watch: Arc<dyn FolderWatch>) -> Self {
        Self {
            watch,
            followed: Arc::default(),
            next_ticket: Arc::default(),
        }
    }

    /// Follows the folder of `session` as it is now, or none (it is closed, stopped or no Codex
    /// one). One that cannot be followed is tried again with the session's next change.
    pub(crate) fn follow(
        &self,
        session_id: SessionId,
        session: Option<&DocumentSession>,
        now: Timestamp,
    ) {
        let folder = session.and_then(|session| session.followed_folder.as_deref());
        let working = session.is_some_and(|session| session.working);
        let ticket = self.next_ticket.fetch_add(1, Ordering::Relaxed);
        let before = {
            let mut followed = self.followed.lock_unpoisoned();
            let before = followed.remove(&session_id);
            let turn = before
                .as_ref()
                .map_or(Turn::None, |before| before.turn)
                .next(working, now);
            let before = match before {
                Some(before) if folder == Some(before.folder.as_path()) => {
                    followed.insert(session_id, Followed { turn, ..before });
                    return;
                }
                before => before,
            };
            if let Some(folder) = folder {
                let (folder, hold) = (folder.to_path_buf(), Hold::Starting(ticket));
                followed.insert(session_id, Followed { folder, hold, turn });
            }
            before
        };
        if let Some(folder) = folder {
            self.hold(session_id, folder, ticket);
        }
        // After the new one is held: the same root under another name is not watched anew. One
        // still starting is let go by who holds it.
        if let Some(root) = before.as_ref().and_then(Followed::root) {
            self.watch.let_go(root);
        }
    }

    /// Holds `folder` for the session, and lets it go when meanwhile the session closed, moved or
    /// the app is exiting (nothing starts with `ticket` any more).
    fn hold(&self, session_id: SessionId, folder: &Path, ticket: u64) {
        let held = self.watch.hold(folder);
        let unwanted = {
            let mut followed = self.followed.lock_unpoisoned();
            let starting = followed
                .get_mut(&session_id)
                .filter(|followed| followed.is_starting(ticket));
            match (held, starting) {
                (Ok(root), Some(starting)) => {
                    starting.hold = Hold::Root(root);
                    None
                }
                (Ok(root), None) => Some(root),
                (Err(error), starting) => {
                    tracing::warn!(%error, %session_id, "the documents of a Codex session are not followed");
                    if starting.is_some() {
                        followed.remove(&session_id);
                    }
                    None
                }
            }
        };
        if let Some(root) = unwanted {
            self.watch.let_go(&root);
        }
    }

    /// The sessions whose agent is taken as the author of a change under `root` told at `now`.
    pub(crate) fn working_in(&self, root: &Path, now: Timestamp) -> Vec<SessionId> {
        self.followed
            .lock_unpoisoned()
            .iter()
            .filter(|(_, followed)| {
                followed.turn.covers(now)
                    && followed
                        .root()
                        .is_some_and(|followed| shared::is_same_path(followed, root))
            })
            .map(|(session_id, _)| *session_id)
            .collect()
    }

    /// The files directly in `folder` (`FolderWatch::files_in`); none when it cannot be listed
    /// (it is gone).
    pub(crate) fn files_in(&self, root: &Path, folder: &Path) -> Vec<PathBuf> {
        self.watch
            .files_in(root, folder)
            .inspect_err(|error| tracing::debug!(%error, "a changed folder was not listed"))
            .unwrap_or_default()
    }

    /// Follows nothing any more (the app is exiting).
    pub(crate) fn let_go_of_all(&self) {
        let followed = std::mem::take(&mut *self.followed.lock_unpoisoned());
        for root in followed.values().filter_map(Followed::root) {
            self.watch.let_go(root);
        }
    }
}
