//! Builds the Files module: the filesystem adapters, the path guard, the module's bus
//! (`changes`) and every handler. The composition root manages `FileHandlers` as Tauri state,
//! registers `ui_events()` and calls `forward_events_to_ui` once the app is set up; other
//! modules subscribe to `changes()`.
//!
//! With the `test-support` feature (tests only, enabled from `[dev-dependencies]`), it also builds
//! the production adapters with a given environment and short debounce windows
//! (`FileHandlers::with_revealer`, `file_system_with`, `debounced_entry_watcher`,
//! `debounced_file_watcher`) or small watch limits (`limited_entry_watcher`, `WatchLimits`), one
//! whose saves fail where a test says (`file_system_with_save_fault`, `SaveFault`), handlers
//! another process races at a step a test names (`FileHandlers::with_step_hook`,
//! `OperationStep`), and how a save writes a file
//! (`SaveStrategy`, `FileOwnership`).

#[cfg(any(test, feature = "test-support"))]
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use shared::{
    BroadcastEventBus, DebounceWindows, EventBus, FixedProcessEnvironment, KnownRoots,
    ProcessEnvironment, RootAllowList, SharedError,
};
use tauri::{AppHandle, Runtime};
use tauri_specta::{Events, collect_events};

use crate::application::commands::unwatch_all_roots_command::UnwatchAllRootsCommand;
use crate::application::handlers::create_directory_handler::CreateDirectoryHandler;
use crate::application::handlers::create_file_handler::CreateFileHandler;
use crate::application::handlers::delete_entry_handler::DeleteEntryHandler;
use crate::application::handlers::duplicate_entry_handler::DuplicateEntryHandler;
use crate::application::handlers::find_files_handler::FindFilesHandler;
use crate::application::handlers::hold_root_handler::HoldRootHandler;
use crate::application::handlers::let_go_root_handler::LetGoRootHandler;
use crate::application::handlers::list_directory_handler::ListDirectoryHandler;
use crate::application::handlers::move_entry_handler::MoveEntryHandler;
use crate::application::handlers::read_exact_file_handler::ReadExactFileHandler;
use crate::application::handlers::read_file_handler::ReadFileHandler;
use crate::application::handlers::rename_entry_handler::RenameEntryHandler;
use crate::application::handlers::reveal_in_system_handler::RevealInSystemHandler;
use crate::application::handlers::unwatch_all_roots_handler::UnwatchAllRootsHandler;
use crate::application::handlers::unwatch_root_handler::UnwatchRootHandler;
use crate::application::handlers::watch_root_handler::WatchRootHandler;
use crate::application::handlers::write_file_handler::WriteFileHandler;
use crate::application::ports::entry_watcher::EntryWatcher;
use crate::application::ports::file_operations::FileOperations;
use crate::application::ports::file_system::FileSystem;
use crate::application::ports::file_watcher::FileWatcher;
use crate::application::ports::system_revealer::SystemRevealer;
use crate::application::services::path_guard::PathGuard;
use crate::domain::events::files_changed::FilesChanged;
use crate::domain::model::watched_roots::WatchedRoots;
#[cfg(any(test, feature = "test-support"))]
pub use crate::domain::types::watch_limits::WatchLimits;
#[cfg(not(any(test, feature = "test-support")))]
use crate::domain::types::watch_limits::WatchLimits;
#[cfg(windows)]
use crate::infrastructure::services::explorer_system_revealer::ExplorerSystemRevealer;
#[cfg(any(test, feature = "test-support"))]
pub use crate::infrastructure::services::file_ownership::FileOwnership;
#[cfg(any(target_os = "macos", test, feature = "test-support"))]
use crate::infrastructure::services::finder_system_revealer::FinderSystemRevealer;
use crate::infrastructure::services::ignore_file_system::IgnoreFileSystem;
use crate::infrastructure::services::ignore_rules::IgnoreRules;
use crate::infrastructure::services::multiplexed_entry_watcher::MultiplexedEntryWatcher;
use crate::infrastructure::services::notify_file_watcher::NotifyFileWatcher;
#[cfg(any(test, feature = "test-support"))]
pub use crate::infrastructure::services::operation_step::OperationStep;
#[cfg(any(test, feature = "test-support"))]
pub use crate::infrastructure::services::save_fault::SaveFault;
#[cfg(any(test, feature = "test-support"))]
pub use crate::infrastructure::services::save_strategy::SaveStrategy;
use crate::infrastructure::services::std_file_operations::StdFileOperations;
#[cfg(any(test, feature = "test-support"))]
use crate::infrastructure::services::step_hook::StepHook;
#[cfg(not(any(target_os = "macos", windows)))]
use crate::infrastructure::services::xdg_system_revealer::XdgSystemRevealer;
use crate::presentation::gateways::files_changed_event::FilesChangedEvent;
use crate::presentation::gateways::files_changed_gateway;

/// How the file watcher groups a root's changes into one `FilesChanged`: a burst ends after
/// `quiet` without a new change, or `max_delay` after it started (so a never-ending build still
/// reports within a second).
pub const FILE_WATCH_DEBOUNCE: DebounceWindows =
    DebounceWindows::new(Duration::from_millis(150), Duration::from_millis(750));

/// The module's use cases, ready to call from entry points (Tauri commands).
#[derive(Clone)]
pub struct FileHandlers {
    pub list_directory: ListDirectoryHandler,
    pub read_file: ReadFileHandler,
    /// A file outside every root, for the module that vouches for it.
    pub read_exact_file: ReadExactFileHandler,
    pub write_file: WriteFileHandler,
    pub find_files: FindFilesHandler,
    pub create_file: CreateFileHandler,
    pub create_directory: CreateDirectoryHandler,
    pub rename_entry: RenameEntryHandler,
    pub move_entry: MoveEntryHandler,
    pub duplicate_entry: DuplicateEntryHandler,
    pub delete_entry: DeleteEntryHandler,
    pub watch_root: WatchRootHandler,
    pub unwatch_root: UnwatchRootHandler,
    /// Other modules follow a root through these, whatever the page does.
    pub hold_root: HoldRootHandler,
    pub let_go_root: LetGoRootHandler,
    /// A page that goes ends its watches.
    pub unwatch_all_roots: UnwatchAllRootsHandler,
    pub reveal_in_system: RevealInSystemHandler,
    roots: RootAllowList,
    changes: Arc<dyn EventBus<FilesChanged>>,
}

/// Every port of the module: the file system, the file operations, the tree's watcher, the
/// desktop file manager and the bus the watcher publishes `FilesChanged` on (`FileHandlers::new`
/// passes the real ones and the module's own bus; the tests pass fakes).
pub struct FilePorts {
    pub file_system: Arc<dyn FileSystem>,
    pub operations: Arc<dyn FileOperations>,
    pub watcher: Arc<dyn FileWatcher>,
    pub revealer: Arc<dyn SystemRevealer>,
    pub changes: Arc<dyn EventBus<FilesChanged>>,
}

impl FileHandlers {
    /// Production: the local disk, the system trash, inotify (changes published on the
    /// module's own bus, `changes()`) and the desktop file manager; the global git excludes
    /// found through the app's own environment.
    #[expect(
        clippy::new_without_default,
        reason = "the production wiring (disk, inotify, file manager), not a neutral default"
    )]
    pub fn new() -> Self {
        let environment = this_process_environment();
        let changes = changes_bus();
        Self::build(FilePorts {
            file_system: local_file_system(environment.clone()),
            operations: Arc::new(StdFileOperations::default()),
            watcher: notify_file_watcher(
                changes.clone(),
                FILE_WATCH_DEBOUNCE,
                environment,
                WatchLimits::DEFAULT,
            ),
            revealer: system_revealer(),
            changes,
        })
    }

    /// The local disk and inotify (its bursts grouped by `windows`), the global git excludes
    /// found through `environment`, with `revealer` instead of the desktop file manager (tests
    /// never open one, pass short windows and never the contributor's own environment).
    #[cfg(any(test, feature = "test-support"))]
    pub fn with_revealer(
        revealer: Arc<dyn SystemRevealer>,
        windows: DebounceWindows,
        environment: Arc<dyn ProcessEnvironment>,
    ) -> Self {
        Self::with_step_hook(revealer, windows, environment, |_step| {})
    }

    /// Like `with_revealer`, calling `hook` at each step of a read, a save or a file operation
    /// at which another process could change the tree.
    #[cfg(any(test, feature = "test-support"))]
    pub fn with_step_hook(
        revealer: Arc<dyn SystemRevealer>,
        windows: DebounceWindows,
        environment: Arc<dyn ProcessEnvironment>,
        hook: impl Fn(OperationStep) + Send + Sync + 'static,
    ) -> Self {
        let changes = changes_bus();
        let steps = StepHook::new(hook);
        let rules = Arc::new(IgnoreRules::new(environment.clone()));
        Self::build(FilePorts {
            file_system: Arc::new(IgnoreFileSystem::new(rules).with_step_hook(steps.clone())),
            operations: Arc::new(StdFileOperations::with_step_hook(steps)),
            watcher: notify_file_watcher(
                changes.clone(),
                windows,
                environment,
                WatchLimits::DEFAULT,
            ),
            revealer,
            changes,
        })
    }

    /// Builds every handler, once, on `ports`.
    pub fn build(ports: FilePorts) -> Self {
        let FilePorts {
            file_system,
            operations,
            watcher,
            revealer,
            changes: bus,
        } = ports;
        let roots = RootAllowList::default();
        let guard = Arc::new(PathGuard::new(file_system.clone(), roots.clone()));
        let changes = Arc::new(Mutex::new(()));
        let watched = Arc::new(Mutex::new(WatchedRoots::default()));
        Self {
            list_directory: ListDirectoryHandler::new(guard.clone(), file_system.clone()),
            read_file: ReadFileHandler::new(guard.clone(), file_system.clone()),
            read_exact_file: ReadExactFileHandler::new(file_system.clone()),
            write_file: WriteFileHandler::new(guard.clone(), file_system.clone(), changes.clone()),
            find_files: FindFilesHandler::new(guard.clone(), file_system.clone()),
            create_file: CreateFileHandler::new(guard.clone(), operations.clone(), changes.clone()),
            create_directory: CreateDirectoryHandler::new(
                guard.clone(),
                operations.clone(),
                changes.clone(),
            ),
            rename_entry: RenameEntryHandler::new(
                guard.clone(),
                operations.clone(),
                changes.clone(),
            ),
            move_entry: MoveEntryHandler::new(guard.clone(), operations.clone(), changes.clone()),
            duplicate_entry: DuplicateEntryHandler::new(
                guard.clone(),
                file_system,
                operations.clone(),
                changes.clone(),
            ),
            delete_entry: DeleteEntryHandler::new(guard.clone(), operations, changes),
            watch_root: WatchRootHandler::new(guard.clone(), watcher.clone(), watched.clone()),
            unwatch_root: UnwatchRootHandler::new(guard.clone(), watcher.clone(), watched.clone()),
            hold_root: HoldRootHandler::new(guard.clone(), watcher.clone(), watched.clone()),
            let_go_root: LetGoRootHandler::new(watcher.clone(), watched.clone()),
            unwatch_all_roots: UnwatchAllRootsHandler::new(watcher, watched),
            reveal_in_system: RevealInSystemHandler::new(guard, revealer),
            roots,
            changes: bus,
        }
    }

    /// Where the watched roots' `FilesChanged` are published (subscribe to follow them).
    pub fn changes(&self) -> &dyn EventBus<FilesChanged> {
        self.changes.as_ref()
    }

    /// From now on only `known` roots are served (open projects' and live sessions' folders);
    /// until then any absolute folder is. Releasing a watcher works for any root.
    pub fn restrict_roots_to(&self, known: Arc<dyn KnownRoots>) {
        self.roots.restrict_to(known);
    }

    /// A (re)loaded page starts with no watched root: the ones the previous page asked for stop.
    pub fn release_page(&self) {
        let roots = self.unwatch_all_roots.handle(UnwatchAllRootsCommand);
        tracing::info!(roots, "file roots unwatched");
    }

    /// The app's exit: the page watches no root any more (a module lets go of its own).
    pub fn shutdown(&self) {
        self.release_page();
    }
}

/// The desktop's file manager: Finder (`open -R`) on macOS, File Explorer
/// (`explorer.exe /select,"<path>"`) on Windows, the freedesktop one elsewhere. Also for the
/// modules that show a file through this module's contract.
pub fn system_revealer() -> Arc<dyn SystemRevealer> {
    #[cfg(target_os = "macos")]
    let revealer = FinderSystemRevealer::new();
    #[cfg(windows)]
    let revealer = ExplorerSystemRevealer::new();
    #[cfg(not(any(target_os = "macos", windows)))]
    let revealer = XdgSystemRevealer;
    Arc::new(revealer)
}

/// The macOS `SystemRevealer` (`open -R <path>`) with `open` as its program (tests pass a script
/// that records what it is asked: Finder never opens).
#[cfg(any(test, feature = "test-support"))]
pub fn finder_system_revealer(open: PathBuf) -> Arc<dyn SystemRevealer> {
    Arc::new(FinderSystemRevealer::with_program(open))
}

/// The Windows `SystemRevealer` (`explorer.exe /select,"<path>"`) with `explorer` as its program
/// (tests pass a script that records its command line: Explorer never opens).
#[cfg(all(windows, any(test, feature = "test-support")))]
pub fn explorer_system_revealer(explorer: PathBuf) -> Arc<dyn SystemRevealer> {
    Arc::new(ExplorerSystemRevealer::with_program(explorer))
}

/// The production `FileSystem` (the local disk, ignore rules from the `ignore` crate, the
/// global git excludes found through the app's own environment), for modules that read files
/// through this module's contract.
pub fn file_system() -> Arc<dyn FileSystem> {
    local_file_system(this_process_environment())
}

/// The local-disk `FileSystem` with the global git excludes found through `environment`
/// (`HOME`, `XDG_CONFIG_HOME`, `GIT_CONFIG_GLOBAL`, `GIT_CONFIG_SYSTEM`).
#[cfg(any(test, feature = "test-support"))]
pub fn file_system_with(environment: Arc<dyn ProcessEnvironment>) -> Arc<dyn FileSystem> {
    local_file_system(environment)
}

/// Like `file_system_with`, its saves meeting `fault` (the failures an unprivileged user meets,
/// however the tests run).
#[cfg(any(test, feature = "test-support"))]
pub fn file_system_with_save_fault(
    environment: Arc<dyn ProcessEnvironment>,
    fault: SaveFault,
) -> Arc<dyn FileSystem> {
    Arc::new(IgnoreFileSystem::new(Arc::new(IgnoreRules::new(environment))).with_save_fault(fault))
}

/// The production `EntryWatcher` (inotify, `FILE_WATCH_DEBOUNCE`), for the modules that follow
/// some entries of their folders through this module's contract. Build it once and give it to
/// every such module: a folder is then watched once whoever subscribes to it. Its watches are
/// not the tree's (`FileHandlers`).
pub fn entry_watcher() -> Arc<dyn EntryWatcher> {
    multiplexed_entry_watcher(FILE_WATCH_DEBOUNCE, WatchLimits::DEFAULT)
}

/// An `EntryWatcher` whose bursts are grouped by `windows` instead of `FILE_WATCH_DEBOUNCE`
/// (tests pass short ones).
#[cfg(any(test, feature = "test-support"))]
pub fn debounced_entry_watcher(windows: DebounceWindows) -> Arc<dyn EntryWatcher> {
    multiplexed_entry_watcher(windows, WatchLimits::DEFAULT)
}

/// Like `debounced_entry_watcher`, following folders within `limits` instead of the app's (tests
/// reach small ones with small trees).
#[cfg(any(test, feature = "test-support"))]
pub fn limited_entry_watcher(
    windows: DebounceWindows,
    limits: WatchLimits,
) -> Arc<dyn EntryWatcher> {
    multiplexed_entry_watcher(windows, limits)
}

/// A `FileWatcher` (inotify) publishing on `changes`, its bursts grouped by `windows` instead of
/// `FILE_WATCH_DEBOUNCE` (tests pass short ones), the global git excludes found through
/// `environment`.
#[cfg(any(test, feature = "test-support"))]
pub fn debounced_file_watcher(
    changes: Arc<dyn EventBus<FilesChanged>>,
    windows: DebounceWindows,
    environment: Arc<dyn ProcessEnvironment>,
) -> Arc<dyn FileWatcher> {
    notify_file_watcher(changes, windows, environment, WatchLimits::DEFAULT)
}

/// The local disk, ignore rules from the `ignore` crate, the global git excludes found through
/// `environment`.
fn local_file_system(environment: Arc<dyn ProcessEnvironment>) -> Arc<dyn FileSystem> {
    Arc::new(IgnoreFileSystem::new(Arc::new(IgnoreRules::new(
        environment,
    ))))
}

/// One inotify watch per folder shared by every subscriber, its bursts grouped by `windows`,
/// the folders under the entries followed within `limits`.
fn multiplexed_entry_watcher(
    windows: DebounceWindows,
    limits: WatchLimits,
) -> Arc<dyn EntryWatcher> {
    // Entries are followed whether the ignore rules match them or not: no environment is read
    // for the global excludes.
    let environment: Arc<dyn ProcessEnvironment> =
        Arc::new(FixedProcessEnvironment::new(Vec::new()));
    Arc::new(MultiplexedEntryWatcher::new(
        local_file_system(environment.clone()),
        move |changes| notify_file_watcher(changes, windows, environment.clone(), limits),
    ))
}

/// Inotify publishing on `changes`, its bursts grouped by `windows`, the global git excludes
/// found through `environment`, followed entries within `limits`.
fn notify_file_watcher(
    changes: Arc<dyn EventBus<FilesChanged>>,
    windows: DebounceWindows,
    environment: Arc<dyn ProcessEnvironment>,
    limits: WatchLimits,
) -> Arc<dyn FileWatcher> {
    Arc::new(NotifyFileWatcher::new(
        changes,
        windows,
        Arc::new(IgnoreRules::new(environment)),
        limits,
    ))
}

/// The module's bus of file changes.
fn changes_bus() -> Arc<dyn EventBus<FilesChanged>> {
    Arc::new(BroadcastEventBus::<FilesChanged>::default())
}

/// The app's own environment as it is now (variables that are not UTF-8 left out): where
/// production looks for the global git config and excludes.
fn this_process_environment() -> Arc<dyn ProcessEnvironment> {
    Arc::new(FixedProcessEnvironment::new(
        std::env::vars_os()
            .filter_map(|(name, value)| Some((name.into_string().ok()?, value.into_string().ok()?)))
            .collect(),
    ))
}

/// The module's typed Tauri events, for `tauri_specta::Builder::events`.
pub fn ui_events() -> Events {
    collect_events![FilesChangedEvent]
}

/// Forwards `FilesChanged` from the bus to the UI. Call after `mount_events`.
///
/// # Errors
///
/// `NoAsyncRuntime` when called outside an async runtime.
pub fn forward_events_to_ui<R: Runtime>(
    app: &AppHandle<R>,
    handlers: &FileHandlers,
) -> Result<(), SharedError> {
    files_changed_gateway::start(app.clone(), handlers.changes.subscribe())?;
    Ok(())
}
