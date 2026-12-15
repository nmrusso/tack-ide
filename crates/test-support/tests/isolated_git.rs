//! `isolated_git` ignores the user's and the system's git config, never acts on a repository
//! named by the environment, and commits as a fixed identity.

use std::ffi::OsStr;
use std::fs;

use test_support::{git, isolated_git, scratch_dir};

#[test]
fn commits_without_signing_when_the_global_config_asks_for_signatures() {
    let home = scratch_dir();
    // Signing would run `/bin/false` and fail the commit (never a pinentry prompt).
    home.write(
        ".gitconfig",
        "[commit]\n\tgpgsign = true\n[gpg]\n\tprogram = /bin/false\n[core]\n\thooksPath = /nonexistent\n",
    );
    home.write(
        ".config/git/config",
        "[commit]\n\tgpgsign = true\n[gpg]\n\tprogram = /bin/false\n",
    );
    let repo = scratch_dir();
    git(repo.path(), &["init", "-q", "-b", "main"]);
    repo.write("README.md", "# app\n");
    git(repo.path(), &["add", "-A"]);

    let committed = isolated_git(repo.path())
        .env("HOME", home.path())
        .env("XDG_CONFIG_HOME", home.path().join(".config"))
        .args(["commit", "-q", "-m", "initial"])
        .output()
        .expect("git runs");

    assert!(
        committed.status.success(),
        "{}",
        String::from_utf8_lossy(&committed.stderr)
    );
    let signature = git(repo.path(), &["log", "-1", "--format=%G?"]);
    assert_eq!(signature, "N", "the commit is not signed");
}

#[test]
fn commits_as_a_fixed_identity() {
    let repo = scratch_dir();
    git(repo.path(), &["init", "-q", "-b", "main"]);
    git(
        repo.path(),
        &["commit", "-q", "--allow-empty", "-m", "first"],
    );

    assert_eq!(
        git(
            repo.path(),
            &["log", "-1", "--format=%an <%ae> / %cn <%ce>"]
        ),
        "Test <test@example.com> / Test <test@example.com>"
    );
}

#[test]
fn never_inherits_a_repository_named_by_the_environment() {
    let repo = scratch_dir();
    let command = isolated_git(repo.path());

    for variable in ["GIT_DIR", "GIT_WORK_TREE", "GIT_INDEX_FILE"] {
        let set = command
            .get_envs()
            .find(|(name, _)| *name == OsStr::new(variable))
            .map(|(_, value)| value);
        assert_eq!(set, Some(None), "{variable} is removed");
    }
    assert_eq!(command.get_current_dir(), Some(repo.path()));
}

#[test]
fn git_returns_the_trimmed_output() {
    let repo = scratch_dir();
    git(repo.path(), &["init", "-q", "-b", "trunk"]);

    assert_eq!(
        git(repo.path(), &["symbolic-ref", "--short", "HEAD"]),
        "trunk"
    );
    assert!(fs::metadata(repo.path().join(".git")).is_ok());
}
