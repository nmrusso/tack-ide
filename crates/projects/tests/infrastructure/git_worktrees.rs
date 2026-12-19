//! A project's worktrees against the real `git` CLI and the real watcher, on temporary
//! repositories (never a real one): listing, a worktree added or removed outside the app seen
//! through the watcher (its debounce keeps that under 2 s; the tests wait longer so a loaded
//! machine does not fail them), and creating one under `.claude/worktrees/`.

use std::path::{Path, PathBuf};
use std::sync::Arc;

use projects::wiring::ProjectHandlers;
use projects::{
    CreateProjectWorktreeCommand, ListProjectWorktreesQuery, OpenProjectCommand, ProjectError,
    ProjectWorktreesChanged, SyncWorktreeWatchesCommand,
};
use shared::{EventSubscription, SystemClock};
use test_support::{
    ScratchDir, TIMEOUT, drain, git, open_migrated_database, scratch_dir, wait_for_event,
};

use crate::support::data_dir;

struct Repo {
    scratch: ScratchDir,
    root: PathBuf,
    handlers: ProjectHandlers,
    project_id: String,
}

/// A repository on `main` with one commit, opened as a project.
fn repo() -> Repo {
    let scratch = scratch_dir();
    let root = scratch.folder("app");
    git(&root, &["init", "-q", "-b", "main"]);
    std::fs::write(root.join("README.md"), "# app\n").expect("write");
    git(&root, &["add", "-A"]);
    git(&root, &["commit", "-q", "-m", "initial"]);
    let database = open_migrated_database(&data_dir(&scratch));
    let handlers = ProjectHandlers::new(database.pool().clone(), Arc::new(SystemClock));
    let project_id = handlers
        .open_project
        .handle(OpenProjectCommand {
            path: root.display().to_string(),
        })
        .expect("opened")
        .id;
    Repo {
        scratch,
        root,
        handlers,
        project_id,
    }
}

impl Repo {
    fn list(&self) -> Vec<(PathBuf, Option<String>, bool)> {
        self.handlers
            .list_project_worktrees
            .handle(ListProjectWorktreesQuery {
                project_id: self.project_id.clone(),
            })
            .expect("listed")
            .into_iter()
            .map(|worktree| {
                (
                    PathBuf::from(worktree.path),
                    worktree.branch,
                    worktree.is_main,
                )
            })
            .collect()
    }
}

/// Waits for a change whose listing satisfies `wanted`.
fn changed(
    changes: &mut EventSubscription<ProjectWorktreesChanged>,
    wanted: impl Fn(&ProjectWorktreesChanged) -> bool,
) -> bool {
    wait_for_event(changes, TIMEOUT, |change| wanted(&change).then_some(())).is_some()
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn lists_the_main_worktree_and_the_linked_ones_with_their_branches() {
    let repo = repo();
    let beta = repo.scratch.path().join("app-beta");
    git(
        &repo.root,
        &[
            "worktree",
            "add",
            "-q",
            "-b",
            "beta",
            beta.to_str().expect("utf-8"),
        ],
    );

    assert_eq!(
        repo.list(),
        [
            (repo.root, Some("main".to_owned()), true),
            (beta, Some("beta".to_owned()), false),
        ]
    );
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn a_worktree_added_or_removed_outside_the_app_is_seen() {
    let repo = repo();
    let mut changes = repo.handlers.worktrees_changed().subscribe();
    repo.handlers
        .sync_worktree_watches
        .handle(SyncWorktreeWatchesCommand {});
    let outside = repo.scratch.path().join("outside");

    git(
        &repo.root,
        &[
            "worktree",
            "add",
            "-q",
            "-b",
            "outside",
            outside.to_str().expect("utf-8"),
        ],
    );
    assert!(
        changed(&mut changes, |change| change
            .worktrees
            .iter()
            .any(|worktree| worktree.path == outside)),
        "the added worktree is published"
    );

    git(
        &repo.root,
        &["worktree", "remove", outside.to_str().expect("utf-8")],
    );
    assert!(
        changed(&mut changes, |change| change.worktrees.len() == 1),
        "the removal is published"
    );
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn creates_a_worktree_under_claude_worktrees_on_a_new_branch() {
    let repo = repo();

    let created = repo
        .handlers
        .create_project_worktree
        .handle(CreateProjectWorktreeCommand {
            project_id: repo.project_id.clone(),
            name: "feature-x".to_owned(),
        })
        .expect("created");

    let path = repo.root.join(".claude/worktrees/feature-x");
    assert_eq!(PathBuf::from(&created.path), path);
    assert_eq!(created.branch.as_deref(), Some("feature-x"));
    assert!(path.join("README.md").is_file(), "checked out");
    assert_eq!(repo.list().len(), 2);

    let again = repo
        .handlers
        .create_project_worktree
        .handle(CreateProjectWorktreeCommand {
            project_id: repo.project_id.clone(),
            name: "feature-x".to_owned(),
        });
    assert_eq!(
        again,
        Err(ProjectError::WorktreeNameTaken("feature-x".to_owned()))
    );
}

/// A second app on `repo`'s database: the project is open from the start, as after a restart.
fn reopened(repo: &Repo) -> ProjectHandlers {
    ProjectHandlers::new(
        open_migrated_database(&data_dir(&repo.scratch))
            .pool()
            .clone(),
        Arc::new(SystemClock),
    )
}

fn listed(change: &ProjectWorktreesChanged, path: &Path) -> bool {
    change
        .worktrees
        .iter()
        .any(|worktree| worktree.path == path)
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn a_project_open_at_startup_sees_worktrees_added_and_removed_by_an_agent() {
    let repo = repo();
    for name in ["one", "two", "three"] {
        let path = repo.root.join(".claude/worktrees").join(name);
        git(
            &repo.root,
            &[
                "worktree",
                "add",
                "-q",
                "-b",
                name,
                path.to_str().expect("utf-8"),
            ],
        );
    }
    let handlers = reopened(&repo);
    let mut changes = handlers.worktrees_changed().subscribe();
    // The event handlers run on an async runtime (the app's, in the app).
    let runtime = tokio::runtime::Runtime::new().expect("async runtime");
    let _runtime = runtime.enter();
    handlers
        .start_worktree_watching()
        .expect("started on the runtime");
    assert!(
        changed(&mut changes, |change| change.worktrees.len() == 4),
        "the startup listing is published"
    );
    drain(&mut changes);

    let added = repo.root.join(".claude/worktrees/ABC-123-2");
    git(
        &repo.root,
        &[
            "worktree",
            "add",
            "-q",
            "-b",
            "ABC-123-2",
            added.to_str().expect("utf-8"),
        ],
    );
    assert!(
        changed(&mut changes, |change| listed(change, &added)),
        "the added worktree is published"
    );

    git(
        &repo.root,
        &["worktree", "remove", added.to_str().expect("utf-8")],
    );
    assert!(
        changed(&mut changes, |change| !listed(change, &added)),
        "the removal is published"
    );
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn the_registry_removed_with_the_last_worktree_is_followed_again_when_it_comes_back() {
    let repo = repo();
    let mut changes = repo.handlers.worktrees_changed().subscribe();
    repo.handlers
        .sync_worktree_watches
        .handle(SyncWorktreeWatchesCommand {});
    let path = repo.root.join(".claude/worktrees/again");
    let add = || {
        git(
            &repo.root,
            &[
                "worktree",
                "add",
                "-q",
                "-B",
                "again",
                path.to_str().expect("utf-8"),
            ],
        );
    };

    add();
    assert!(changed(&mut changes, |change| listed(change, &path)));
    // Git deletes `<common>/worktrees` with its last entry.
    git(
        &repo.root,
        &["worktree", "remove", path.to_str().expect("utf-8")],
    );
    assert!(changed(&mut changes, |change| change.worktrees.len() == 1));
    add();
    assert!(
        changed(&mut changes, |change| listed(change, &path)),
        "a worktree added after the registry came back is published"
    );
}
