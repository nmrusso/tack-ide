use std::fs;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use catalog::wiring::{CatalogHandlers, CatalogHomes};
use catalog::{CatalogChanged, CatalogItemView, ListCatalogQuery};
use files::{EntryChangeListener, EntryChanges, EntryWatcher};
use shared::EventSubscription;
use test_support::{ScratchDir, TIMEOUT, eventually, scratch_dir, wait_for_event};

/// A fake home (`home/.claude`, `home/.codex`) and a project folder, side by side.
pub struct Fixture {
    pub scratch: ScratchDir,
}

impl Fixture {
    pub fn new() -> Self {
        let scratch = scratch_dir();
        scratch.folder("home");
        scratch.folder("project");
        Self { scratch }
    }

    pub fn write_home(&self, relative: &str, text: &str) {
        self.scratch.write(&format!("home/{relative}"), text);
    }

    pub fn write_project(&self, relative: &str, text: &str) {
        self.scratch.write(&format!("project/{relative}"), text);
    }

    pub fn home_path(&self, relative: &str) -> PathBuf {
        under(&self.scratch.path().join("home"), relative)
    }

    pub fn project(&self) -> PathBuf {
        self.scratch.path().join("project")
    }

    /// `relative` (`/`-separated) in the project, as the module spells it.
    pub fn project_path(&self, relative: &str) -> PathBuf {
        under(&self.project(), relative)
    }

    pub fn project_root(&self) -> String {
        self.project().display().to_string()
    }
}

/// `relative` (`/`-separated) under `folder`, joined part by part: the system's separators, as
/// the module joins the paths it lists (`C:\\…\\home\\.claude\\skills` on Windows).
fn under(folder: &Path, relative: &str) -> PathBuf {
    let mut path = folder.to_path_buf();
    path.extend(relative.split('/'));
    path
}

pub struct Module {
    pub handlers: CatalogHandlers,
    pub changes: EventSubscription<CatalogChanged>,
    /// The module's (production) entry watcher, shared with the test's own subscriptions.
    entries: Arc<dyn EntryWatcher>,
}

/// The production module on the fixture's fake home.
pub fn module(fixture: &Fixture) -> Module {
    let entries = files::wiring::entry_watcher();
    let handlers = CatalogHandlers::new(
        entries.clone(),
        CatalogHomes {
            claude: fixture.home_path(".claude"),
            codex: fixture.home_path(".codex"),
        },
    );
    let changes = handlers.changes().subscribe();
    Module {
        handlers,
        changes,
        entries,
    }
}

impl Module {
    /// Returns once every change already made directly in or under `folder` has been handed to
    /// the module (which published it, or not), with nothing left to come.
    ///
    /// The watcher hands a folder's changes over in order, a burst at a time, to each of its
    /// subscribers on one thread. A marker written now is heard by a subscriber of the test's
    /// once every change before it was handed over; its burst may still be under way for the
    /// module, so a second marker is heard too.
    pub fn settle(&self, folder: &Path) {
        let heard = Arc::new(Heard::default());
        let subscription = self
            .entries
            .subscribe(folder, &[], heard.clone())
            .expect("folder followed");
        for marker in ["tack-settled-1", "tack-settled-2"] {
            fs::write(folder.join(marker), "").expect("marker");
            assert!(
                eventually(TIMEOUT, || heard
                    .0
                    .lock()
                    .expect("lock")
                    .iter()
                    .any(|path| path == marker)),
                "{marker} never heard in {}",
                folder.display()
            );
        }
        self.entries.unsubscribe(subscription);
    }
}

/// The paths a subscription of the test heard about.
#[derive(Default)]
struct Heard(Mutex<Vec<String>>);

impl EntryChangeListener for Heard {
    fn changed(&self, changes: &EntryChanges) {
        self.0
            .lock()
            .expect("lock")
            .extend(changes.paths().iter().cloned());
    }
}

pub fn list(module: &Module, root: Option<&str>) -> Vec<CatalogItemView> {
    module
        .handlers
        .list_catalog
        .handle(ListCatalogQuery {
            root: root.map(str::to_owned),
        })
        .expect("listed")
}

/// Waits up to `within` for an event that satisfies `wanted` (the events before it are consumed).
pub fn wait_for_change(
    changes: &mut EventSubscription<CatalogChanged>,
    within: Duration,
    wanted: impl Fn(&CatalogChanged) -> bool,
) -> Option<CatalogChanged> {
    wait_for_event(changes, within, |change| wanted(&change).then_some(change))
}
