use std::collections::HashMap;
use std::path::Path;
use std::sync::{Arc, Mutex, OnceLock, Weak};

use notify::{Config, Event, EventKind, RecommendedWatcher, RecursiveMode, Watcher};
use shared::{DebounceWindows, Debouncer, MutexExt, PathAlias};

use crate::application::ports::worktree_change_listener::WorktreeChangeListener;
use crate::application::ports::worktree_watcher::WorktreeWatcher;
use crate::domain::model::project::ProjectId;
use crate::domain::types::project_error::ProjectError;

type SharedWatcher = Arc<Mutex<RecommendedWatcher>>;

/// `WorktreeWatcher` with `notify` (inotify on Linux). Per project: the common git dir without
/// recursion (`HEAD` of the main worktree, the `worktrees` folder appearing) and
/// `<common>/worktrees` recursively (a worktree registered or removed, its `HEAD` or lock
/// changing). Links are not followed, `worktrees` itself included. The index and objects writes agents cause all the time are ignored. Changes are
/// coalesced per project (`Debouncer`, by the windows it is built with) and reported once
/// things settle.
pub(crate) struct NotifyWorktreeWatcher {
    projects: Mutex<HashMap<ProjectId, Watch>>,
    windows: DebounceWindows,
}

/// One watched project. Dropping it stops the debouncer first (waiting for a report under way),
/// then the watcher.
struct Watch {
    _debouncer: Debouncer<notify::Result<Event>>,
    _watcher: SharedWatcher,
}

impl NotifyWorktreeWatcher {
    pub(crate) fn new(windows: DebounceWindows) -> Self {
        Self {
            projects: Mutex::new(HashMap::new()),
            windows,
        }
    }
}

impl WorktreeWatcher for NotifyWorktreeWatcher {
    fn watch(
        &self,
        project_id: ProjectId,
        repository: &Path,
        listener: Arc<dyn WorktreeChangeListener>,
    ) -> Result<(), ProjectError> {
        let failed = |reason: String| {
            ProjectError::Git(format!("cannot watch {}: {reason}", repository.display()))
        };
        // The follower adds the registry to the watcher, which is built after the debouncer
        // (its events go there).
        let following = Arc::new(OnceLock::new());
        let real = std::fs::canonicalize(repository).unwrap_or_else(|_| repository.to_path_buf());
        let follower = Follower {
            project_id,
            repository: PathAlias::new(repository, real),
            listener,
            watcher: following.clone(),
        };
        let debouncer = Debouncer::start("tack-worktrees-watch", self.windows, move |events| {
            follower.report(events);
        })
        .map_err(|error| failed(error.to_string()))?;
        let events = debouncer.input();
        let watcher = RecommendedWatcher::new(
            move |event| {
                // Refused only once the watch is dropped: nothing to do then.
                events.send(event);
            },
            Config::default().with_follow_symlinks(false),
        )
        .map_err(|error| failed(error.to_string()))?;
        let watcher: SharedWatcher = Arc::new(Mutex::new(watcher));
        following.set(Arc::downgrade(&watcher)).ok();
        {
            let mut watching = watcher.lock_unpoisoned();
            watching
                .watch(repository, RecursiveMode::NonRecursive)
                .map_err(|error| failed(error.to_string()))?;
            watch_registry(&mut watching, repository);
        }
        let replaced = self.projects.lock_unpoisoned().insert(
            project_id,
            Watch {
                _debouncer: debouncer,
                _watcher: watcher,
            },
        );
        // Dropped unlocked: it waits for a report under way.
        drop(replaced);
        tracing::info!(%project_id, repository = %repository.display(), "watching the project's worktrees");
        Ok(())
    }

    fn unwatch(&self, project_id: ProjectId) {
        let removed = self.projects.lock_unpoisoned().remove(&project_id);
        if let Some(watch) = removed {
            // Dropped unlocked: it waits for a report under way.
            drop(watch);
            tracing::info!(%project_id, "stopped watching the project's worktrees");
        }
    }

    fn watched(&self) -> Vec<ProjectId> {
        self.projects.lock_unpoisoned().keys().copied().collect()
    }
}

/// Watches `<repository>/worktrees` recursively when it is a folder (created by the first
/// `git worktree add`), not a link to one.
fn watch_registry(watcher: &mut RecommendedWatcher, repository: &Path) {
    let registry = repository.join("worktrees");
    if registry.is_dir()
        && !registry.is_symlink()
        && let Err(error) = watcher.watch(&registry, RecursiveMode::Recursive)
    {
        tracing::warn!(%error, path = %registry.display(), "cannot watch the worktree registry");
    }
}

/// Turns one project's bursts of raw events into change reports.
struct Follower {
    project_id: ProjectId,
    /// The common git dir as given and as the watcher may report it (links followed: FSEvents
    /// on macOS).
    repository: PathAlias,
    listener: Arc<dyn WorktreeChangeListener>,
    /// Set once the watcher is built.
    watcher: Arc<OnceLock<Weak<Mutex<RecommendedWatcher>>>>,
}

impl Follower {
    /// One burst: reported when any of its events is relevant.
    fn report(&self, events: Vec<notify::Result<Event>>) {
        let mut relevant = false;
        for event in events {
            relevant |= self.relevant(event);
        }
        if relevant {
            self.listener.worktrees_may_have_changed(self.project_id);
        }
    }

    /// Whether `event` touches the worktree registry or a `HEAD`.
    fn relevant(&self, event: notify::Result<Event>) -> bool {
        let event = match event {
            Ok(event) => event,
            Err(error) => {
                tracing::warn!(%error, repository = %self.repository.given().display(), "worktree watch error");
                return false;
            }
        };
        if matches!(event.kind, EventKind::Access(_)) {
            return false;
        }
        let mut relevant = false;
        for path in &event.paths {
            let path = self.repository.to_given(path);
            let Ok(relative) = path.strip_prefix(self.repository.given()) else {
                continue;
            };
            let parts: Vec<&str> = relative
                .components()
                .filter_map(|component| component.as_os_str().to_str())
                .collect();
            match parts.as_slice() {
                ["HEAD"] | ["worktrees", _] | ["worktrees", _, "HEAD" | "locked" | "gitdir"] => {
                    relevant = true;
                }
                ["worktrees"] => {
                    relevant = true;
                    if matches!(event.kind, EventKind::Create(_)) {
                        self.follow_registry();
                    }
                }
                _ => {}
            }
        }
        relevant
    }

    fn follow_registry(&self) {
        if let Some(watcher) = self.watcher.get().and_then(Weak::upgrade) {
            let mut watcher = watcher.lock_unpoisoned();
            watch_registry(&mut watcher, self.repository.given());
        }
    }
}
