//! A repository read for a project that is a folder inside it: git runs at the repository's top
//! with the trust of the folder that was opened, and no other folder gains any.

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, SystemTime};

use changes::wiring::ChangesHandlers;
use changes::{
    ChangesError, CompareWorktreesQuery, ListChangesQuery, ListWorktreeChangesQuery,
    ReadFileAtRevisionQuery, ReadFileLineChangesQuery, ReadWorktreeFileStatusQuery,
    SetBaseBranchCommand,
};
use projects::wiring::ProjectHandlers;
use projects::{
    CloseProjectCommand, GetFolderTrustQuery, OpenProjectCommand, SetProjectTrustCommand,
};
use shared::SystemClock;
use storage::Database;
use test_support::{ScratchDir, close_database, git, open_migrated_database, scratch_dir};

use crate::support::data_dir;

/// The real modules, the changes read with the trust the projects give.
struct App {
    scratch: ScratchDir,
    database: Database,
    projects: ProjectHandlers,
    changes: ChangesHandlers,
}

impl App {
    fn new() -> Self {
        let scratch = scratch_dir();
        let database = open_migrated_database(&data_dir(&scratch));
        let projects = ProjectHandlers::new(database.pool().clone(), Arc::new(SystemClock));
        let changes = ChangesHandlers::new(projects.trusted_roots());
        Self {
            scratch,
            database,
            projects,
            changes,
        }
    }

    /// Opens `folder` as a project (untrusted, as every new one).
    fn open(&self, folder: &Path) -> String {
        self.projects
            .open_project
            .handle(OpenProjectCommand { path: text(folder) })
            .expect("opened")
            .id
    }

    fn set_trust(&self, project: &str, trusted: bool) {
        self.projects
            .set_project_trust
            .handle(SetProjectTrustCommand {
                project_id: project.to_owned(),
                trusted,
            })
            .expect("saved");
    }

    fn open_trusted(&self, folder: &Path) -> String {
        let project = self.open(folder);
        self.set_trust(&project, true);
        project
    }

    /// What the UI offers to trust for `folder`: whether it is trusted, and its project.
    fn offer(&self, folder: &Path) -> (bool, Option<String>) {
        let trust = self
            .projects
            .get_folder_trust
            .handle(GetFolderTrustQuery { path: text(folder) })
            .expect("decided");
        (trust.trusted, trust.project_id)
    }

    /// The uncommitted files of the worktree `folder` is in.
    fn uncommitted(&self, folder: &Path) -> Result<Vec<String>, ChangesError> {
        let changes = self.changes.list_changes.handle(ListChangesQuery {
            directory: text(folder),
        })?;
        Ok(changes.uncommitted.into_iter().map(|c| c.path).collect())
    }

    /// The uncommitted files of every worktree, the main one first; `None` when not read.
    fn overview(&self, folder: &Path) -> Result<Vec<Option<Vec<String>>>, ChangesError> {
        let overview = self
            .changes
            .list_worktree_changes
            .handle(ListWorktreeChangesQuery {
                directory: text(folder),
            })?;
        Ok(overview
            .worktrees
            .into_iter()
            .map(|entry| {
                let changes = entry.changes?;
                Some(changes.uncommitted.into_iter().map(|c| c.path).collect())
            })
            .collect())
    }

    fn statuses(&self, folder: &Path) -> Vec<String> {
        self.changes
            .read_worktree_file_status
            .handle(ReadWorktreeFileStatusQuery { root: text(folder) })
            .expect("status")
            .entries
            .into_iter()
            .map(|entry| entry.path)
            .collect()
    }

    fn changed_lines(&self, folder: &Path, path: &str) -> usize {
        self.changes
            .read_file_line_changes
            .handle(ReadFileLineChangesQuery {
                root: text(folder),
                path: path.to_owned(),
            })
            .expect("lines")
            .len()
    }

    fn compare(&self, left: &Path, right: &Path) -> Result<(), ChangesError> {
        self.changes
            .compare_worktrees
            .handle(CompareWorktreesQuery {
                left: text(left),
                right: text(right),
            })
            .map(drop)
    }

    fn close(self) {
        close_database(self.database);
    }
}

fn text(path: &Path) -> String {
    path.display().to_string()
}

fn write(root: &Path, path: &str, content: &str) {
    let file = root.join(path);
    fs::create_dir_all(file.parent().expect("parent")).expect("folders");
    fs::write(file, content).expect("written");
}

/// The repository `name`, with the folders `api` and `other`.
fn repository(app: &App, name: &str) -> PathBuf {
    let root = app.scratch.folder(name);
    git(&root, &["init", "-q", "-b", "main"]);
    write(&root, "api/notes.txt", "one\n");
    write(&root, "other/notes.txt", "one\n");
    root
}

fn commit(root: &Path) {
    git(root, &["add", "-A"]);
    git(root, &["commit", "-q", "-m", "start"]);
}

fn add_worktree(root: &Path, name: &str) -> PathBuf {
    let path = root.with_file_name(name);
    git(root, &["worktree", "add", "-q", "-b", name, &text(&path)]);
    path
}

/// As `git lfs install --local` leaves a repository: what is committed is what the filter of its
/// own config makes of each file, so without the filter an unchanged file looks changed.
fn repository_with_a_filter(app: &App, name: &str) -> PathBuf {
    let root = repository(app, name);
    for (key, value) in [("clean", "tr a-z A-Z"), ("smudge", "tr A-Z a-z")] {
        git(&root, &["config", &format!("filter.upper.{key}"), value]);
    }
    git(&root, &["config", "filter.upper.required", "true"]);
    write(&root, ".gitattributes", "*.txt filter=upper\n");
    commit(&root);
    untouched_but_read_again(&root);
    root
}

/// The files keep their content, but git has to read them to know: each time another date.
fn untouched_but_read_again(root: &Path) {
    static DAYS: AtomicU64 = AtomicU64::new(1);
    let days = DAYS.fetch_add(1, Ordering::Relaxed);
    let date = SystemTime::UNIX_EPOCH + Duration::from_secs(days * 24 * 60 * 60);
    for path in ["api/notes.txt", "other/notes.txt"] {
        fs::File::options()
            .write(true)
            .open(root.join(path))
            .and_then(|file| file.set_modified(date))
            .expect("touched");
    }
}

/// A partial clone without the committed `api/notes.txt`, changed on disk: listing its changes
/// fetches it.
fn partial_clone(app: &App, name: &str) -> PathBuf {
    let origin = repository(app, &format!("{name}-origin"));
    commit(&origin);
    for key in ["allowAnySHA1InWant", "allowFilter"] {
        git(&origin, &["config", &format!("uploadpack.{key}"), "true"]);
    }
    let root = repository(app, name);
    commit(&root);
    for (key, value) in [
        ("core.repositoryformatversion", "1"),
        ("extensions.partialClone", "origin"),
        ("remote.origin.promisor", "true"),
        ("remote.origin.url", &text(&origin)),
        ("protocol.file.allow", "always"),
    ] {
        git(&root, &["config", key, value]);
    }
    lose_the_committed_notes(&root);
    write(&root, "api/notes.txt", "two\n");
    root
}

/// The clone lacks the object again, as before it was fetched.
fn lose_the_committed_notes(root: &Path) {
    let blob = git(root, &["rev-parse", "HEAD:api/notes.txt"]);
    let objects = root.join(".git/objects");
    let (folder, file) = blob.split_at(2);
    fs::remove_file(objects.join(folder).join(file)).ok();
    for pack in fs::read_dir(objects.join("pack")).into_iter().flatten() {
        fs::remove_file(pack.expect("entry").path()).expect("removed");
    }
}

fn needs_trust<T>(read: &Result<T, ChangesError>) -> bool {
    matches!(read, Err(ChangesError::NeedsTrust { .. }))
}

const CHANGED: [&str; 1] = ["api/notes.txt"];
const NONE: [&str; 0] = [];
/// What an unchanged repository with a filter looks like to a git that does not run it.
const UNFILTERED: [&str; 2] = ["api/notes.txt", "other/notes.txt"];

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn a_partial_clone_is_read_for_a_trusted_project_in_a_folder_of_it() {
    let app = App::new();
    let root = partial_clone(&app, "app");
    let api = root.join("api");
    let project = app.open(&api);

    assert!(needs_trust(&app.uncommitted(&api)), "a new project");
    assert_eq!(app.offer(&api), (false, Some(project.clone())));

    app.set_trust(&project, true);
    assert_eq!(app.uncommitted(&api).expect("the offer solved it"), CHANGED);
    lose_the_committed_notes(&root);
    assert!(app.overview(&api).is_ok());
    lose_the_committed_notes(&root);
    let committed = app
        .changes
        .read_file_at_revision
        .handle(ReadFileAtRevisionQuery {
            directory: text(&api),
            path: "api/notes.txt".to_owned(),
            revision: Some("HEAD".to_owned()),
        });
    assert!(committed.is_ok(), "{committed:?}");
    app.changes
        .set_base_branch
        .handle(SetBaseBranchCommand {
            directory: text(&api),
            branch: "main".to_owned(),
        })
        .expect("the base branch");

    app.set_trust(&project, false);
    lose_the_committed_notes(&root);
    assert!(needs_trust(&app.uncommitted(&api)), "revoked");
    app.close();
}

#[test]
fn a_repositorys_own_filter_runs_for_a_trusted_project_in_a_folder_of_it() {
    let app = App::new();
    let root = repository_with_a_filter(&app, "app");
    let api = root.join("api");
    let project = app.open(&api);
    assert_eq!(app.uncommitted(&api).expect("listed"), UNFILTERED);

    for trusted in [true, false] {
        app.set_trust(&project, trusted);
        let expected: &[&str] = if trusted { &NONE } else { &UNFILTERED };
        untouched_but_read_again(&root);
        assert_eq!(app.uncommitted(&api).expect("listed"), expected);
        untouched_but_read_again(&root);
        assert_eq!(app.statuses(&api), expected, "trusted: {trusted}");
        untouched_but_read_again(&root);
        assert_eq!(
            app.changed_lines(&api, "api/notes.txt"),
            usize::from(!trusted)
        );
        untouched_but_read_again(&root);
        let overview = app.overview(&api).expect("overview");
        assert_eq!(overview[0].as_deref().expect("read"), expected);
    }
    app.close();
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn the_other_folders_of_the_repository_gain_no_trust() {
    let app = App::new();
    let filtered = repository_with_a_filter(&app, "app");
    let partial = partial_clone(&app, "partial");
    for root in [&filtered, &partial] {
        app.open_trusted(&root.join("api"));
    }

    for folder in [filtered.clone(), filtered.join("other")] {
        assert_eq!(app.offer(&folder), (false, None));
        assert_eq!(app.uncommitted(&folder).expect("listed"), UNFILTERED);
        assert_eq!(app.statuses(&folder), UNFILTERED);
    }
    let other = partial.join("other");
    for folder in [&partial, &other] {
        assert!(needs_trust(&app.uncommitted(folder)));
    }

    let project = app.open(&other);
    assert!(needs_trust(&app.uncommitted(&other)), "opened, not trusted");
    assert_eq!(app.offer(&other), (false, Some(project.clone())));
    app.set_trust(&project, true);
    assert_eq!(
        app.uncommitted(&other).expect("the offer solved it"),
        CHANGED
    );
    app.close();
}

#[test]
fn an_untrusted_repository_around_a_trusted_one_stays_restricted() {
    let app = App::new();
    let outer = repository_with_a_filter(&app, "outer");
    let inner = repository_with_a_filter(&app, "outer/api/inner");
    app.open_trusted(&inner);

    assert_eq!(app.uncommitted(&inner).expect("listed"), NONE);
    for folder in [&outer, &outer.join("api")] {
        let listed = app.uncommitted(folder).expect("listed");
        assert!(listed.contains(&"api/notes.txt".to_owned()), "{listed:?}");
    }
    app.close();
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn a_session_in_a_linked_worktree_reads_the_main_one_with_its_trust() {
    let app = App::new();
    let root = partial_clone(&app, "app");
    git(&root, &["checkout", "-q", "--", "api/notes.txt"]);
    let linked = add_worktree(&root, "linked");
    lose_the_committed_notes(&root);
    write(&root, "api/notes.txt", "two\n");
    let project = app.open(&root.join("api"));
    assert!(needs_trust(&app.overview(&linked)));
    assert!(needs_trust(&app.compare(&root, &linked)));
    assert_eq!(app.offer(&linked), (false, Some(project.clone())));

    app.set_trust(&project, true);
    let overview = app.overview(&linked).expect("the offer solved it");
    assert_eq!(overview[0].as_deref().expect("the main one"), CHANGED);
    for (left, right) in [(&root, &linked), (&linked, &root)] {
        lose_the_committed_notes(&root);
        app.compare(left, right).expect("compared");
    }

    app.set_trust(&project, false);
    lose_the_committed_notes(&root);
    assert!(needs_trust(&app.overview(&linked)), "revoked");
    assert!(needs_trust(&app.compare(&root, &linked)), "revoked");
    app.close();
}

/// A worktree the user opened as a project of its own and did not trust (a branch to review):
/// the rest of the repository lends it nothing, and does not stop being read because of it.
#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn a_worktree_with_an_untrusted_project_of_its_own_stays_restricted() {
    let app = App::new();
    let filtered = repository_with_a_filter(&app, "app");
    let review = add_worktree(&filtered, "review");
    app.open_trusted(&filtered.join("api"));
    let reviewed = app.open(&review);
    untouched_but_read_again(&review);

    let overview = app.overview(&filtered.join("api")).expect("overview");
    assert_eq!(overview[0].as_deref().expect("read"), NONE);
    assert_eq!(overview[1].as_deref().expect("read"), UNFILTERED);

    let partial = partial_clone(&app, "partial");
    git(&partial, &["checkout", "-q", "--", "api/notes.txt"]);
    let partial_review = add_worktree(&partial, "partial-review");
    app.open_trusted(&partial.join("api"));
    let partial_reviewed = app.open(&partial_review);
    write(&partial_review, "api/notes.txt", "two\n");
    lose_the_committed_notes(&partial);
    let overview = app.overview(&partial.join("api")).expect("the others");
    assert_eq!(overview[0].as_deref().expect("read"), NONE);
    assert_eq!(overview[1], None, "not read");
    let compared = app.compare(&partial.join("api"), &partial_review);
    assert!(
        matches!(compared, Err(ChangesError::WorktreeNotTrusted(_))),
        "{compared:?}"
    );
    assert_eq!(
        app.offer(&partial_review),
        (false, Some(partial_reviewed.clone()))
    );
    app.set_trust(&partial_reviewed, true);
    app.compare(&partial.join("api"), &partial_review)
        .expect("the offer solved it");

    // Closed, it still decides for its own folder.
    app.projects
        .close_project
        .handle(CloseProjectCommand {
            project_id: reviewed,
        })
        .expect("closed");
    untouched_but_read_again(&review);
    let overview = app.overview(&filtered.join("api")).expect("overview");
    assert_eq!(overview[1].as_deref().expect("read"), UNFILTERED);
    app.close();
}
