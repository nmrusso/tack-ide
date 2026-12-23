use std::collections::{BTreeMap, HashSet, VecDeque};
use std::ffi::OsString;
use std::path::{Component, Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex};

use files::wiring::{FileHandlers, FilePorts};
use files::{
    DirectoryEntry, EntryKind, EntryMetadata, FileBytes, FileOperations, FileRoot, FileSystem,
    FileWatcher, FilesChanged, FilesError, ListingOptions, SystemRevealer,
};
use shared::BroadcastEventBus;
use test_support::{abs, abs_path};

/// The fake tree is rooted here (`/work/app`, on drive `C:` on Windows); `/outside` is a sibling
/// the guard must protect.
pub fn root() -> String {
    abs("/work/app")
}

#[derive(Debug, Clone)]
pub enum Node {
    File { bytes: Vec<u8>, modified_ms: u64 },
    Dir,
    Link(PathBuf),
}

/// A filesystem in memory: folders, files and symlinks at absolute paths (given in their Unix
/// spelling or this system's: `test_support::abs`). Every path that is not there does not exist.
#[derive(Default)]
pub struct FakeFileSystem {
    nodes: Mutex<BTreeMap<PathBuf, Node>>,
    ignored: Mutex<HashSet<PathBuf>>,
    clock: AtomicU64,
    pub trashed: Mutex<Vec<PathBuf>>,
    pub writes: Mutex<Vec<PathBuf>>,
    /// The files whose whole content was asked for.
    pub read_whole: Mutex<Vec<PathBuf>>,
}

impl FakeFileSystem {
    pub fn with_root() -> Self {
        let fs = Self::default();
        fs.clock.store(1_000, Ordering::SeqCst);
        fs.dir("/");
        fs.dir("/work");
        fs.dir(&root());
        fs.dir("/outside");
        fs.file("/outside/secret.txt", "secret");
        fs
    }

    pub fn dir(&self, path: &str) {
        self.insert(path, Node::Dir);
    }

    pub fn file(&self, path: &str, content: &str) {
        let modified_ms = self.tick();
        self.insert(
            path,
            Node::File {
                bytes: content.as_bytes().to_vec(),
                modified_ms,
            },
        );
    }

    pub fn bytes(&self, path: &str, bytes: Vec<u8>) {
        let modified_ms = self.tick();
        self.insert(path, Node::File { bytes, modified_ms });
    }

    pub fn link(&self, path: &str, target: &str) {
        self.insert(path, Node::Link(abs_path(target)));
    }

    /// The ignore rules match `path` (and so everything under it).
    pub fn ignore(&self, path: &str) {
        self.ignored.lock().expect("lock").insert(abs_path(path));
    }

    pub fn remove(&self, path: &str) {
        self.nodes
            .lock()
            .expect("lock")
            .retain(|p, _| !p.starts_with(abs_path(path)));
    }

    pub fn exists(&self, path: &str) -> bool {
        self.nodes
            .lock()
            .expect("lock")
            .contains_key(&abs_path(path))
    }

    pub fn content(&self, path: &str) -> Option<String> {
        match self.nodes.lock().expect("lock").get(&abs_path(path)) {
            Some(Node::File { bytes, .. }) => Some(String::from_utf8_lossy(bytes).into_owned()),
            _ => None,
        }
    }

    pub fn is_link(&self, path: &str) -> bool {
        matches!(
            self.nodes.lock().expect("lock").get(&abs_path(path)),
            Some(Node::Link(_))
        )
    }

    /// Every path the fake holds, for "nothing changed" checks.
    pub fn snapshot(&self) -> Vec<PathBuf> {
        self.nodes.lock().expect("lock").keys().cloned().collect()
    }

    fn insert(&self, path: &str, node: Node) {
        self.nodes
            .lock()
            .expect("lock")
            .insert(abs_path(path), node);
    }

    fn tick(&self) -> u64 {
        self.clock.fetch_add(1, Ordering::SeqCst) + 1
    }

    fn not_found(path: &Path) -> FilesError {
        FilesError::NotFound(path.display().to_string())
    }

    fn resolve(&self, path: &Path) -> Result<PathBuf, FilesError> {
        let nodes = self.nodes.lock().expect("lock");
        let mut pending: VecDeque<OsString> = VecDeque::new();
        let mut current = abs_path("/");
        let push_front = |pending: &mut VecDeque<OsString>, path: &Path| {
            let parts = path.components().filter_map(|c| match c {
                Component::Normal(n) => Some(n.to_owned()),
                Component::ParentDir => Some(OsString::from("..")),
                _ => None,
            });
            for part in parts.rev() {
                pending.push_front(part);
            }
        };
        push_front(&mut pending, path);
        let mut hops = 0;
        while let Some(part) = pending.pop_front() {
            if part == ".." {
                current.pop();
                continue;
            }
            let candidate = current.join(&part);
            match nodes.get(&candidate) {
                None => return Err(Self::not_found(path)),
                Some(Node::Link(target)) => {
                    hops += 1;
                    if hops > 40 {
                        return Err(Self::not_found(path));
                    }
                    if target.is_absolute() {
                        current = abs_path("/");
                    }
                    push_front(&mut pending, target);
                }
                Some(_) => current = candidate,
            }
        }
        Ok(current)
    }

    fn is_ignored(&self, path: &Path) -> bool {
        let ignored = self.ignored.lock().expect("lock");
        path.ancestors().any(|a| ignored.contains(a))
    }

    fn metadata_of(&self, path: &Path, node: &Node) -> EntryMetadata {
        match node {
            Node::Dir => EntryMetadata {
                kind: EntryKind::Directory,
                symlink: false,
                size: 0,
                modified_ms: 0,
            },
            Node::File { bytes, modified_ms } => EntryMetadata {
                kind: EntryKind::File,
                symlink: false,
                size: bytes.len() as u64,
                modified_ms: *modified_ms,
            },
            Node::Link(_) => {
                let target = self.resolve(path).ok();
                let followed =
                    target.and_then(|t| self.nodes.lock().expect("lock").get(&t).cloned());
                let mut metadata = match followed {
                    Some(node) => self.metadata_of(path, &node),
                    None => EntryMetadata {
                        kind: EntryKind::File,
                        symlink: true,
                        size: 0,
                        modified_ms: 0,
                    },
                };
                metadata.symlink = true;
                metadata
            }
        }
    }

    /// The whole file at `path` (relative to `root`, or absolute), resolved inside `root`.
    fn read_inside(&self, root: &Path, path: &Path) -> Result<Vec<u8>, FilesError> {
        let root = self.resolve(root)?;
        let file = self.resolve(&root.join(path))?;
        if !file.starts_with(&root) {
            return Err(FilesError::OutsideRoot(path.display().to_string()));
        }
        Ok(self.file_at(&file)?.bytes)
    }

    fn file_at(&self, path: &Path) -> Result<FileBytes, FilesError> {
        match self.nodes.lock().expect("lock").get(path) {
            Some(Node::File { bytes, modified_ms }) => Ok(FileBytes {
                bytes: bytes.clone(),
                modified_ms: *modified_ms,
            }),
            Some(_) => Err(FilesError::NotAFile(path.display().to_string())),
            None => Err(Self::not_found(path)),
        }
    }

    fn subtree(&self, path: &Path) -> Vec<(PathBuf, Node)> {
        self.nodes
            .lock()
            .expect("lock")
            .iter()
            .filter(|(p, _)| p.starts_with(path))
            .map(|(p, n)| (p.clone(), n.clone()))
            .collect()
    }
}

impl FileSystem for FakeFileSystem {
    fn canonicalize(&self, path: &Path) -> Result<PathBuf, FilesError> {
        self.resolve(path)
    }

    fn entry_metadata(&self, path: &Path) -> Result<Option<EntryMetadata>, FilesError> {
        let node = self.nodes.lock().expect("lock").get(path).cloned();
        Ok(node.map(|node| self.metadata_of(path, &node)))
    }

    fn list_directory(&self, dir: &Path) -> Result<Vec<DirectoryEntry>, FilesError> {
        #[expect(
            clippy::needless_collect,
            reason = "a snapshot: the nodes lock is released before `is_ignored` takes its own"
        )]
        let children: Vec<(PathBuf, Node)> = self
            .nodes
            .lock()
            .expect("lock")
            .iter()
            .filter(|(p, _)| p.parent() == Some(dir) && p.as_path() != dir)
            .map(|(p, n)| (p.clone(), n.clone()))
            .collect();
        Ok(children
            .into_iter()
            .map(|(path, node)| {
                let metadata = self.metadata_of(&path, &node);
                DirectoryEntry {
                    name: path
                        .file_name()
                        .expect("named")
                        .to_string_lossy()
                        .into_owned(),
                    ignored: self.is_ignored(&path),
                    kind: metadata.kind,
                    symlink: metadata.symlink,
                    size: metadata.size,
                    path,
                }
            })
            .collect())
    }

    fn read(&self, path: &Path, max: u64) -> Result<FileBytes, FilesError> {
        self.read_whole
            .lock()
            .expect("lock")
            .push(path.to_path_buf());
        let mut file = self.file_at(path)?;
        file.bytes.truncate(usize::try_from(max).expect("fits") + 1);
        Ok(file)
    }

    fn read_text_capped(&self, root: &Path, path: &Path, max: u64) -> Result<Vec<u8>, FilesError> {
        let bytes = self.read_inside(root, path)?;
        if bytes.len() as u64 > max {
            return Err(FilesError::TooLarge {
                path: path.display().to_string(),
                size: bytes.len() as u64,
                limit: max,
            });
        }
        Ok(bytes)
    }

    fn read_head(&self, root: &Path, path: &Path, max: u64) -> Result<Vec<u8>, FilesError> {
        let mut bytes = self.read_inside(root, path)?;
        bytes.truncate(usize::try_from(max).unwrap_or(usize::MAX));
        Ok(bytes)
    }

    fn visible_entries(&self, dir: &Path) -> Result<Vec<DirectoryEntry>, FilesError> {
        let mut entries: Vec<DirectoryEntry> = self
            .list_directory(dir)?
            .into_iter()
            .filter(|entry| !entry.is_hidden())
            .map(|entry| DirectoryEntry {
                ignored: false,
                ..entry
            })
            .collect();
        entries.sort_by(|a, b| a.name.cmp(&b.name));
        Ok(entries)
    }

    fn write(&self, path: &Path, content: &[u8]) -> Result<u64, FilesError> {
        let modified_ms = self.tick();
        let mut nodes = self.nodes.lock().expect("lock");
        match nodes.get_mut(path) {
            Some(Node::File {
                bytes,
                modified_ms: at,
            }) => {
                *bytes = content.to_vec();
                *at = modified_ms;
                self.writes.lock().expect("lock").push(path.to_path_buf());
                Ok(modified_ms)
            }
            _ => Err(Self::not_found(path)),
        }
    }

    fn list_files(
        &self,
        root: &Path,
        options: ListingOptions,
        max: usize,
    ) -> Result<Vec<PathBuf>, FilesError> {
        Ok(self
            .subtree(root)
            .into_iter()
            .filter(|(_, node)| matches!(node, Node::File { .. }))
            .map(|(path, _)| path)
            .filter(|path| {
                let relative = path.strip_prefix(root).expect("under root");
                let hidden = relative
                    .components()
                    .any(|c| c.as_os_str().to_string_lossy().starts_with('.'));
                (options.show_hidden || !hidden) && (options.show_ignored || !self.is_ignored(path))
            })
            .take(max)
            .collect())
    }
}

/// `FileOperations` acting on a `FakeFileSystem`.
pub struct FakeFileOperations {
    pub fs: Arc<FakeFileSystem>,
}

impl FakeFileOperations {
    fn vacant(&self, path: &Path) -> Result<(), FilesError> {
        if self.fs.nodes.lock().expect("lock").contains_key(path) {
            Err(FilesError::AlreadyExists(path.display().to_string()))
        } else {
            Ok(())
        }
    }
}

impl FileOperations for FakeFileOperations {
    fn create_file(&self, path: &Path) -> Result<(), FilesError> {
        self.vacant(path)?;
        let modified_ms = self.fs.tick();
        self.fs.nodes.lock().expect("lock").insert(
            path.to_path_buf(),
            Node::File {
                bytes: Vec::new(),
                modified_ms,
            },
        );
        Ok(())
    }

    fn create_directory(&self, path: &Path) -> Result<(), FilesError> {
        self.vacant(path)?;
        self.fs
            .nodes
            .lock()
            .expect("lock")
            .insert(path.to_path_buf(), Node::Dir);
        Ok(())
    }

    fn rename(&self, from: &Path, to: &Path) -> Result<(), FilesError> {
        self.vacant(to)?;
        let moved = self.fs.subtree(from);
        let mut nodes = self.fs.nodes.lock().expect("lock");
        for (path, node) in moved {
            nodes.remove(&path);
            let relative = path.strip_prefix(from).expect("under from");
            nodes.insert(to.join(relative), node);
        }
        Ok(())
    }

    fn copy(&self, from: &Path, to: &Path) -> Result<(), FilesError> {
        self.vacant(to)?;
        let copied = self.fs.subtree(from);
        let mut nodes = self.fs.nodes.lock().expect("lock");
        for (path, node) in copied {
            let relative = path.strip_prefix(from).expect("under from");
            nodes.insert(to.join(relative), node);
        }
        Ok(())
    }

    fn trash(&self, path: &Path) -> Result<(), FilesError> {
        let removed = self.fs.subtree(path);
        let mut nodes = self.fs.nodes.lock().expect("lock");
        for (p, _) in removed {
            nodes.remove(&p);
        }
        self.fs
            .trashed
            .lock()
            .expect("lock")
            .push(path.to_path_buf());
        Ok(())
    }
}

#[derive(Default)]
pub struct FakeWatcher {
    pub watching: Mutex<Vec<PathBuf>>,
    pub calls: Mutex<Vec<String>>,
    pub fail: AtomicBool,
}

impl FileWatcher for FakeWatcher {
    fn watch(&self, root: &FileRoot) -> Result<(), FilesError> {
        self.calls
            .lock()
            .expect("lock")
            .push(format!("watch {}", root.as_path().display()));
        if self.fail.load(Ordering::SeqCst) {
            return Err(FilesError::Watch {
                root: root.as_path().display().to_string(),
                reason: "too many watches".to_owned(),
            });
        }
        self.watching
            .lock()
            .expect("lock")
            .push(root.as_path().to_path_buf());
        Ok(())
    }

    fn watch_entries(&self, root: &FileRoot, entries: &[String]) -> Result<(), FilesError> {
        self.calls.lock().expect("lock").push(format!(
            "watch {} {}",
            root.as_path().display(),
            entries.join(",")
        ));
        Ok(())
    }

    fn unwatch(&self, root: &FileRoot) {
        self.calls
            .lock()
            .expect("lock")
            .push(format!("unwatch {}", root.as_path().display()));
        self.watching
            .lock()
            .expect("lock")
            .retain(|p| p != root.as_path());
    }
}

#[derive(Default)]
pub struct FakeRevealer {
    pub revealed: Mutex<Vec<PathBuf>>,
}

impl SystemRevealer for FakeRevealer {
    fn reveal(&self, path: &Path) -> Result<(), FilesError> {
        self.revealed.lock().expect("lock").push(path.to_path_buf());
        Ok(())
    }
}

pub struct Fixture {
    pub fs: Arc<FakeFileSystem>,
    pub watcher: Arc<FakeWatcher>,
    pub revealer: Arc<FakeRevealer>,
    pub handlers: FileHandlers,
}

pub fn fixture() -> Fixture {
    let fs = Arc::new(FakeFileSystem::with_root());
    let operations = Arc::new(FakeFileOperations { fs: fs.clone() });
    let watcher = Arc::new(FakeWatcher::default());
    let revealer = Arc::new(FakeRevealer::default());
    let handlers = FileHandlers::build(FilePorts {
        file_system: fs.clone(),
        operations,
        watcher: watcher.clone(),
        revealer: revealer.clone(),
        changes: Arc::new(BroadcastEventBus::<FilesChanged>::default()),
    });
    Fixture {
        fs,
        watcher,
        revealer,
        handlers,
    }
}

/// The root joined with `relative` (with the system's separators).
pub fn at(relative: &str) -> String {
    abs(&format!("/work/app/{relative}"))
}
