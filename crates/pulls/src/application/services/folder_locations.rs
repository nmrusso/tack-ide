use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::path::PathBuf;
use std::sync::Mutex;
use std::time::Duration;

use changes::GitLocation;
use shared::{MutexExt, Timestamp};

use crate::application::services::worktree_branches::WorktreeBranches;

/// Remembers which worktree each work folder is in, so that following where work happens costs
/// no git call once a folder is known. A folder in no worktree is asked about again after
/// `RETRY_AFTER` (it may become one); folders nobody works in any more are forgotten. One
/// whose worktree was removed keeps its answer meanwhile.
#[derive(Default)]
pub(crate) struct FolderLocations {
    known: Mutex<HashMap<PathBuf, Located>>,
}

#[derive(Clone)]
enum Located {
    In(GitLocation),
    Nowhere { since: Timestamp },
}

impl FolderLocations {
    pub(crate) const RETRY_AFTER: Duration = Duration::from_secs(60);

    /// The worktree each of `folders` is in (those in none are left out).
    pub(crate) fn worktrees_of(
        &self,
        folders: &BTreeSet<PathBuf>,
        branches: &WorktreeBranches,
        now: Timestamp,
    ) -> BTreeMap<PathBuf, GitLocation> {
        let mut known = self.known.lock_unpoisoned();
        known.retain(|folder, _| folders.contains(folder));
        let retry = |since: Timestamp| {
            let retry = i64::try_from(Self::RETRY_AFTER.as_millis()).unwrap_or(i64::MAX);
            since.as_millis().saturating_add(retry) <= now.as_millis()
        };
        let mut worktrees = BTreeMap::new();
        for folder in folders {
            let located = match known.get(folder) {
                Some(Located::Nowhere { since }) if !retry(*since) => continue,
                Some(Located::In(location)) => Located::In(location.clone()),
                _ => {
                    let located = match branches.locate(folder) {
                        Ok(Some(location)) => Located::In(location),
                        Ok(None) => Located::Nowhere { since: now },
                        Err(error) => {
                            tracing::debug!(%error, folder = %folder.display(), "work folder not located");
                            Located::Nowhere { since: now }
                        }
                    };
                    known.insert(folder.clone(), located.clone());
                    located
                }
            };
            if let Located::In(location) = located {
                worktrees.insert(folder.clone(), location);
            }
        }
        worktrees
    }
}
