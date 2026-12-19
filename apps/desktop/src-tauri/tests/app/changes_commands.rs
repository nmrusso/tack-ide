//! What the changes commands reject with, as the UI gets it: a read refused because the folder is
//! not trusted has a kind of its own, and no other failure of git has it.

#![expect(
    clippy::expect_used,
    reason = "test helpers outside `#[test]` fns fail loudly on broken setup"
)]

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use changes::wiring::ChangesHandlers;
use changes::{
    CompareWorktreesQuery, ListChangesQuery, ListWorktreeChangesQuery, ReadFileAtRevisionQuery,
    ReadFileLineChangesQuery, compare_worktrees, file_line_changes, list_changes,
    list_worktree_changes, read_file_at_revision,
};
use serde::Serialize;
use serde_json::{Value, json};
use shared::TrustedRoots;
use tauri::async_runtime::block_on;
use tauri::test::{mock_builder, mock_context, noop_assets};
use tauri::{Manager, State};
use test_support::{FakeTrustedRoots, ScratchDir, git, scratch_dir, trusting_everything};

/// A repository (and a linked worktree) that lacks `README.md` as committed, changed on disk.
struct Repo {
    _scratch: ScratchDir,
    root: PathBuf,
    linked: PathBuf,
}

impl Repo {
    fn without_an_object() -> Self {
        let scratch = scratch_dir();
        let root = scratch.folder("app");
        let linked = scratch.path().join("linked");
        fs::write(root.join("README.md"), "# app\n").expect("file");
        git(&root, &["init", "-q", "-b", "main"]);
        git(&root, &["add", "-A"]);
        git(&root, &["commit", "-q", "-m", "initial"]);
        let path = linked.to_str().expect("utf-8");
        git(&root, &["worktree", "add", "-q", "-b", "linked", path]);
        let blob = git(&root, &["rev-parse", "HEAD:README.md"]);
        let (folder, name) = blob.split_at(2);
        fs::remove_file(root.join(".git/objects").join(folder).join(name)).expect("object");
        fs::write(root.join("README.md"), "# changed\n").expect("changed");
        Self {
            _scratch: scratch,
            root,
            linked,
        }
    }

    /// The same, as a partial clone of a remote that is gone.
    fn partial_clone() -> Self {
        let repo = Self::without_an_object();
        for (key, value) in [
            ("core.repositoryformatversion", "1"),
            ("extensions.partialClone", "origin"),
            ("remote.origin.promisor", "true"),
            ("remote.origin.url", "/nonexistent/origin"),
        ] {
            git(&repo.root, &["config", key, value]);
        }
        repo
    }
}

fn dir(path: &Path) -> String {
    path.display().to_string()
}

fn rejection<T, E: Serialize>(
    command: &'static str,
    answer: Result<T, E>,
) -> (&'static str, Value) {
    let error = answer.err().map(serde_json::to_value);
    (command, error.expect("the command failed").expect("JSON"))
}

/// What each command that needs the missing object rejects with.
fn rejections(repo: &Repo, trusted: Arc<dyn TrustedRoots>) -> Vec<(&'static str, Value)> {
    let app = mock_builder()
        .manage(ChangesHandlers::new(trusted))
        .build(mock_context(noop_assets()))
        .expect("mock app builds");
    let handlers = || -> State<'_, ChangesHandlers> { app.state() };
    let directory = dir(&repo.root);
    vec![
        rejection(
            "list_changes",
            block_on(list_changes(
                handlers(),
                ListChangesQuery {
                    directory: directory.clone(),
                },
            )),
        ),
        rejection(
            "list_worktree_changes",
            block_on(list_worktree_changes(
                handlers(),
                ListWorktreeChangesQuery {
                    directory: directory.clone(),
                },
            )),
        ),
        rejection(
            "compare_worktrees",
            block_on(compare_worktrees(
                handlers(),
                CompareWorktreesQuery {
                    left: directory.clone(),
                    right: dir(&repo.linked),
                },
            )),
        ),
        rejection(
            "file_line_changes",
            block_on(file_line_changes(
                handlers(),
                ReadFileLineChangesQuery {
                    root: directory.clone(),
                    path: "README.md".to_owned(),
                },
            )),
        ),
        rejection(
            "read_file_at_revision",
            block_on(read_file_at_revision(
                handlers(),
                ReadFileAtRevisionQuery {
                    directory,
                    path: "README.md".to_owned(),
                    revision: Some("HEAD".to_owned()),
                },
            )),
        ),
    ]
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn a_read_that_only_a_trusted_folder_may_do_needs_trust() {
    let repo = Repo::partial_clone();

    for (command, error) in rejections(&repo, Arc::new(FakeTrustedRoots::default())) {
        assert_eq!(error["kind"], json!("needsTrust"), "{command}: {error}");
        let message = error["message"].as_str().unwrap_or_default();
        assert!(message.contains("trust"), "{command}: {error}");
    }
}

/// Trusting the folder would not help: the UI must not suggest it.
#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn every_other_failure_of_git_keeps_its_kind() {
    let untrusted: Arc<dyn TrustedRoots> = Arc::new(FakeTrustedRoots::default());
    let cases = [
        (
            "a damaged repository, untrusted",
            Repo::without_an_object(),
            untrusted,
        ),
        (
            "a partial clone whose remote is gone, trusted",
            Repo::partial_clone(),
            trusting_everything(),
        ),
    ];
    for (case, repo, trusted) in cases {
        for (command, error) in rejections(&repo, trusted) {
            assert_eq!(
                error["kind"],
                json!("gitFailed"),
                "{case}, {command}: {error}"
            );
        }
    }
}
