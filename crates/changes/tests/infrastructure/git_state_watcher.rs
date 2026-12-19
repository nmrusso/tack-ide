//! A worktree's `.git` file is the repository's to write, so the git state watcher reads it
//! bounded: anything but a small regular file is refused at once.

use std::fs;
use std::path::Path;
use std::process::Command;
use std::sync::{Arc, mpsc};
use std::thread;
use test_support::unix::symlink;

use changes::wiring::git_state_watcher;
use changes::{ChangesError, GitLocation, GitStateListener, RefreshReason};
use test_support::TIMEOUT;

use crate::support::Repo;

struct Ignored;

impl GitStateListener for Ignored {
    fn git_state_changed(&self, _location: &GitLocation, _reasons: &[RefreshReason]) {}
}

/// Watches the worktree at `root`, failing the test when that does not answer (a FIFO waits for
/// its writer).
fn watch(root: &Path, repository: &Path) -> Result<(), ChangesError> {
    let location = GitLocation {
        root: root.to_path_buf(),
        repository: repository.to_path_buf(),
    };
    let (answer, answered) = mpsc::channel();
    thread::spawn(move || {
        let watcher = git_state_watcher();
        answer.send(watcher.watch(&location, Arc::new(Ignored)))
    });
    answered.recv_timeout(TIMEOUT).expect("answered")
}

#[test]
fn a_git_file_that_is_not_a_small_regular_file_is_refused() {
    let repo = Repo::with_initial_commit();
    let linked = repo.add_worktree("linked");
    let repository = repo.root.join(".git");
    let dot_git = linked.join(".git");
    let pointer = fs::read_to_string(&dot_git).expect("pointer");
    watch(&linked, &repository).expect("a regular one is followed");

    let elsewhere = repo.scratch.path().join("pointer");
    fs::write(&elsewhere, &pointer).expect("written");
    let fifo: (&str, &dyn Fn()) = ("a FIFO", &|| {
        let made = Command::new("mkfifo").arg(&dot_git).status();
        assert!(made.expect("mkfifo").success());
    });
    let others: [(&str, &dyn Fn()); 2] = [
        ("a link", &|| symlink(&elsewhere, &dot_git).expect("link")),
        ("an oversized file", &|| {
            let padded = format!("{pointer}{}", "\n".repeat(8 * 1024));
            fs::write(&dot_git, padded).expect("written");
        }),
    ];
    // Windows has no FIFO in a folder.
    let fifos = if cfg!(unix) { vec![fifo] } else { Vec::new() };
    for (case, replace) in fifos.into_iter().chain(others) {
        fs::remove_file(&dot_git).expect("removed");
        replace();

        let watched = watch(&linked, &repository);

        assert!(
            matches!(watched, Err(ChangesError::Watch { .. })),
            "{case}: {watched:?}"
        );
    }
}
