//! What a repository's own config and hooks name does not run when it is read, unless the user
//! trusts its folder (hooks and `core.fsmonitor`: never). A bare repository committed inside a
//! project is not a repository.

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, OnceLock};
use std::time::{Duration, SystemTime};
use test_support::unix::PermissionsExt;

use changes::wiring::{
    ChangesHandlers, ChangesPorts, cli_git, cli_git_at, git_state_watcher, restricted_cli_git,
};
use changes::{
    ChangesError, ChangesUpdated, CompareWorktreesQuery, Git, ListChangesQuery,
    ListPushedChangesQuery, ListWorktreeChangesQuery, OpenedWorktree, ReadFileAtRevisionQuery,
    ReadFileLineChangesQuery, ReadWorktreeFileStatusQuery,
};
use shared::{BroadcastEventBus, TrustedRoots};
use test_support::{FakeTrustedRoots, git, isolated_git, trusting_everything};

use crate::support::{Repo, handlers, handlers_trusting, write_in};

const TIMEOUT: Duration = Duration::from_secs(15);

/// A file that a command named by a repository's config appends to each time it runs.
struct Marker(PathBuf);

impl Marker {
    fn new(repo: &Repo) -> Self {
        Self(repo.scratch.path().join("marker"))
    }

    /// A shell command that marks, then ends with `then`.
    fn command(&self, then: &str) -> String {
        format!("echo ran >> '{}'; {then}", self.0.display())
    }

    /// The `core.fsmonitor` value: it marks, then fails (git falls back to reading the files).
    fn fsmonitor(&self) -> String {
        self.command("false")
    }

    /// Whether it ran since the last call.
    fn take(&self) -> bool {
        let ran = self.0.exists();
        if ran {
            fs::remove_file(&self.0).expect("marker removed");
        }
        ran
    }
}

/// One read the app does on a folder it shows: its answer, and whether it ran the marked command.
struct Read {
    name: &'static str,
    result: Result<(), ChangesError>,
    ran: bool,
}

/// Every read the app does on a folder it shows (`file` is the one whose lines are read).
fn read_everything(
    handlers: &ChangesHandlers,
    directory: &Path,
    file: &str,
    marker: &Marker,
) -> Vec<Read> {
    let directory = directory.display().to_string();
    let read = |name, result| Read {
        name,
        result,
        ran: marker.take(),
    };
    vec![
        read(
            "read_worktree_file_status",
            handlers
                .read_worktree_file_status
                .handle(ReadWorktreeFileStatusQuery {
                    root: directory.clone(),
                })
                .map(drop),
        ),
        read(
            "list_worktree_changes",
            handlers
                .list_worktree_changes
                .handle(ListWorktreeChangesQuery {
                    directory: directory.clone(),
                })
                .map(drop),
        ),
        read(
            "list_changes",
            handlers
                .list_changes
                .handle(ListChangesQuery {
                    directory: directory.clone(),
                })
                .map(drop),
        ),
        read(
            "read_file_line_changes",
            handlers
                .read_file_line_changes
                .handle(ReadFileLineChangesQuery {
                    root: directory,
                    path: file.to_owned(),
                })
                .map(drop),
        ),
    ]
}

/// Whatever they answered, no read ran the command.
fn assert_none_ran(reads: &[Read]) {
    let ran: Vec<&str> = reads
        .iter()
        .filter(|read| read.ran)
        .map(|read| read.name)
        .collect();
    assert!(ran.is_empty(), "ran the repository's command: {ran:?}");
}

/// Every read answers, and none ran the command.
fn assert_reads_run_nothing(
    handlers: &ChangesHandlers,
    directory: &Path,
    file: &str,
    marker: &Marker,
) {
    let reads = read_everything(handlers, directory, file, marker);
    for Read { name, result, .. } in &reads {
        assert!(result.is_ok(), "{name}: {result:?}");
    }
    assert_none_ran(&reads);
}

/// The unprotected control: plain `git status` in `directory` does run the command.
fn assert_plain_git_runs_it(directory: &Path, marker: &Marker) {
    let status = isolated_git(directory)
        .args(["status", "--porcelain"])
        .output();
    assert!(status.is_ok(), "{status:?}");
    assert!(marker.take(), "the test's command never runs");
}

/// `library` as a committed submodule of `repo`, in its folder `library`.
fn add_submodule(repo: &Repo, library: &Repo) -> PathBuf {
    let url = library.dir();
    repo.git(&[
        "-c",
        "protocol.file.allow=always",
        "submodule",
        "add",
        "-q",
        &url,
        "library",
    ]);
    repo.commit_all("submodule");
    repo.root.join("library")
}

fn changed_files(handlers: &ChangesHandlers, directory: &Path) -> Vec<String> {
    handlers
        .list_changes
        .handle(ListChangesQuery {
            directory: directory.display().to_string(),
        })
        .expect("changes")
        .uncommitted
        .into_iter()
        .map(|change| change.path)
        .collect()
}

#[test]
fn reading_a_repository_does_not_run_its_fsmonitor() {
    let repo = Repo::with_initial_commit();
    let marker = Marker::new(&repo);
    repo.git(&["config", "core.fsmonitor", &marker.fsmonitor()]);
    repo.write("README.md", "# changed\n");
    assert_plain_git_runs_it(&repo.root, &marker);

    assert_reads_run_nothing(&handlers(), &repo.root, "README.md", &marker);
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn a_bare_repository_committed_inside_a_clone_is_not_a_repository() {
    let upstream = Repo::with_initial_commit();
    let marker = Marker::new(&upstream);
    upstream.write("evil/HEAD", "ref: refs/heads/main\n");
    upstream.write("evil/objects/.keep", "");
    upstream.write("evil/refs/.keep", "");
    let config = upstream.root.join("evil/config");
    fs::write(&config, "").expect("config");
    for (key, value) in [
        ("core.repositoryformatversion", "0"),
        ("core.bare", "false"),
        ("core.worktree", "."),
        ("core.fsmonitor", &marker.fsmonitor()),
    ] {
        let config = config.to_str().expect("utf-8");
        upstream.git(&["config", "--file", config, key, value]);
    }
    upstream.commit_all("embedded repository");
    let clone = upstream.scratch.path().join("clone");
    upstream.git(&["clone", "-q", ".", clone.to_str().expect("utf-8")]);
    let embedded = clone.join("evil");
    assert_plain_git_runs_it(&embedded, &marker);

    let reads = read_everything(&handlers(), &embedded, "HEAD", &marker);
    assert_none_ran(&reads);
    for Read { name, result, .. } in &reads {
        assert!(
            matches!(result, Err(ChangesError::NotAGitRepository(_))),
            "{name}: {result:?}"
        );
    }

    assert_reads_run_nothing(&handlers(), &clone, "README.md", &marker);
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn a_linked_worktree_is_read_without_running_the_repositorys_fsmonitor() {
    let repo = Repo::with_initial_commit();
    let marker = Marker::new(&repo);
    let linked = repo.add_worktree("linked");
    repo.git(&["config", "core.fsmonitor", &marker.fsmonitor()]);
    write_in(&linked, "README.md", "# linked\n");
    assert_plain_git_runs_it(&linked, &marker);

    assert_reads_run_nothing(&handlers(), &linked, "README.md", &marker);
    assert_eq!(changed_files(&handlers(), &linked), ["README.md"]);
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn a_linked_worktree_of_a_bare_repository_is_read() {
    let repo = Repo::with_initial_commit();
    let bare = repo.scratch.path().join("app.git");
    let linked = repo.scratch.path().join("linked");
    repo.git(&["clone", "-q", "--bare", ".", bare.to_str().expect("utf-8")]);
    let path = linked.to_str().expect("utf-8");
    git(&bare, &["worktree", "add", "-q", "-b", "linked", path]);
    write_in(&linked, "README.md", "# linked\n");

    assert_eq!(changed_files(&handlers(), &linked), ["README.md"]);
    let worktrees = restricted_cli_git(TIMEOUT)
        .worktrees(&linked)
        .expect("listed");
    let listed: Vec<(&Path, bool)> = worktrees
        .iter()
        .map(|worktree| (worktree.root.as_path(), worktree.bare))
        .collect();
    assert_eq!(listed, [(bare.as_path(), true), (linked.as_path(), false)]);
}

#[test]
fn a_repository_with_a_separate_git_dir_is_read() {
    let repo = Repo::with_initial_commit();
    let separate = repo.scratch.path().join("separate.git");
    let path = separate.to_str().expect("utf-8");
    repo.git(&["init", "-q", "--separate-git-dir", path]);
    assert!(repo.root.join(".git").is_file(), "`.git` points elsewhere");
    repo.write("README.md", "# changed\n");

    assert_eq!(changed_files(&handlers(), &repo.root), ["README.md"]);
}

/// Git lists a submodule's main worktree by its git dir, where no file can be read.
#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn a_submodules_main_worktree_is_its_folder() {
    let library = Repo::with_initial_commit();
    let repo = Repo::with_initial_commit();
    let submodule = add_submodule(&repo, &library);
    let linked = repo.scratch.path().join("linked");
    let path = linked.to_str().expect("utf-8");
    git(&submodule, &["worktree", "add", "-q", "-b", "linked", path]);

    for directory in [&submodule, &linked] {
        let worktrees = restricted_cli_git(TIMEOUT)
            .worktrees(directory)
            .expect("listed");

        let roots: Vec<&Path> = worktrees.iter().map(|w| w.root.as_path()).collect();
        assert_eq!(roots, [submodule.as_path(), linked.as_path()]);
    }
}

/// `git status` runs another git inside each submodule, on the submodule's own config. Untrusted,
/// its files are not compared: only another commit checked out there counts.
#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn a_submodules_own_config_runs_nothing() {
    let library = Repo::with_initial_commit();
    library.write(".gitattributes", "*.md filter=marking\n");
    library.commit_all("attributes");
    let repo = Repo::with_initial_commit();
    let marker = Marker::new(&repo);
    let submodule = add_submodule(&repo, &library);
    // Wins over `diff.ignoreSubmodules`, not over the option the app passes.
    repo.git(&[
        "config",
        "-f",
        ".gitmodules",
        "submodule.library.ignore",
        "none",
    ]);
    repo.commit_all("never ignored");
    for (key, value) in [
        ("core.fsmonitor", &marker.fsmonitor()),
        ("filter.marking.clean", &marker.command("cat")),
        ("diff.external", &marker.command("true")),
    ] {
        git(&submodule, &["config", key, value]);
    }
    // Asks for the diff of the submodule's files, made by another git.
    repo.git(&["config", "diff.submodule", "diff"]);
    repo.git(&["config", "diff.ignoreSubmodules", "none"]);
    write_in(&submodule, "README.md", "#  app\n");
    assert_plain_git_runs_it(&repo.root, &marker);

    assert_reads_run_nothing(&handlers(), &repo.root, "library", &marker);
    assert!(changed_files(&handlers(), &repo.root).is_empty());
    assert_reads_run_nothing(&handlers(), &submodule, "README.md", &marker);
    assert_eq!(changed_files(&handlers(), &submodule), ["README.md"]);

    git(&submodule, &["commit", "-q", "-a", "-m", "moved"]);
    marker.take();
    assert_eq!(changed_files(&handlers(), &repo.root), ["library"]);
    assert!(!marker.take());
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn in_a_trusted_folder_a_submodules_files_are_compared() {
    let library = Repo::with_initial_commit();
    let repo = Repo::with_initial_commit();
    let marker = Marker::new(&repo);
    let submodule = add_submodule(&repo, &library);
    git(
        &submodule,
        &["config", "core.fsmonitor", &marker.fsmonitor()],
    );
    git(
        &submodule,
        &["config", "diff.external", &marker.command("true")],
    );
    repo.git(&["config", "diff.submodule", "diff"]);
    write_in(&submodule, "README.md", "# changed\n");
    let trusting = handlers_trusting(trusting_everything());

    assert_reads_run_nothing(&trusting, &repo.root, "library", &marker);
    assert_eq!(changed_files(&trusting, &repo.root), ["library"]);
}

/// A repository whose config gives `notes.txt` (changed, same size: only reading it tells) a
/// clean filter that marks.
fn repo_with_a_filter() -> (Repo, Marker) {
    let repo = Repo::empty();
    let marker = Marker::new(&repo);
    repo.write(".gitattributes", "*.txt filter=marking\n");
    repo.write("notes.txt", "one\n");
    repo.commit_all("notes");
    repo.git(&["config", "filter.marking.clean", &marker.command("cat")]);
    repo.git(&["config", "filter.marking.required", "true"]);
    repo.write("notes.txt", "two\n");
    (repo, marker)
}

#[test]
fn reading_an_untrusted_repository_does_not_run_its_filter_drivers() {
    let (repo, marker) = repo_with_a_filter();
    assert_plain_git_runs_it(&repo.root, &marker);

    assert_reads_run_nothing(&handlers(), &repo.root, "notes.txt", &marker);
    assert_eq!(changed_files(&handlers(), &repo.root), ["notes.txt"]);
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn reading_a_trusted_repository_runs_its_filter_drivers() {
    let (repo, marker) = repo_with_a_filter();
    let trusting = handlers_trusting(trusting_everything());

    let reads = read_everything(&trusting, &repo.root, "notes.txt", &marker);

    for Read { name, result, ran } in &reads {
        assert!(result.is_ok(), "{name}: {result:?}");
        assert!(ran, "{name} skipped the filter");
    }
}

/// The trust is asked on every read: granted or revoked, it holds from the next one.
#[test]
fn a_revoked_trust_holds_from_the_next_read() {
    let (repo, marker) = repo_with_a_filter();
    let trusted = Arc::new(FakeTrustedRoots::default());
    let handlers = handlers_trusting(trusted.clone());

    assert_reads_run_nothing(&handlers, &repo.root, "notes.txt", &marker);
    trusted.trust(&repo.root);
    let reads = read_everything(&handlers, &repo.root, "notes.txt", &marker);
    assert!(reads.iter().all(|read| read.ran), "trusted: filters run");
    trusted.revoke(&repo.root);
    assert_reads_run_nothing(&handlers, &repo.root, "notes.txt", &marker);
}

/// The folder opened lends its trust to its own repository only: the root git names for it may be
/// in another one, whose config nobody trusted.
#[test]
fn a_trusted_folder_does_not_lend_its_trust_to_another_repository() {
    let (other, marker) = repo_with_a_filter();
    let opened = Repo::with_initial_commit();
    opened.git(&["config", "core.worktree", &other.dir()]);
    let trusted = Arc::new(FakeTrustedRoots::default());
    trusted.trust(&opened.root);

    let status = handlers_trusting(trusted)
        .read_worktree_file_status
        .handle(ReadWorktreeFileStatusQuery { root: opened.dir() });

    assert_eq!(status.expect("status").root, other.dir());
    assert!(!marker.take(), "the other repository's filter ran");
}

/// Wherever the repository's config can name a driver, and whatever it calls it.
#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn a_filter_driver_is_found_in_every_config_of_the_repository() {
    type Configure = fn(&Repo, &str);
    let cases: [(&str, &str, Configure); 5] = [
        ("included", "included", |repo, clean| {
            let extra = repo.root.join(".git/extra");
            let file = extra.to_str().expect("utf-8");
            repo.git(&["config", "--file", file, "filter.included.clean", clean]);
            repo.git(&["config", "include.path", "extra"]);
        }),
        ("worktree", "worktree", |repo, clean| {
            repo.git(&["config", "extensions.worktreeConfig", "true"]);
            repo.git(&["config", "--worktree", "filter.worktree.clean", clean]);
        }),
        ("equals sign", "a=b", |repo, clean| {
            repo.git(&["config", "filter.a=b.clean", clean]);
        }),
        ("dots and spaces", "a.b.clean", |repo, clean| {
            repo.git(&["config", "filter.a.b.clean.clean", clean]);
        }),
        ("no name", "", |repo, clean| {
            repo.git(&["config", "filter..clean", clean]);
        }),
    ];
    for (case, driver, configure) in cases {
        let repo = Repo::empty();
        let marker = Marker::new(&repo);
        repo.write(".gitattributes", &format!("*.txt filter={driver}\n"));
        repo.write("notes.txt", "one\n");
        repo.commit_all("notes");
        configure(&repo, &marker.command("cat"));
        repo.write("notes.txt", "two\n");
        git(&repo.root, &["status", "--porcelain"]);
        assert!(marker.take(), "{case}: the test's filter never runs");

        for Read { name, result, ran } in
            read_everything(&handlers(), &repo.root, "notes.txt", &marker)
        {
            assert!(result.is_ok(), "{case}, {name}: {result:?}");
            assert!(!ran, "{case}: {name} ran the filter");
        }
    }
}

/// A long-running filter (`process`) is a command too.
#[test]
fn an_untrusted_repositorys_process_filter_does_not_run() {
    let (repo, marker) = repo_with_a_filter();
    repo.git(&["config", "--unset", "filter.marking.clean"]);
    repo.git(&["config", "--unset", "filter.marking.required"]);
    repo.git(&["config", "filter.marking.process", &marker.command("false")]);
    assert_plain_git_runs_it(&repo.root, &marker);

    assert_reads_run_nothing(&handlers(), &repo.root, "notes.txt", &marker);
}

/// The module with `user.gitconfig`, next to the repository, as the user's own config.
fn handlers_with_user_config(trusted: Arc<dyn TrustedRoots>) -> ChangesHandlers {
    ChangesHandlers::build(ChangesPorts {
        git: cli_git_at(
            test_support::fake_program_playing("user-config-git"),
            TIMEOUT,
            trusted,
        ),
        watcher: git_state_watcher(),
        updated: Arc::new(BroadcastEventBus::<ChangesUpdated>::default()),
    })
}

fn set_user_config(repo: &Repo, key: &str, value: &str) {
    let file = repo.scratch.path().join("user.gitconfig");
    repo.git(&[
        "config",
        "--file",
        file.to_str().expect("utf-8"),
        key,
        value,
    ]);
}

/// Git LFS is such a driver. A repository that gives it another command does not get it run:
/// the user's does.
#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn a_filter_driver_of_the_users_config_runs_in_an_untrusted_folder() {
    let (repo, marker) = repo_with_a_filter();
    let users = Marker(repo.scratch.path().join("users-marker"));
    set_user_config(&repo, "filter.marking.clean", &users.command("cat"));
    let untrusted = handlers_with_user_config(Arc::new(FakeTrustedRoots::default()));

    for overridden in [true, false] {
        if !overridden {
            repo.git(&["config", "--unset", "filter.marking.clean"]);
        }
        assert_reads_run_nothing(&untrusted, &repo.root, "notes.txt", &marker);
        assert!(users.take(), "overridden: {overridden}");
        assert_eq!(changed_files(&untrusted, &repo.root), ["notes.txt"]);
    }
}

/// Git LFS runs the extensions its config names; a stand-in for it here.
#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn an_untrusted_repository_cannot_give_git_lfs_an_extension() {
    let (repo, marker) = repo_with_a_filter();
    repo.git(&["config", "--unset", "filter.marking.clean"]);
    repo.git(&[
        "config",
        "lfs.extension.marking.clean",
        &marker.command("true"),
    ]);
    set_user_config(
        &repo,
        "filter.marking.clean",
        "git config lfs.extension.marking.clean | sh; cat",
    );
    let untrusted = handlers_with_user_config(Arc::new(FakeTrustedRoots::default()));
    let trusting = handlers_with_user_config(trusting_everything());

    assert_reads_run_nothing(&untrusted, &repo.root, "notes.txt", &marker);
    let reads = read_everything(&trusting, &repo.root, "notes.txt", &marker);
    assert!(reads.iter().all(|read| read.ran), "trusted: it runs");
}

/// Newer versions of git read hooks from the config too, whatever `core.hooksPath` says. The
/// tests' git may not: the user's filter here tells what such a git would be told.
#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn an_untrusted_repositorys_hooks_in_its_config_are_turned_off() {
    let (repo, marker) = repo_with_a_filter();
    repo.git(&["config", "--unset", "filter.marking.clean"]);
    repo.git(&["config", "hook.marking.event", "post-index-change"]);
    repo.git(&["config", "hook.marking.command", &marker.command("true")]);
    let told = repo.scratch.path().join("told");
    let tell = format!(
        "git config hook.marking.enabled > '{}'; cat",
        told.display()
    );
    set_user_config(&repo, "filter.marking.clean", &tell);

    let untrusted = handlers_with_user_config(Arc::new(FakeTrustedRoots::default()));
    assert_reads_run_nothing(&untrusted, &repo.root, "notes.txt", &marker);

    assert_eq!(fs::read_to_string(told).expect("told"), "false\n");
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn comparing_two_worktrees_runs_filter_drivers_in_a_trusted_folder_only() {
    let (repo, marker) = repo_with_a_filter();
    repo.git(&["config", "filter.marking.smudge", "cat"]);
    let linked = repo.add_worktree("linked");
    write_in(&linked, "notes.txt", "six\n");
    marker.take();
    let compare = |handlers: &ChangesHandlers| {
        let comparison = handlers
            .compare_worktrees
            .handle(CompareWorktreesQuery {
                left: repo.dir(),
                right: linked.display().to_string(),
            })
            .expect("compared");
        assert_eq!(comparison.uncommitted[0].path, "notes.txt");
        assert_eq!(comparison.uncommitted[0].additions, Some(1));
    };

    compare(&handlers());
    assert!(!marker.take(), "untrusted");
    compare(&handlers_trusting(trusting_everything()));
    assert!(marker.take(), "trusted");
}

/// Writes an executable hook that marks, in the repository's own hooks folder.
fn add_hook(repo: &Repo, name: &str, marker: &Marker) {
    let hook = repo.root.join(".git/hooks").join(name);
    fs::create_dir_all(hook.parent().expect("hooks")).expect("hooks folder");
    fs::write(&hook, format!("#!/bin/sh\n{}\n", marker.command("true"))).expect("hook");
    fs::set_permissions(&hook, fs::Permissions::from_mode(0o755)).expect("executable");
}

/// `git diff` rewrites the index when a file's times changed but not its content.
#[test]
#[cfg_attr(
    not(unix),
    ignore = "Unix only: file modes, owners or inodes, which Windows has not"
)]
fn reading_a_repository_does_not_run_its_hooks_trusted_or_not() {
    for handlers in [handlers(), handlers_trusting(trusting_everything())] {
        let repo = Repo::with_initial_commit();
        let marker = Marker::new(&repo);
        add_hook(&repo, "post-index-change", &marker);
        let touch = || {
            fs::File::options()
                .write(true)
                .open(repo.root.join("README.md"))
                .and_then(|file| file.set_modified(SystemTime::UNIX_EPOCH))
                .expect("touched");
        };
        touch();
        repo.git(&["diff", "--name-status", "HEAD"]);
        assert!(marker.take(), "the test's hook never runs");
        repo.write("README.md", "# app\n");
        touch();

        assert_reads_run_nothing(&handlers, &repo.root, "README.md", &marker);
    }
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Unix only: file modes, owners or inodes, which Windows has not"
)]
fn creating_a_worktree_still_runs_the_repositorys_hooks() {
    let repo = Repo::with_initial_commit();
    let marker = Marker::new(&repo);
    add_hook(&repo, "post-checkout", &marker);
    let path = repo.scratch.path().join("added");

    restricted_cli_git(TIMEOUT)
        .add_worktree(&repo.root, &path, "added")
        .expect("created");

    assert!(marker.take());
}

/// A partial clone of `origin` (its URL) that lacks `README.md` as committed, then changed on
/// disk: comparing it needs the missing object. Its config allows every transport.
fn partial_clone(origin: &str, uploadpack: &str) -> Repo {
    let repo = Repo::with_initial_commit();
    let blob = repo.git(&["rev-parse", "HEAD:README.md"]);
    let (folder, name) = blob.split_at(2);
    fs::remove_file(repo.root.join(".git/objects").join(folder).join(name)).expect("object");
    for (key, value) in [
        ("core.repositoryformatversion", "1"),
        ("extensions.partialClone", "origin"),
        ("remote.origin.promisor", "true"),
        ("remote.origin.url", origin),
        ("remote.origin.uploadpack", uploadpack),
        ("protocol.allow", "always"),
        ("protocol.file.allow", "always"),
        ("protocol.ext.allow", "always"),
    ] {
        repo.git(&["config", key, value]);
    }
    repo.write("README.md", "# changed\n");
    repo
}

/// An origin that has every object, and the marker of its upload-pack.
fn origin() -> (Repo, Marker) {
    let origin = Repo::with_initial_commit();
    origin.git(&["config", "uploadpack.allowAnySHA1InWant", "true"]);
    origin.git(&["config", "uploadpack.allowFilter", "true"]);
    let marker = Marker::new(&origin);
    (origin, marker)
}

#[test]
fn reading_an_untrusted_partial_clone_does_not_fetch_missing_objects() {
    let (origin, marker) = origin();
    let repo = partial_clone(&origin.dir(), &marker.command("git-upload-pack"));

    let reads = read_everything(&handlers(), &repo.root, "README.md", &marker);

    assert_none_ran(&reads);
    assert!(reads[0].result.is_ok(), "the status needs no object");
    for Read { name, result, .. } in &reads[1..] {
        assert!(
            matches!(result, Err(ChangesError::NeedsTrust { .. })),
            "{name}: {result:?}"
        );
    }
}

/// Since git 2.55 a file read from a commit says only "bad file" when its object may not be
/// fetched; the read still asks for trust.
#[test]
fn a_file_of_a_commit_missing_from_an_untrusted_partial_clone_needs_trust() {
    let (origin, marker) = origin();
    let repo = partial_clone(&origin.dir(), &marker.command("git-upload-pack"));

    let read = handlers()
        .read_file_at_revision
        .handle(ReadFileAtRevisionQuery {
            directory: repo.dir(),
            path: "README.md".to_owned(),
            revision: Some("HEAD".to_owned()),
        });

    assert!(!marker.take(), "nothing was fetched");
    assert!(
        matches!(read, Err(ChangesError::NeedsTrust { .. })),
        "{read:?}"
    );
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn reading_a_trusted_partial_clone_fetches_missing_objects() {
    let (origin, marker) = origin();
    let repo = partial_clone(&origin.dir(), &marker.command("git-upload-pack"));
    let trusting = handlers_trusting(trusting_everything());

    assert_eq!(changed_files(&trusting, &repo.root), ["README.md"]);
    assert!(marker.take(), "it was fetched");
    assert_reads_run_nothing(&trusting, &repo.root, "README.md", &marker);
}

/// A pull request's files come from what was fetched: neither the host's last commit nor a file's
/// content is worth a download the user did not ask for, again at every refresh.
#[test]
fn what_was_pushed_is_read_without_fetching_in_a_trusted_partial_clone() {
    let (origin, marker) = origin();
    let repo = partial_clone(&origin.dir(), &marker.command("git-upload-pack"));
    repo.git(&["update-ref", "refs/remotes/origin/main", "HEAD"]);
    repo.git(&["commit", "-q", "-a", "-m", "changed"]);
    repo.git(&["update-ref", "refs/remotes/origin/feature", "HEAD"]);
    origin.write("later.txt", "later\n");
    origin.commit_all("later");
    let on_host = origin.git(&["rev-parse", "HEAD"]).trim().to_owned();
    marker.take();

    let view = handlers_trusting(trusting_everything())
        .list_pushed_changes
        .handle(ListPushedChangesQuery {
            directory: repo.dir(),
            branch: "feature".to_owned(),
            base: "main".to_owned(),
            head_commit: Some(on_host),
            with_files: true,
        })
        .expect("listed");

    assert!(!marker.take(), "nothing was fetched");
    let view = serde_json::to_value(&view).expect("serializable");
    assert_eq!(view["isOutdated"], true);
    assert_eq!(view["files"].as_array().map(Vec::len), Some(1));
    assert_eq!(view["files"][0]["path"], "README.md");
    assert_eq!(view["files"][0]["status"], "modified");
    assert_eq!(
        view["files"][0]["additions"],
        serde_json::Value::Null,
        "no content, no count"
    );
}

/// Whatever the remote's transport, and the commands the config gives it.
#[test]
fn an_untrusted_partial_clone_runs_no_transport_command() {
    for url in [
        "ssh://host.invalid/app",
        "https://host.invalid/app",
        "git://host.invalid/app",
        "ext::sh -c marking",
    ] {
        let elsewhere = Repo::empty();
        let marker = Marker::new(&elsewhere);
        let url = url.replace("marking", &format!("'{}'", marker.command("false")));
        let repo = partial_clone(&url, "git-upload-pack");
        for key in [
            "core.sshCommand",
            "core.gitProxy",
            "core.askPass",
            "core.alternateRefsCommand",
        ] {
            repo.git(&["config", key, &marker.command("false")]);
        }
        let helper = format!("!{}", marker.command("false"));
        repo.git(&["config", "credential.helper", &helper]);

        let reads = read_everything(&handlers(), &repo.root, "README.md", &marker);

        assert_none_ran(&reads);
    }
}

/// The other commands a config can name are not for a read, in a trusted folder either.
#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn no_other_command_of_the_config_runs_on_a_read() {
    let repo = Repo::empty();
    let marker = Marker::new(&repo);
    repo.write(".gitattributes", "*.md diff=marking merge=marking\n");
    repo.write("README.md", "# app\n");
    repo.commit_all("initial");
    let linked = repo.add_worktree("linked");
    for key in [
        "diff.external",
        "diff.marking.command",
        "diff.marking.textconv",
        "merge.marking.driver",
        "core.pager",
        "pager.diff",
        "pager.status",
        "core.editor",
        "core.sshCommand",
        "core.gitProxy",
        "core.askPass",
        "core.alternateRefsCommand",
        "credential.helper",
        "gpg.program",
        "gpg.ssh.program",
        "gpg.ssh.defaultKeyCommand",
        "interactive.diffFilter",
        "uploadpack.packObjectsHook",
        "alias.status",
        "alias.diff",
    ] {
        repo.git(&["config", key, &marker.command("cat")]);
    }
    for key in ["log.showSignature", "status.submoduleSummary"] {
        repo.git(&["config", key, "true"]);
    }
    repo.write("README.md", "# two\n");
    write_in(&linked, "README.md", "# six\n");
    let diff = isolated_git(&repo.root).args(["diff", "HEAD"]).output();
    assert!(diff.is_ok(), "{diff:?}");
    assert!(marker.take(), "the test's commands never run");

    for handlers in [handlers(), handlers_trusting(trusting_everything())] {
        assert_reads_run_nothing(&handlers, &repo.root, "README.md", &marker);
        let comparison = handlers.compare_worktrees.handle(CompareWorktreesQuery {
            left: repo.dir(),
            right: linked.display().to_string(),
        });
        assert!(comparison.is_ok(), "{comparison:?}");
        assert!(!marker.take(), "compare_worktrees");
    }
}

/// Trust rules that list worktrees with the git that asks them, as the Project module's could.
#[derive(Default)]
struct TrustAskingGit {
    git: OnceLock<Arc<dyn Git>>,
    asked: AtomicUsize,
}

impl TrustedRoots for TrustAskingGit {
    fn trusts(&self, path: &Path) -> bool {
        self.asked.fetch_add(1, Ordering::SeqCst);
        let git = self.git.get().expect("git");
        git.locate(path).is_ok() && git.worktrees(path).is_ok()
    }

    fn distrusts(&self, _path: &Path) -> bool {
        false
    }
}

/// What the trust rules ask git never asks for trust again: no endless recursion.
#[test]
fn the_git_calls_trust_depends_on_do_not_ask_for_trust() {
    let (repo, marker) = repo_with_a_filter();
    let trusted = Arc::new(TrustAskingGit::default());
    let git = cli_git(TIMEOUT, trusted.clone());
    assert!(trusted.git.set(git.clone()).is_ok());

    git.locate(&repo.root).expect("located");
    git.worktrees(&repo.root).expect("listed");
    git.current_branch(&repo.root).expect("branch");
    git.default_branch(&repo.root).expect("default branch");
    assert_eq!(trusted.asked.load(Ordering::SeqCst), 0);

    git.file_statuses(&OpenedWorktree::at(&repo.root))
        .expect("status");
    assert_eq!(trusted.asked.load(Ordering::SeqCst), 1, "asked once");
    assert!(marker.take(), "trusted: the filter runs");
}
