//! The repository's default branch (other modules leave it out: the Pulls module asks for no
//! pull request of it): what `origin/HEAD` points to, else a local `main` or `master`.

use std::time::Duration;

use changes::wiring::restricted_cli_git;
use test_support::git;

use crate::support::Repo;

const TIMEOUT: Duration = Duration::from_secs(15);

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn it_is_where_origin_head_points() {
    let origin = Repo::with_initial_commit();
    origin.git(&["branch", "-m", "main", "trunk"]);
    let clone = origin.scratch.path().join("clone");
    git(
        origin.scratch.path(),
        &["clone", "-q", &origin.dir(), clone.to_str().expect("utf-8")],
    );

    let default = restricted_cli_git(TIMEOUT)
        .default_branch(&clone)
        .expect("read");

    assert_eq!(default.as_deref(), Some("trunk"));
}

#[test]
fn without_origin_it_is_a_local_main_or_master() {
    let on_main = Repo::with_initial_commit();
    let on_master = Repo::with_initial_commit();
    on_master.git(&["branch", "-m", "main", "master"]);
    let git = restricted_cli_git(TIMEOUT);

    assert_eq!(
        git.default_branch(&on_main.root).expect("read").as_deref(),
        Some("main")
    );
    assert_eq!(
        git.default_branch(&on_master.root)
            .expect("read")
            .as_deref(),
        Some("master")
    );
}

#[test]
fn none_when_nothing_names_it() {
    let repo = Repo::with_initial_commit();
    repo.git(&["branch", "-m", "main", "work"]);

    assert_eq!(
        restricted_cli_git(TIMEOUT).default_branch(&repo.root),
        Ok(None)
    );
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn a_linked_worktree_has_its_repository_s_default_branch() {
    let repo = Repo::with_initial_commit();
    let feature = repo.add_worktree("feature");

    assert_eq!(
        restricted_cli_git(TIMEOUT)
            .default_branch(&feature)
            .expect("read")
            .as_deref(),
        Some("main")
    );
}
