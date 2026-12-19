use std::fs;
use std::path::{Path, PathBuf};
use std::time::Duration;

use shared::EventSubscription;
use test_support::{ScratchDir, git, scratch_dir, trusting_everything, wait_for_event};
use workflows::ArtifactsChanged;
use workflows::wiring::{GIT_TIMEOUT, WorkflowHandlers};

pub const SDD_PROFILE: &str = r#"version = 1

[workflow]
name = "SDD"

[ticket]
from_branch = '^(?P<id>[A-Z]+-\d+)$'

[[artifacts]]
id = "plan"
label = "Plan"
path = ".CHANGELOG/{ticket}/PLAN.md"
kind = "tasks"

[[artifacts]]
id = "feature"
label = "Feature"
path = ".CHANGELOG/{ticket}/feature.md"
kind = "doc"

[[artifacts]]
id = "other"
label = "Other"
glob = ".CHANGELOG/{ticket}/*.md"
kind = "doc"
"#;

/// `dir`'s path as the text the queries take.
pub fn root_of(dir: &ScratchDir) -> String {
    dir.path().display().to_string()
}

/// Writes `text` at `relative` under `root` (a scratch dir or a worktree in one), creating its
/// folders.
pub fn write(root: &Path, relative: &str, text: &str) {
    let path = root.join(relative);
    fs::create_dir_all(path.parent().expect("parent")).expect("folders");
    fs::write(path, text).expect("written");
}

/// A repository on `main` with `files` committed.
pub fn repo(files: &[(&str, &str)]) -> ScratchDir {
    let scratch = scratch_dir();
    git(
        scratch.path(),
        &["init", "--quiet", "--initial-branch=main"],
    );
    for (path, text) in files {
        scratch.write(path, text);
    }
    scratch.write("README.md", "repo\n");
    git(scratch.path(), &["add", "--all"]);
    git(scratch.path(), &["commit", "--quiet", "-m", "initial"]);
    scratch
}

/// Adds a linked worktree on a new `branch` at `<repo>/.worktrees/<branch>`.
pub fn add_worktree(repo: &ScratchDir, branch: &str) -> PathBuf {
    // Joined part by part, so the path has the system's separators, as git lists it.
    let mut path = repo.path().join(".worktrees");
    path.extend(branch.split('/'));
    git(
        repo.path(),
        &[
            "worktree",
            "add",
            "--quiet",
            "-b",
            branch,
            &path.display().to_string(),
        ],
    );
    path
}

pub struct Module {
    pub handlers: WorkflowHandlers,
    pub changes: EventSubscription<ArtifactsChanged>,
}

/// The production adapters (real filesystem, `git`, watcher); app-stored workflows in memory and
/// no project known.
pub fn module() -> Module {
    let handlers = WorkflowHandlers::with_git(
        files::wiring::entry_watcher(),
        "git",
        GIT_TIMEOUT,
        trusting_everything(),
    );
    let changes = handlers.changes().subscribe();
    Module { handlers, changes }
}

/// Waits up to `within` for an event that satisfies `wanted` (the events before it are consumed).
pub fn wait_for_change(
    changes: &mut EventSubscription<ArtifactsChanged>,
    within: Duration,
    wanted: impl Fn(&ArtifactsChanged) -> bool,
) -> Option<ArtifactsChanged> {
    wait_for_event(changes, within, |change| wanted(&change).then_some(change))
}
