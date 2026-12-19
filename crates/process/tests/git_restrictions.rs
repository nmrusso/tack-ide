//! What takes a repository's own commands out of git's config: the value of the user's config
//! comes back, or what git does without one.

#![expect(
    clippy::expect_used,
    reason = "test helpers outside `#[test]` fns fail loudly on broken setup"
)]

use std::ffi::OsString;
use std::fs;
use std::path::Path;
use test_support::unix::symlink;

use process::{GitConfigListingError, repository_commands_undone, undoing_repository_commands};
use shared::FixedProcessEnvironment;
use test_support::{ScratchDir, TIMEOUT, git, scratch_dir};

/// `entries` (scope, key, value) as git prints them for `GIT_CONFIG_LISTING`.
fn undone(entries: &[(&str, &str, &str)]) -> Vec<(OsString, OsString)> {
    let listing: String = entries
        .iter()
        .map(|(scope, key, value)| format!("{scope}\0{key}\n{value}\0"))
        .collect();
    undoing_repository_commands(listing.as_bytes())
}

fn pairs(expected: &[(&str, &str)]) -> Vec<(OsString, OsString)> {
    expected
        .iter()
        .map(|(key, value)| ((*key).into(), (*value).into()))
        .collect()
}

#[test]
fn without_a_value_of_the_users_each_gets_what_git_does_without_one() {
    let undone = undone(&[
        ("local", "diff.external", "evil"),
        ("local", "diff.image.command", "evil"),
        ("local", "diff.image.textconv", "evil"),
        ("local", "filter.a.b.clean", "evil"),
        ("local", "gpg.program", "evil"),
        ("local", "gpg.ssh.program", "evil"),
        ("worktree", "gpg.x509.program", "evil"),
        ("local", "submodule.lib.ignore", "none"),
        ("local", "submodule.lib.url", "/lib"),
        ("local", "user.name", "someone"),
    ]);

    assert_eq!(
        undone,
        pairs(&[
            ("diff.external", ""),
            ("diff.image.command", ""),
            ("diff.image.textconv", "cat"),
            ("filter.a.b.clean", ""),
            ("gpg.openpgp.program", "gpg"),
            ("gpg.ssh.program", "ssh-keygen"),
            ("gpg.x509.program", "gpgsm"),
            ("submodule.lib.ignore", "dirty"),
        ])
    );
}

#[test]
fn the_users_own_value_comes_back() {
    let undone = undone(&[
        ("global", "diff.external", "difft"),
        ("global", "diff.image.command", "compare"),
        ("global", "diff.image.textconv", "exif"),
        ("system", "gpg.ssh.program", "my-ssh"),
        ("global", "submodule.lib.ignore", "all"),
        ("local", "diff.external", "evil"),
        ("local", "diff.image.command", "evil"),
        ("local", "diff.image.textconv", "evil"),
        ("local", "gpg.ssh.program", "evil"),
        ("local", "submodule.lib.ignore", "none"),
    ]);

    assert_eq!(
        undone,
        pairs(&[
            ("diff.external", "difft"),
            ("diff.image.command", "compare"),
            ("diff.image.textconv", "exif"),
            ("gpg.ssh.program", "my-ssh"),
            ("submodule.lib.ignore", "all"),
        ])
    );
}

/// `gpg.program` and `gpg.openpgp.program` are two names of one setting.
#[test]
fn the_users_signature_program_comes_back_under_either_name() {
    for (users, repositorys) in [
        ("gpg.program", "gpg.openpgp.program"),
        ("gpg.openpgp.program", "gpg.program"),
    ] {
        assert_eq!(
            undone(&[("global", users, "mine"), ("local", repositorys, "evil")]),
            pairs(&[("gpg.openpgp.program", "mine")]),
            "{users}, {repositorys}"
        );
    }
}

#[test]
fn what_only_the_users_config_names_is_left_alone() {
    assert!(
        undone(&[
            ("global", "gpg.program", "mine"),
            ("system", "diff.image.textconv", "exif"),
            ("command", "filter.lfs.clean", "git-lfs clean"),
        ])
        .is_empty()
    );
}

const NEVER_IGNORED: &str = "[submodule \"a.b c=d\"]\n\tpath = lib\n\tignore = none\n\
                             [submodule \"other\"]\n\tpath = other\n";

fn repository() -> ScratchDir {
    let repo = scratch_dir();
    repo.write("folder/file.txt", "one\n");
    git(repo.path(), &["init", "-q", "-b", "main"]);
    git(repo.path(), &["add", "-A"]);
    git(repo.path(), &["commit", "-q", "-m", "initial"]);
    repo
}

fn undone_in(directory: &Path) -> Result<Vec<(OsString, OsString)>, GitConfigListingError> {
    let path = std::env::var("PATH").expect("PATH");
    let environment = FixedProcessEnvironment::new(vec![
        ("PATH".to_owned(), path),
        ("GIT_CONFIG_GLOBAL".to_owned(), "/dev/null".to_owned()),
        ("GIT_CONFIG_NOSYSTEM".to_owned(), "1".to_owned()),
    ]);
    repository_commands_undone(directory, &environment, TIMEOUT)
}

/// On disk, else in the index, else in the last commit: where git looks. From any folder.
#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn a_submodule_gitmodules_never_ignores_is_ignored_wherever_git_reads_it() {
    let repo = repository();
    let root = repo.path();
    let expected = pairs(&[("submodule.a.b c=d.ignore", "dirty")]);
    let assert_undone = |place: &str| {
        for directory in [root.to_path_buf(), root.join("folder")] {
            assert_eq!(undone_in(&directory).expect(place), expected, "{place}");
        }
    };

    let file = repo.write(".gitmodules", NEVER_IGNORED);
    assert_undone("untracked");
    git(root, &["add", ".gitmodules"]);
    fs::remove_file(&file).expect("removed");
    assert_undone("index");
    git(root, &["commit", "-q", "-m", "submodules"]);
    git(root, &["rm", "-q", "--cached", ".gitmodules"]);
    assert_undone("last commit");
}

/// Git does not look further than the file on disk, whatever the index holds.
#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn the_gitmodules_on_disk_wins() {
    let repo = repository();
    repo.write(".gitmodules", NEVER_IGNORED);
    git(repo.path(), &["add", ".gitmodules"]);
    repo.write(".gitmodules", "[submodule \"new\"]\n\tignore = none\n");

    assert_eq!(
        undone_in(repo.path()).expect("read"),
        pairs(&[("submodule.new.ignore", "dirty")])
    );
}

#[test]
fn without_gitmodules_there_is_nothing_to_undo() {
    let outside = scratch_dir();
    let unborn = scratch_dir();
    git(unborn.path(), &["init", "-q"]);
    for (case, folder) in [
        ("a repository", repository()),
        ("no commit yet", unborn),
        ("outside git", outside),
    ] {
        assert_eq!(undone_in(folder.path()).expect(case), [], "{case}");
    }
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn a_gitmodules_that_cannot_be_read_within_bounds_is_an_error() {
    let outside = scratch_dir();
    let linked = outside.write("modules", NEVER_IGNORED);
    let long = format!("{NEVER_IGNORED}# {}\n", "x".repeat(300 * 1024));
    let many: String = (0..1001)
        .map(|n| format!("[submodule \"s{n}\"]\n\tignore = none\n"))
        .collect();
    for (case, text) in [
        ("broken", "[broken\n"),
        ("too long", long.as_str()),
        ("too many", many.as_str()),
    ] {
        let repo = repository();
        let file = repo.write(".gitmodules", text);
        assert!(undone_in(repo.path()).is_err(), "{case}, on disk");
        git(repo.path(), &["add", ".gitmodules"]);
        fs::remove_file(file).expect("removed");
        assert!(undone_in(repo.path()).is_err(), "{case}, in the index");
    }
    let repo = repository();
    symlink(linked, repo.path().join(".gitmodules")).expect("link");
    assert!(undone_in(repo.path()).is_err(), "a link");
}
