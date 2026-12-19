use std::fs;

use changes::{ChangesError, ListChangesQuery, SetBaseBranchCommand};
use serde_json::{Value, json};
use test_support::scratch_dir;

use crate::support::{Repo, commit_all_in, handlers, write_in};

fn list(directory: &str) -> Value {
    let view = handlers()
        .list_changes
        .handle(ListChangesQuery {
            directory: directory.to_owned(),
        })
        .expect("listed");
    serde_json::to_value(view).expect("serializable")
}

fn entries(group: &Value) -> Vec<(String, String, Value, Value, Value)> {
    group
        .as_array()
        .expect("array")
        .iter()
        .map(|file| {
            (
                file["path"].as_str().expect("path").to_owned(),
                file["status"].as_str().expect("status").to_owned(),
                file["previousPath"].clone(),
                file["additions"].clone(),
                file["deletions"].clone(),
            )
        })
        .collect()
}

#[test]
fn uncommitted_lists_added_modified_deleted_renamed_and_untracked_files() {
    let repo = Repo::with_initial_commit();
    repo.write("old-name.txt", "a\nb\nc\nd\ne\n");
    repo.write("doomed.txt", "x\ny\n");
    repo.write(".gitignore", "*.log\n");
    repo.commit_all("more files");
    repo.write("src/lib.rs", "pub fn one() {}\npub fn two() {}\n");
    fs::remove_file(repo.root.join("doomed.txt")).expect("delete");
    repo.git(&["mv", "old-name.txt", "new-name.txt"]);
    repo.write("staged.txt", "s\n");
    repo.git(&["add", "staged.txt"]);
    repo.write("notes/todo.md", "one\ntwo\nthree");
    repo.write("debug.log", "ignored\n");

    let view = list(&repo.dir());

    assert_eq!(
        entries(&view["uncommitted"]),
        vec![
            (
                "doomed.txt".into(),
                "deleted".into(),
                Value::Null,
                json!(0),
                json!(2)
            ),
            (
                "new-name.txt".into(),
                "renamed".into(),
                json!("old-name.txt"),
                json!(0),
                json!(0)
            ),
            (
                "notes/todo.md".into(),
                "added".into(),
                Value::Null,
                json!(3),
                json!(0)
            ),
            (
                "src/lib.rs".into(),
                "modified".into(),
                Value::Null,
                json!(1),
                json!(0)
            ),
            (
                "staged.txt".into(),
                "added".into(),
                Value::Null,
                json!(1),
                json!(0)
            ),
        ]
    );
    assert_eq!(view["branch"], "main");
    assert_eq!(view["onBranch"], json!([]));
    assert_eq!(view["root"], repo.dir());
}

#[test]
fn binary_files_have_no_line_counts() {
    let repo = Repo::with_initial_commit();
    fs::write(repo.root.join("logo.bin"), [0u8, 1, 2, 3]).expect("write");

    let view = list(&repo.dir());

    let logo = &view["uncommitted"][0];
    assert_eq!(logo["path"], "logo.bin");
    assert_eq!(logo["additions"], Value::Null);
    assert_eq!(logo["deletions"], Value::Null);
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn on_branch_lists_the_commits_since_the_merge_base_with_main() {
    let repo = Repo::with_initial_commit();
    let feature = repo.add_worktree("feature");
    write_in(&feature, "src/feature.rs", "fn f() {}\n");
    write_in(&feature, "README.md", "# app\n\nfeature\n");
    commit_all_in(&feature, "feature work");
    // `main` moving on after the fork is not the branch's change.
    repo.write("src/main-only.rs", "x\n");
    repo.commit_all("main moves on");
    write_in(&feature, "wip.txt", "wip\n");

    let view = list(&feature.join("src").display().to_string());

    assert_eq!(view["root"], feature.display().to_string());
    assert_eq!(view["branch"], "feature");
    assert_eq!(view["base"], "main");
    let fork = repo.git(&["rev-parse", "HEAD~1"]);
    assert_eq!(view["mergeBase"], fork);
    assert_eq!(
        entries(&view["onBranch"]),
        vec![
            (
                "README.md".into(),
                "modified".into(),
                Value::Null,
                json!(2),
                json!(0)
            ),
            (
                "src/feature.rs".into(),
                "added".into(),
                Value::Null,
                json!(1),
                json!(0)
            ),
        ]
    );
    assert_eq!(view["uncommitted"][0]["path"], "wip.txt");
}

#[test]
fn the_base_is_found_on_origin_when_main_is_not_local() {
    let repo = Repo::with_initial_commit();
    let fork = repo.git(&["rev-parse", "HEAD"]);
    repo.git(&["update-ref", "refs/remotes/origin/main", &fork]);
    repo.git(&["checkout", "-q", "-b", "feature"]);
    repo.git(&["branch", "-q", "-D", "main"]);
    repo.write("x.rs", "x\n");
    repo.commit_all("feature");

    let view = list(&repo.dir());

    assert_eq!(view["mergeBase"], fork);
    assert_eq!(view["onBranch"][0]["path"], "x.rs");
}

#[test]
fn a_chosen_base_branch_is_used() {
    let repo = Repo::with_initial_commit();
    repo.git(&["checkout", "-q", "-b", "develop"]);
    repo.write("dev.rs", "d\n");
    repo.commit_all("develop");
    repo.git(&["checkout", "-q", "-b", "feature"]);
    repo.write("feature.rs", "f\n");
    repo.commit_all("feature");
    let handlers = handlers();

    handlers
        .set_base_branch
        .handle(SetBaseBranchCommand {
            directory: repo.dir(),
            branch: "develop".to_owned(),
        })
        .expect("set");
    let view = handlers
        .list_changes
        .handle(ListChangesQuery {
            directory: repo.dir(),
        })
        .expect("listed");

    assert_eq!(view.base, "develop");
    let paths: Vec<_> = view
        .on_branch
        .iter()
        .map(|file| file.path.as_str())
        .collect();
    assert_eq!(paths, ["feature.rs"]);
    let missing = handlers.set_base_branch.handle(SetBaseBranchCommand {
        directory: repo.dir(),
        branch: "does-not-exist".to_owned(),
    });
    assert_eq!(
        missing,
        Err(ChangesError::BaseBranchNotFound(
            "does-not-exist".to_owned()
        ))
    );
}

#[test]
fn before_the_first_commit_every_file_is_added() {
    let repo = Repo::empty();
    repo.write("staged.txt", "s\n");
    repo.git(&["add", "staged.txt"]);
    repo.write("untracked.txt", "u\nv\n");

    let view = list(&repo.dir());

    assert_eq!(view["head"], Value::Null);
    assert_eq!(view["mergeBase"], Value::Null);
    assert_eq!(
        entries(&view["uncommitted"]),
        vec![
            (
                "staged.txt".into(),
                "added".into(),
                Value::Null,
                json!(1),
                json!(0)
            ),
            (
                "untracked.txt".into(),
                "added".into(),
                Value::Null,
                json!(2),
                json!(0)
            ),
        ]
    );
}

#[test]
fn a_detached_head_has_no_branch() {
    let repo = Repo::with_initial_commit();
    repo.git(&["checkout", "-q", "--detach"]);

    let view = list(&repo.dir());

    assert_eq!(view["branch"], Value::Null);
    assert!(view["head"].is_string());
}

#[test]
fn a_folder_outside_git_and_a_missing_folder_are_told_apart() {
    let scratch = scratch_dir();
    let plain = scratch.path().join("plain");
    fs::create_dir(&plain).expect("dir");
    let handlers = handlers();

    let not_git = handlers.list_changes.handle(ListChangesQuery {
        directory: plain.display().to_string(),
    });
    let missing = handlers.list_changes.handle(ListChangesQuery {
        directory: scratch.path().join("nope").display().to_string(),
    });

    assert!(matches!(not_git, Err(ChangesError::NotAGitRepository(_))));
    assert!(matches!(missing, Err(ChangesError::DirectoryNotFound(_))));
}
