//! The files of a pull request read from a real clone and its `origin`.

use std::path::Path;

use changes::ListPushedChangesQuery;
use serde_json::{Value, json};
use test_support::{git, scratch_dir};

use crate::support::{Repo, commit_all_in, handlers, write_in};

/// A repository with an `origin`; its worktree on `feature` pushed one commit (`src/lib.rs`), then
/// committed another (`local.txt`) and left a file unsaved (`draft.txt`).
fn pushed() -> (Repo, std::path::PathBuf) {
    let repo = Repo::with_initial_commit();
    let origin = repo.scratch.folder("origin.git");
    git(&origin, &["init", "-q", "--bare", "-b", "main"]);
    let origin = origin.display().to_string();
    repo.git(&["remote", "add", "origin", &origin]);
    repo.git(&["push", "-q", "origin", "main"]);
    let feature = repo.add_worktree("feature");
    write_in(&feature, "src/lib.rs", "pub fn one() {}\npub fn two() {}\n");
    commit_all_in(&feature, "two");
    git(&feature, &["push", "-q", "origin", "feature"]);
    write_in(&feature, "local.txt", "not pushed\n");
    commit_all_in(&feature, "local");
    write_in(&feature, "draft.txt", "not committed\n");
    (repo, feature)
}

fn list(directory: &Path, on_host: Option<String>) -> Value {
    let view = handlers()
        .list_pushed_changes
        .handle(ListPushedChangesQuery {
            directory: directory.display().to_string(),
            branch: "feature".to_owned(),
            base: "main".to_owned(),
            head_commit: on_host,
            with_files: true,
        })
        .expect("listed");
    serde_json::to_value(view).expect("serializable")
}

fn head_of(directory: &Path, revision: &str) -> String {
    git(directory, &["rev-parse", revision]).trim().to_owned()
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn lists_the_pushed_files_only_and_counts_the_commits_apart() {
    let (_repo, feature) = pushed();
    let on_host = head_of(&feature, "HEAD~1");

    let view = list(&feature, Some(on_host.clone()));

    assert_eq!(view["head"], json!(on_host));
    assert_eq!(view["isOutdated"], json!(false));
    assert_eq!(
        (&view["notPushed"], &view["notHere"]),
        (&json!(1), &json!(0))
    );
    let files = view["files"].as_array().expect("files");
    assert_eq!(files.len(), 1);
    assert_eq!(files[0]["path"], "src/lib.rs");
    assert_eq!(files[0]["additions"], 1);
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn a_push_from_elsewhere_is_out_of_date_until_it_is_fetched() {
    let (repo, feature) = pushed();
    let elsewhere = scratch_dir();
    let clone = elsewhere.path().join("clone");
    let origin = repo.scratch.path().join("origin.git").display().to_string();
    git(
        elsewhere.path(),
        &["clone", "-q", "-b", "feature", &origin, "clone"],
    );
    write_in(&clone, "remote.txt", "from elsewhere\n");
    commit_all_in(&clone, "elsewhere");
    git(&clone, &["push", "-q", "origin", "feature"]);
    let on_host = head_of(&clone, "HEAD");

    let before = list(&feature, Some(on_host.clone()));
    assert_eq!(before["isOutdated"], json!(true));
    assert_eq!(before["files"].as_array().expect("files").len(), 1);

    git(&feature, &["fetch", "-q", "origin"]);
    let after = list(&feature, Some(on_host));
    assert_eq!(after["isOutdated"], json!(false));
    assert_eq!(
        (&after["notPushed"], &after["notHere"]),
        (&json!(1), &json!(1))
    );
    assert_eq!(after["files"].as_array().expect("files").len(), 2);
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn a_branch_never_pushed_has_no_files() {
    let repo = Repo::with_initial_commit();
    let feature = repo.add_worktree("feature");
    let view = list(&feature, Some("c0ffee".to_owned()));
    assert_eq!(
        (&view["head"], &view["mergeBase"]),
        (&Value::Null, &Value::Null)
    );
    assert_eq!(view["isOutdated"], json!(true));
}
