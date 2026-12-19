use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::io;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

use shared::{BroadcastEventBus, EventBus, EventSubscription, FailureCause};
use workflows::wiring::{WorkflowHandlers, WorkflowPorts, in_memory_workflow_store};
use workflows::{
    ArtifactChangeListener, ArtifactFiles, ArtifactWatcher, ArtifactsChanged, FeatureFolder,
    ListingBudget, RelativeArtifactPath, WatchScope, WorkflowError, WorkflowProfileSource,
    WorkflowProjects, Worktree, WorktreeInspector,
};

/// The repository's root: `test_support::abs("/repo")`, as a constant (`C:\\repo` on Windows, where
/// `/repo` is not absolute).
pub const ROOT: &str = if cfg!(windows) { r"C:\repo" } else { "/repo" };

pub const PROFILE: &str = r#"
version = 1

[workflow]
name = "SDD"

[ticket]
from_branch = '^(?P<id>[A-Z]+-\d+)$'
url = "https://tracker.example.com/issue/{id}"

[[artifacts]]
id = "plan"
label = "Plan"
path = ".CHANGELOG/{ticket}/PLAN.md"
kind = "tasks"

[[artifacts]]
id = "feature"
label = "Feature"
path = ".CHANGELOG/{ticket}/feature.md"
kind = "doc"

[[artifacts]]
id = "other"
label = "Other"
glob = ".CHANGELOG/{ticket}/*.md"
kind = "doc"
"#;

/// Where a repository keeps its profile, and where builds before the rename kept it (still
/// read, never written).
pub const PROFILE_FILE: &str = ".tack/workflow.toml";
pub const LEGACY_PROFILE_FILE: &str = ".aiside/workflow.toml";

/// Profiles by (root, relative file); `create` refuses to overwrite, like the real source.
#[derive(Default)]
pub struct FakeProfileSource {
    profiles: Mutex<HashMap<(PathBuf, String), String>>,
    failing: Mutex<Option<io::ErrorKind>>,
}

impl FakeProfileSource {
    /// Reading a profile fails with an I/O error of `kind`.
    pub fn fail_with(&self, kind: io::ErrorKind) {
        *self.failing.lock().expect("lock") = Some(kind);
    }

    /// The repository at `root` has `text` as its `.tack/workflow.toml`.
    pub fn set(&self, root: &str, text: &str) {
        self.set_file(root, PROFILE_FILE, text);
    }

    /// The repository at `root` has `text` as its legacy `.aiside/workflow.toml`.
    pub fn set_legacy(&self, root: &str, text: &str) {
        self.set_file(root, LEGACY_PROFILE_FILE, text);
    }

    fn set_file(&self, root: &str, file: &str, text: &str) {
        self.profiles
            .lock()
            .expect("lock")
            .insert((PathBuf::from(root), file.to_owned()), text.to_owned());
    }

    /// The repository's `.tack/workflow.toml`, if any.
    pub fn text(&self, root: &str) -> Option<String> {
        self.text_of(root, PROFILE_FILE)
    }

    /// The repository's legacy `.aiside/workflow.toml`, if any.
    pub fn legacy_text(&self, root: &str) -> Option<String> {
        self.text_of(root, LEGACY_PROFILE_FILE)
    }

    fn text_of(&self, root: &str, file: &str) -> Option<String> {
        self.profiles
            .lock()
            .expect("lock")
            .get(&(PathBuf::from(root), file.to_owned()))
            .cloned()
    }
}

impl WorkflowProfileSource for FakeProfileSource {
    fn read(&self, root: &Path, file: &str) -> Result<Option<String>, WorkflowError> {
        let failing = *self.failing.lock().expect("lock");
        if let Some(kind) = failing {
            return Err(WorkflowError::Io {
                path: root.display().to_string(),
                source: FailureCause::new(io::Error::from(kind)),
            });
        }
        Ok(self
            .profiles
            .lock()
            .expect("lock")
            .get(&(root.to_path_buf(), file.to_owned()))
            .cloned())
    }

    fn create(&self, root: &Path, file: &str, text: &str) -> Result<(), WorkflowError> {
        let mut profiles = self.profiles.lock().expect("lock");
        let key = (root.to_path_buf(), file.to_owned());
        if profiles.contains_key(&key) {
            return Err(WorkflowError::ProfileAlreadyExists(
                root.join(file).display().to_string(),
            ));
        }
        profiles.insert(key, text.to_owned());
        Ok(())
    }
}

/// Files by (root, relative path); folders' modification times set by `touch` (0 otherwise).
#[derive(Default)]
pub struct FakeFiles {
    files: Mutex<BTreeMap<(PathBuf, String), Arc<str>>>,
    /// Roots that hold the files of another one (`share`).
    shared: Mutex<HashMap<PathBuf, PathBuf>>,
    reads: Mutex<Vec<String>>,
    unreadable: Mutex<BTreeSet<String>>,
    modified: Mutex<HashMap<(PathBuf, String), u64>>,
    listings: Mutex<Vec<(String, Option<usize>)>>,
    folder_checks: Mutex<Vec<String>>,
    failing: Mutex<Option<io::ErrorKind>>,
}

impl FakeFiles {
    /// Reading a file fails with an I/O error of `kind`.
    pub fn fail_with(&self, kind: io::ErrorKind) {
        *self.failing.lock().expect("lock") = Some(kind);
    }

    pub fn write(&self, root: &str, path: &str, text: &str) {
        self.files
            .lock()
            .expect("lock")
            .insert((PathBuf::from(root), path.to_owned()), Arc::from(text));
    }

    /// `text` at every one of `paths`, held once (links to one file).
    pub fn write_all(&self, root: &str, paths: impl IntoIterator<Item = String>, text: &str) {
        let text: Arc<str> = Arc::from(text);
        self.files.lock().expect("lock").extend(
            paths
                .into_iter()
                .map(|path| ((PathBuf::from(root), path), text.clone())),
        );
    }

    /// The working tree `root` holds the files of `of`.
    pub fn share(&self, root: &str, of: &str) {
        self.shared
            .lock()
            .expect("lock")
            .insert(PathBuf::from(root), PathBuf::from(of));
    }

    /// The file at `path`, in any root, cannot be read nor opened.
    pub fn make_unreadable(&self, path: &str) {
        self.unreadable
            .lock()
            .expect("lock")
            .insert(path.to_owned());
    }

    /// Every file whose text was read so far.
    pub fn reads(&self) -> Vec<String> {
        self.reads.lock().expect("lock").clone()
    }

    fn holder(&self, root: &Path) -> PathBuf {
        let shared = self.shared.lock().expect("lock");
        shared
            .get(root)
            .map_or_else(|| root.to_path_buf(), Clone::clone)
    }

    /// The text at `path`, or the failure set for it.
    fn find(&self, root: &Path, path: &str) -> Result<Option<Arc<str>>, WorkflowError> {
        let failing = *self.failing.lock().expect("lock");
        let unreadable = self.unreadable.lock().expect("lock").contains(path);
        if let Some(kind) =
            failing.or_else(|| unreadable.then_some(io::ErrorKind::PermissionDenied))
        {
            return Err(WorkflowError::Io {
                path: path.to_owned(),
                source: FailureCause::new(io::Error::from(kind)),
            });
        }
        let files = self.files.lock().expect("lock");
        Ok(files.get(&(self.holder(root), path.to_owned())).cloned())
    }

    /// The folder `dir` (relative) was last changed at `ms`.
    pub fn touch(&self, root: &str, dir: &str, ms: u64) {
        self.modified
            .lock()
            .expect("lock")
            .insert((PathBuf::from(root), dir.to_owned()), ms);
    }

    /// Every folder `find_folder` looked for so far (`dir/name`).
    pub fn folder_checks(&self) -> Vec<String> {
        self.folder_checks.lock().expect("lock").clone()
    }

    /// Every `list_files` asked for so far: `(dir, max_depth)`.
    pub fn listings(&self) -> Vec<(String, Option<usize>)> {
        self.listings.lock().expect("lock").clone()
    }
}

impl ArtifactFiles for FakeFiles {
    fn read_text(
        &self,
        root: &Path,
        path: &RelativeArtifactPath,
    ) -> Result<Option<String>, WorkflowError> {
        self.reads
            .lock()
            .expect("lock")
            .push(path.as_str().to_owned());
        let text = self.find(root, path.as_str())?;
        Ok(text.map(|text| text.as_ref().to_owned()))
    }

    fn file_exists(&self, root: &Path, path: &RelativeArtifactPath) -> Result<bool, WorkflowError> {
        Ok(self.find(root, path.as_str())?.is_some())
    }

    fn list_files(
        &self,
        root: &Path,
        dir: &str,
        max_depth: Option<usize>,
        wanted: &dyn Fn(&str) -> bool,
        budget: &mut ListingBudget,
    ) -> Result<Vec<String>, WorkflowError> {
        self.listings
            .lock()
            .expect("lock")
            .push((dir.to_owned(), max_depth));
        let prefix = if dir.is_empty() {
            String::new()
        } else {
            format!("{dir}/")
        };
        let holder = self.holder(root);
        Ok(self
            .files
            .lock()
            .expect("lock")
            .range((holder.clone(), prefix.clone())..)
            .map(|((file_root, path), _)| (file_root, path))
            .take_while(|(file_root, path)| **file_root == holder && path.starts_with(&prefix))
            .take_while(|_| budget.visit())
            .map(|(_, path)| path)
            .filter(|path| {
                let depth = path[prefix.len()..].split('/').count();
                max_depth.is_none_or(|max| depth <= max)
            })
            .filter(|path| wanted(path))
            .cloned()
            .collect())
    }

    fn any_folder_holds(
        &self,
        root: &Path,
        dir: &str,
        names: &[&str],
    ) -> Result<bool, WorkflowError> {
        let prefix = format!("{dir}/");
        Ok(self
            .files
            .lock()
            .expect("lock")
            .keys()
            .filter(|(file_root, _)| file_root == root)
            .filter_map(|(_, path)| path.strip_prefix(&prefix)?.split_once('/'))
            .any(|(folder, name)| !folder.is_empty() && names.contains(&name)))
    }

    fn find_folder(
        &self,
        root: &Path,
        dir: &str,
        name: &str,
    ) -> Result<Option<FeatureFolder>, WorkflowError> {
        self.folder_checks
            .lock()
            .expect("lock")
            .push(if dir.is_empty() {
                name.to_owned()
            } else {
                format!("{dir}/{name}")
            });
        Ok(self
            .list_folders(root, dir)?
            .into_iter()
            .find(|folder| folder.name == name))
    }

    fn list_folders(&self, root: &Path, dir: &str) -> Result<Vec<FeatureFolder>, WorkflowError> {
        let prefix = if dir.is_empty() {
            String::new()
        } else {
            format!("{dir}/")
        };
        let names: BTreeSet<String> = self
            .files
            .lock()
            .expect("lock")
            .keys()
            .filter(|(file_root, _)| file_root == root)
            .filter_map(|(_, path)| {
                let (folder, _) = path.strip_prefix(&prefix)?.split_once('/')?;
                Some(folder.to_owned())
            })
            .collect();
        let modified = self.modified.lock().expect("lock");
        Ok(names
            .into_iter()
            .map(|name| FeatureFolder {
                modified_ms: modified
                    .get(&(root.to_path_buf(), format!("{prefix}{name}")))
                    .copied()
                    .unwrap_or(0),
                name,
            })
            .collect())
    }
}

/// Branches by root, one list of worktrees and the paths each root changed since its base;
/// `failing` makes every call fail.
#[derive(Default)]
pub struct FakeGit {
    branches: Mutex<HashMap<PathBuf, String>>,
    worktrees: Mutex<Vec<Worktree>>,
    changed: Mutex<HashMap<PathBuf, Vec<String>>>,
    changed_asked: Mutex<usize>,
    failing: Mutex<bool>,
}

impl FakeGit {
    pub fn branch(&self, root: &str, branch: &str) {
        self.branches
            .lock()
            .expect("lock")
            .insert(PathBuf::from(root), branch.to_owned());
    }

    pub fn worktree(&self, path: &str, branch: Option<&str>) {
        let mut worktrees = self.worktrees.lock().expect("lock");
        let is_main = worktrees.is_empty();
        worktrees.push(Worktree {
            path: PathBuf::from(path),
            branch: branch.map(str::to_owned),
            is_main,
        });
        if let Some(branch) = branch {
            drop(worktrees);
            self.branch(path, branch);
        }
    }

    /// The working tree at `root` added or modified `paths` since its base.
    pub fn changed(&self, root: &str, paths: &[&str]) {
        self.changed.lock().expect("lock").insert(
            PathBuf::from(root),
            paths.iter().map(|path| (*path).to_owned()).collect(),
        );
    }

    /// How many times the changed paths were asked for.
    pub fn changed_asked(&self) -> usize {
        *self.changed_asked.lock().expect("lock")
    }

    pub fn fail(&self) {
        *self.failing.lock().expect("lock") = true;
    }

    fn check(&self) -> Result<(), WorkflowError> {
        if *self.failing.lock().expect("lock") {
            Err(WorkflowError::Git(FailureCause::new(io::Error::new(
                io::ErrorKind::TimedOut,
                "git timed out",
            ))))
        } else {
            Ok(())
        }
    }
}

impl WorktreeInspector for FakeGit {
    fn current_branch(&self, root: &Path) -> Result<Option<String>, WorkflowError> {
        self.check()?;
        Ok(self.branches.lock().expect("lock").get(root).cloned())
    }

    fn worktrees(&self, _root: &Path) -> Result<Vec<Worktree>, WorkflowError> {
        self.check()?;
        Ok(self.worktrees.lock().expect("lock").clone())
    }

    fn changed_paths(&self, root: &Path) -> Result<Vec<String>, WorkflowError> {
        *self.changed_asked.lock().expect("lock") += 1;
        self.check()?;
        Ok(self
            .changed
            .lock()
            .expect("lock")
            .get(root)
            .cloned()
            .unwrap_or_default())
    }
}

/// Records what is watched and keeps the listener so a test can report changes.
#[derive(Default)]
pub struct FakeWatcher {
    watched: Mutex<HashMap<PathBuf, WatchScope>>,
    listener: Mutex<Option<Arc<dyn ArtifactChangeListener>>>,
}

impl FakeWatcher {
    pub fn scope(&self, root: &str) -> Option<WatchScope> {
        self.watched
            .lock()
            .expect("lock")
            .get(Path::new(root))
            .cloned()
    }

    /// What the real watcher does when files change.
    pub fn report(&self, root: &str, paths: &[&str]) {
        let listener = self
            .listener
            .lock()
            .expect("lock")
            .clone()
            .expect("watched");
        listener.changed(
            Path::new(root),
            paths.iter().map(|path| (*path).to_owned()).collect(),
        );
    }
}

impl ArtifactWatcher for FakeWatcher {
    fn watch(
        &self,
        root: &Path,
        scope: WatchScope,
        listener: Arc<dyn ArtifactChangeListener>,
    ) -> Result<(), WorkflowError> {
        self.watched
            .lock()
            .expect("lock")
            .insert(root.to_path_buf(), scope);
        *self.listener.lock().expect("lock") = Some(listener);
        Ok(())
    }

    fn unwatch(&self, root: &Path) {
        self.watched.lock().expect("lock").remove(root);
    }

    fn unwatch_all(&self) -> usize {
        let mut watched = self.watched.lock().expect("lock");
        let count = watched.len();
        watched.clear();
        count
    }
}

/// Open projects by id: their root; a working tree under a root is that project's.
#[derive(Default)]
pub struct FakeProjects {
    roots: Mutex<BTreeMap<String, PathBuf>>,
}

impl FakeProjects {
    pub fn open(&self, id: &str, root: &str) {
        self.roots
            .lock()
            .expect("lock")
            .insert(id.to_owned(), PathBuf::from(root));
    }
}

impl WorkflowProjects for FakeProjects {
    fn root_of(&self, project_id: &str) -> Option<PathBuf> {
        self.roots.lock().expect("lock").get(project_id).cloned()
    }

    fn project_of(&self, root: &Path) -> Option<String> {
        self.roots
            .lock()
            .expect("lock")
            .iter()
            .find(|(_, project_root)| root.starts_with(project_root))
            .map(|(id, _)| id.clone())
    }
}

pub const PROJECT: &str = "p1";

pub struct Fixture {
    pub source: Arc<FakeProfileSource>,
    pub files: Arc<FakeFiles>,
    pub git: Arc<FakeGit>,
    pub watcher: Arc<FakeWatcher>,
    pub projects: Arc<FakeProjects>,
    pub changes: EventSubscription<ArtifactsChanged>,
    pub handlers: WorkflowHandlers,
}

/// No profile, no files, no git info; project `PROJECT` open at `ROOT`, nothing set in the app.
pub fn fixture() -> Fixture {
    let source = Arc::new(FakeProfileSource::default());
    let files = Arc::new(FakeFiles::default());
    let git = Arc::new(FakeGit::default());
    let watcher = Arc::new(FakeWatcher::default());
    let bus = Arc::new(BroadcastEventBus::<ArtifactsChanged>::default());
    let changes = bus.subscribe();
    let projects = Arc::new(FakeProjects::default());
    projects.open(PROJECT, ROOT);
    let handlers = WorkflowHandlers::build(WorkflowPorts {
        source: source.clone(),
        files: files.clone(),
        inspector: git.clone(),
        watcher: watcher.clone(),
        changes: bus,
        store: in_memory_workflow_store(),
        projects: projects.clone(),
    });
    Fixture {
        source,
        files,
        git,
        watcher,
        projects,
        changes,
        handlers,
    }
}

/// The SDD-like `PROFILE` at `ROOT`.
pub fn with_profile() -> Fixture {
    let fixture = fixture();
    fixture.source.set(ROOT, PROFILE);
    fixture
}
