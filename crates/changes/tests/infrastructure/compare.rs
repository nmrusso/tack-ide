use std::fs::File;
use std::path::Path;

use changes::{ChangesError, CompareWorktreesQuery};
use serde_json::{Value, json};

use crate::support::{Repo, commit_all_in, handlers, write_in};

fn compare(left: &str, right: &str) -> Result<Value, ChangesError> {
    handlers()
        .compare_worktrees
        .handle(CompareWorktreesQuery {
            left: left.to_owned(),
            right: right.to_owned(),
        })
        .map(|view| serde_json::to_value(view).expect("serializable"))
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn compares_committed_heads_and_uncommitted_files_on_disk() {
    let repo = Repo::with_initial_commit();
    let alpha = repo.add_worktree("alpha");
    let beta = repo.add_worktree("beta");
    write_in(&alpha, "alpha.rs", "a\n");
    commit_all_in(&alpha, "alpha");
    write_in(&beta, "beta.rs", "b\nb\n");
    commit_all_in(&beta, "beta");
    // Uncommitted: beta edits lib.rs, alpha drafts a new file.
    write_in(&beta, "src/lib.rs", "pub fn one() {}\npub fn beta() {}\n");
    write_in(&alpha, "draft.md", "d\n");

    let view =
        compare(&alpha.display().to_string(), &beta.display().to_string()).expect("compared");

    assert_eq!(view["left"]["branch"], "alpha");
    assert_eq!(view["right"]["branch"], "beta");
    assert_eq!(
        view["committed"],
        json!([
            { "path": "alpha.rs", "previousPath": null, "status": "deleted", "additions": 0, "deletions": 1 },
            { "path": "beta.rs", "previousPath": null, "status": "added", "additions": 2, "deletions": 0 },
        ])
    );
    assert_eq!(
        view["uncommitted"],
        json!([
            { "path": "draft.md", "previousPath": null, "status": "deleted", "additions": 0, "deletions": 1 },
            { "path": "src/lib.rs", "previousPath": null, "status": "modified", "additions": 1, "deletions": 0 },
        ])
    );
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn a_file_over_the_size_limit_is_listed_without_being_read() {
    let repo = Repo::with_initial_commit();
    let alpha = repo.add_worktree("alpha");
    let beta = repo.add_worktree("beta");
    // Sparse: 64 GiB that would not fit in memory, had they been read.
    let huge = |root: &Path, name: &str| {
        File::create(root.join(name))
            .and_then(|file| file.set_len(64 << 30))
            .expect("sparse file");
    };
    huge(&alpha, "build.log");
    write_in(&beta, "build.log", "one line\n");
    huge(&alpha, "gone.bin");
    huge(&beta, "new.bin");

    let view =
        compare(&alpha.display().to_string(), &beta.display().to_string()).expect("compared");

    let listed = |path: &str, status: &str| json!({ "path": path, "previousPath": null, "status": status, "additions": null, "deletions": null });
    assert_eq!(
        view["uncommitted"],
        json!([
            listed("build.log", "modified"),
            listed("gone.bin", "deleted"),
            listed("new.bin", "added"),
        ])
    );
}

#[test]
fn a_folder_that_is_not_a_worktree_of_the_repository_is_refused() {
    let repo = Repo::with_initial_commit();
    let other = Repo::with_initial_commit();

    let error = compare(&repo.dir(), &other.dir()).expect_err("different repositories");

    assert_eq!(error, ChangesError::WorktreeNotFound(other.dir()));
}
