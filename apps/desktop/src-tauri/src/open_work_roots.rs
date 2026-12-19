//! The app's `KnownRoots`: the folders the UI may ask the Files, Changes, Language and
//! Workflows modules about are the open projects' folders, every worktree of their
//! repositories (a subagent's sibling worktree no session runs in) and the folders the open
//! sessions work in (launch folder and where their CLI went), or anything inside one.
//!
//! A project's worktrees come from the Project module (`KnownProjectWorktrees`: its last
//! listing, kept fresh by its watcher). A path not known lists them again
//! (`ListProjectWorktrees`, at most every `WORKTREE_REFRESH_INTERVAL`), so a worktree added
//! later is known even before the watcher reports it.
//!
//! A path is compared once resolved (symlinks, `..`), so `<project>/../elsewhere` is not inside
//! the project. A path that cannot be resolved (it does not exist) is compared as written, as
//! long as it has no `..`.

use std::path::{Component, Path, PathBuf};
use std::sync::{Mutex, PoisonError};
use std::time::{Duration, Instant};

use projects::wiring::ProjectHandlers;
use projects::{
    KnownProjectWorktreesQuery, ListOpenProjectsQuery, ListProjectWorktreesQuery, ProjectId,
};
use sessions::ListSessionFoldersQuery;
use sessions::wiring::SessionHandlers;
use shared::KnownRoots;

/// How often an unknown path may trigger listing the open projects' worktrees again.
const WORKTREE_REFRESH_INTERVAL: Duration = Duration::from_millis(500);

pub struct OpenWorkRoots {
    projects: ProjectHandlers,
    sessions: SessionHandlers,
    last_refresh: Mutex<Option<Instant>>,
}

impl OpenWorkRoots {
    pub fn new(projects: ProjectHandlers, sessions: SessionHandlers) -> Self {
        Self {
            projects,
            sessions,
            last_refresh: Mutex::new(None),
        }
    }

    /// Lists the worktrees of every open project again (blocking: git).
    pub fn refresh_worktrees(&self) {
        for (id, _) in self.open_projects() {
            if let Err(error) =
                self.projects
                    .list_project_worktrees
                    .handle(ListProjectWorktreesQuery {
                        project_id: id.to_string(),
                    })
            {
                tracing::debug!(%error, project_id = %id, "worktrees not listed again");
            }
        }
    }

    /// The open projects: id and resolved root.
    fn open_projects(&self) -> Vec<(ProjectId, PathBuf)> {
        self.projects
            .list_open_projects
            .handle(ListOpenProjectsQuery {})
            .into_iter()
            .filter_map(|project| {
                let id = ProjectId::parse(&project.id).ok()?;
                Some((id, resolved(Path::new(&project.root))?))
            })
            .collect()
    }

    /// The worktrees of `project` as last listed, resolved.
    fn worktrees_of(&self, project: ProjectId) -> impl Iterator<Item = PathBuf> {
        self.projects
            .known_project_worktrees
            .handle(KnownProjectWorktreesQuery {
                project_id: project,
            })
            .into_iter()
            .filter_map(|worktree| resolved(Path::new(&worktree.path)))
    }

    fn roots(&self) -> Vec<PathBuf> {
        let projects = self.open_projects();
        let worktrees: Vec<PathBuf> = projects
            .iter()
            .flat_map(|(id, _)| self.worktrees_of(*id))
            .collect();
        let sessions = self
            .sessions
            .list_session_folders
            .handle(ListSessionFoldersQuery {})
            .into_iter()
            .filter_map(|root| resolved(&root));
        projects
            .into_iter()
            .map(|(_, root)| root)
            .chain(worktrees)
            .chain(sessions)
            .collect()
    }

    /// Whether the worktrees may be listed again now (and, if so, marks it done).
    fn may_refresh(&self) -> bool {
        let mut last = self
            .last_refresh
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        let now = Instant::now();
        if last.is_some_and(|at| now.duration_since(at) < WORKTREE_REFRESH_INTERVAL) {
            return false;
        }
        *last = Some(now);
        true
    }
}

impl KnownRoots for OpenWorkRoots {
    fn contains(&self, path: &Path) -> bool {
        let Some(path) = resolved(path) else {
            return false;
        };
        let inside = |roots: Vec<PathBuf>| roots.iter().any(|root| shared::is_within(&path, root));
        let mut known = inside(self.roots());
        if !known && self.may_refresh() {
            self.refresh_worktrees();
            known = inside(self.roots());
        }
        if !known {
            tracing::debug!(path = %path.display(), "not an open project's, worktree's or session's folder");
        }
        known
    }
}

/// `path` with its symlinks and `..` resolved; as written when it does not exist, unless it
/// has a `..` (which could not be resolved safely). Relative paths are never known.
fn resolved(path: &Path) -> Option<PathBuf> {
    if !path.is_absolute() {
        return None;
    }
    match dunce::canonicalize(path) {
        Ok(canonical) => Some(canonical),
        Err(_) if path.components().any(|c| c == Component::ParentDir) => None,
        Err(_) => Some(path.to_path_buf()),
    }
}
