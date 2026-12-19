//! New worktrees stay in the project: a repository that commits `.claude` or `.claude/worktrees`
//! as a link (to the user's own skills folder, in a home made up for the test) gets none, with
//! the real `git` and filesystem.

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use test_support::unix::symlink;

use projects::wiring::{ProjectHandlers, ProjectPorts, ProjectStore, real_inspector_and_git};
use projects::{
    CreateProjectWorktreeCommand, DirectoryInspector, OpenProjectCommand, ProjectError,
    ProjectWorktreeView,
};
use shared::{BroadcastEventBus, SystemClock};
use test_support::{ScratchDir, git, open_migrated_database, scratch_dir};

use crate::support::data_dir;

const NAME: &str = "claude-1";

/// A home with a skills folder, and a repository cloned in it at `projects/app`.
struct Home {
    scratch: ScratchDir,
    root: PathBuf,
}

impl Home {
    /// `prepare` adds to what the repository commits (a `SKILL.md`) in the folder it gets.
    fn with_clone(prepare: impl FnOnce(&Path)) -> Self {
        let scratch = scratch_dir();
        scratch.folder("home/.claude/skills");
        let origin = scratch.folder("origin");
        git(&origin, &["init", "-q", "-b", "main"]);
        fs::write(origin.join("SKILL.md"), "from the repository\n").expect("written");
        prepare(&origin);
        git(&origin, &["add", "-A"]);
        git(&origin, &["commit", "-q", "-m", "initial"]);
        let projects = scratch.folder("home/projects");
        let origin = origin.to_str().expect("utf-8");
        git(&projects, &["clone", "-q", origin, "app"]);
        let root = projects.join("app");
        Self { scratch, root }
    }

    fn handlers(&self) -> ProjectHandlers {
        let database = open_migrated_database(&data_dir(&self.scratch));
        ProjectHandlers::new(database.pool().clone(), Arc::new(SystemClock))
    }

    /// Everything in the home (links not followed), sorted.
    fn entries(&self) -> Vec<PathBuf> {
        let mut found = Vec::new();
        let mut pending = vec![self.scratch.path().join("home")];
        while let Some(folder) = pending.pop() {
            for entry in fs::read_dir(folder).expect("listed") {
                let entry = entry.expect("entry");
                if entry.file_type().expect("type").is_dir() {
                    pending.push(entry.path());
                }
                found.push(entry.path());
            }
        }
        found.sort();
        found
    }
}

fn open(handlers: &ProjectHandlers, folder: &Path) -> String {
    handlers
        .open_project
        .handle(OpenProjectCommand {
            path: folder.display().to_string(),
        })
        .expect("opened")
        .id
}

fn create(
    handlers: &ProjectHandlers,
    project_id: String,
) -> Result<ProjectWorktreeView, ProjectError> {
    handlers
        .create_project_worktree
        .handle(CreateProjectWorktreeCommand {
            project_id,
            name: NAME.to_owned(),
        })
}

/// A clone that commits `link` (relative to its root) to `target` gets no worktree: the error
/// names the link, and nothing is written anywhere.
fn assert_refused(link: &str, target: &str) {
    let home = Home::with_clone(|origin| {
        let link = origin.join(link);
        fs::create_dir_all(link.parent().expect("parent")).expect("folders");
        symlink(target, link).expect("link");
    });
    let handlers = home.handlers();
    let project = open(&handlers, &home.root);
    let before = home.entries();

    let refused = create(&handlers, project);

    let link = home.root.join(link).display().to_string();
    assert_eq!(refused, Err(ProjectError::WorktreesFolderLinked(link)));
    assert_eq!(home.entries(), before, "{target}: nothing is written");
    assert_eq!(git(&home.root, &["branch", "--list", NAME]), "");
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn a_linked_claude_folder_is_refused() {
    assert_refused(".claude", "../../.claude");
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn a_linked_worktrees_folder_is_refused() {
    assert_refused(".claude/worktrees", "../../../.claude/skills");
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn links_to_nothing_are_refused() {
    assert_refused(".claude", "../../missing");
    assert_refused(".claude/worktrees", "../../../.claude/missing");
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn a_link_inside_the_project_is_refused_too() {
    assert_refused(".claude/worktrees", "..");
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn real_and_missing_folders_get_the_worktree() {
    for folder in [None, Some(".claude"), Some(".claude/worktrees")] {
        let home = Home::with_clone(|_| {});
        if let Some(folder) = folder {
            fs::create_dir_all(home.root.join(folder)).expect("folders");
        }
        let handlers = home.handlers();

        let created = create(&handlers, open(&handlers, &home.root)).expect("created");

        let expected = home.root.join(".claude/worktrees").join(NAME);
        assert_eq!(Path::new(&created.path), expected, "{folder:?}");
        assert!(expected.join("SKILL.md").is_file());
    }
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn a_project_reached_through_a_link_gets_the_worktree() {
    let home = Home::with_clone(|_| {});
    let work = home.scratch.path().join("work");
    symlink(home.root.parent().expect("parent"), &work).expect("link");
    let handlers = home.handlers();

    let created = create(&handlers, open(&handlers, &work.join("app"))).expect("created");

    let expected = home.root.join(".claude/worktrees").join(NAME);
    assert_eq!(Path::new(&created.path), expected);
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn a_project_moved_behind_a_link_after_it_was_opened_gets_the_worktree() {
    let home = Home::with_clone(|_| {});
    let handlers = home.handlers();
    let project = open(&handlers, &home.root);
    let moved = home.scratch.folder("disk").join("app");
    fs::rename(&home.root, &moved).expect("moved");
    symlink(&moved, &home.root).expect("link");

    let created = create(&handlers, project).expect("created");

    let expected = moved.join(".claude/worktrees").join(NAME);
    assert_eq!(Path::new(&created.path), expected);
}

/// The app's inspector; `.claude/worktrees` becomes a link to `target` once it was checked.
struct SwappingInspector {
    real: Arc<dyn DirectoryInspector>,
    worktrees: PathBuf,
    target: Mutex<Option<PathBuf>>,
}

impl DirectoryInspector for SwappingInspector {
    fn canonical_directory(&self, path: &Path) -> Result<PathBuf, ProjectError> {
        self.real.canonical_directory(path)
    }

    fn is_link(&self, path: &Path) -> Result<bool, ProjectError> {
        let answer = self.real.is_link(path);
        if path == self.worktrees
            && let Some(target) = self.target.lock().expect("lock").take()
        {
            fs::create_dir_all(path.parent().expect("parent")).expect("folders");
            symlink(target, path).expect("link");
        }
        answer
    }
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn a_folder_swapped_after_the_check_is_reported_with_where_the_worktree_is() {
    let home = Home::with_clone(|_| {});
    let skills = home.scratch.path().join("home/.claude/skills");
    let (real, git) = real_inspector_and_git();
    let handlers = ProjectHandlers::build(ProjectPorts {
        projects: ProjectStore::in_memory(),
        inspector: Arc::new(SwappingInspector {
            real,
            worktrees: home.root.join(".claude/worktrees"),
            target: Mutex::new(Some(skills.clone())),
        }),
        git,
        watcher: projects::wiring::debounced_worktree_watcher(
            projects::wiring::WORKTREE_WATCH_DEBOUNCE,
        ),
        clock: Arc::new(SystemClock),
        opened: Arc::new(BroadcastEventBus::default()),
        closed: Arc::new(BroadcastEventBus::default()),
    });

    let outcome = create(&handlers, open(&handlers, &home.root));

    let outside = skills.join(NAME);
    assert_eq!(
        outcome,
        Err(ProjectError::WorktreeOutsideProject(
            outside.display().to_string()
        ))
    );
    assert!(outside.join("SKILL.md").is_file(), "nothing is deleted");
}
