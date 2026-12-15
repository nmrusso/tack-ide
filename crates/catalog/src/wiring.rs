//! Builds the Catalog module: the disk sources (Claude's and Codex's folders), the watcher
//! (over the Files module's contract), the module's bus and every handler. The composition root
//! manages `CatalogHandlers` as Tauri state, registers `ui_events()` and calls
//! `forward_events_to_ui` once the app is set up.

use std::path::PathBuf;
use std::sync::Arc;

use files::EntryWatcher;
use shared::{BroadcastEventBus, EventBus, KnownRoots, RootAllowList, SharedError};
use tauri::{AppHandle, Runtime};
use tauri_specta::{Events, collect_events};

use crate::application::commands::unwatch_all_catalogs_command::UnwatchAllCatalogsCommand;
use crate::application::handlers::list_catalog_handler::ListCatalogHandler;
use crate::application::handlers::read_catalog_item_handler::ReadCatalogItemHandler;
use crate::application::handlers::unwatch_all_catalogs_handler::UnwatchAllCatalogsHandler;
use crate::application::handlers::unwatch_catalog_handler::UnwatchCatalogHandler;
use crate::application::handlers::watch_catalog_handler::WatchCatalogHandler;
use crate::application::ports::catalog_sources::CatalogSources;
use crate::application::ports::catalog_watcher::CatalogWatcher;
use crate::application::services::catalog_change_publisher::CatalogChangePublisher;
use crate::application::services::catalog_loader::CatalogLoader;
use crate::domain::events::catalog_changed::CatalogChanged;
use crate::infrastructure::services::module_catalog_sources::ModuleCatalogSources;
use crate::infrastructure::services::module_catalog_watcher::ModuleCatalogWatcher;
use crate::presentation::gateways::catalog_changed_event::CatalogChangedEvent;
use crate::presentation::gateways::catalog_changed_gateway;

/// The module's use cases, ready to call from entry points (Tauri commands).
pub struct CatalogHandlers {
    pub list_catalog: ListCatalogHandler,
    pub read_catalog_item: ReadCatalogItemHandler,
    pub watch_catalog: WatchCatalogHandler,
    pub unwatch_catalog: UnwatchCatalogHandler,
    /// A page reload or the app's exit stops every watcher.
    pub unwatch_all_catalogs: UnwatchAllCatalogsHandler,
    roots: RootAllowList,
    changes: Arc<dyn EventBus<CatalogChanged>>,
}

/// Every dependency of the module: its ports and its bus (`CatalogHandlers::new` passes the real
/// ones and the module's own bus; the application tests pass fakes).
pub struct CatalogPorts {
    pub sources: Arc<dyn CatalogSources>,
    pub watcher: Arc<dyn CatalogWatcher>,
    pub changes: Arc<dyn EventBus<CatalogChanged>>,
}

/// Where Claude's and Codex's own folders are.
pub struct CatalogHomes {
    pub claude: PathBuf,
    pub codex: PathBuf,
}

impl CatalogHomes {
    /// The user's: Claude's folder is `$CLAUDE_CONFIG_DIR` or `~/.claude`, Codex's is
    /// `$CODEX_HOME` or `~/.codex` (a relative variable is ignored).
    pub fn from_env() -> Self {
        let home = dirs::home_dir().unwrap_or_else(|| {
            tracing::warn!("no home folder: the user's skills and commands are not listed");
            PathBuf::from("/")
        });
        let from_env = |name: &str, default: &str| {
            std::env::var_os(name)
                .map(PathBuf::from)
                .filter(|path| path.is_absolute())
                .unwrap_or_else(|| home.join(default))
        };
        Self {
            claude: from_env("CLAUDE_CONFIG_DIR", ".claude"),
            codex: from_env("CODEX_HOME", ".codex"),
        }
    }
}

impl CatalogHandlers {
    /// Production: the catalog folders under `homes` (the app passes `CatalogHomes::from_env`)
    /// and the working trees, read through the Files module's contract and followed through
    /// its shared `entries` watcher (`files::wiring::entry_watcher`). Changes are published on
    /// a bus of the module's own (`changes()`).
    pub fn new(entries: Arc<dyn EntryWatcher>, homes: CatalogHomes) -> Self {
        let file_system = ::files::wiring::file_system();
        Self::build(CatalogPorts {
            sources: Arc::new(ModuleCatalogSources::new(
                file_system.clone(),
                homes.claude,
                homes.codex,
            )),
            watcher: Arc::new(ModuleCatalogWatcher::new(file_system, entries)),
            changes: Arc::new(BroadcastEventBus::<CatalogChanged>::default()),
        })
    }

    /// Every handler, each built once, over `ports`.
    pub fn build(ports: CatalogPorts) -> Self {
        let CatalogPorts {
            sources,
            watcher,
            changes,
        } = ports;
        let roots = RootAllowList::default();
        let loader = Arc::new(CatalogLoader::new(sources.clone()));
        let publisher = Arc::new(CatalogChangePublisher::new(changes.clone()));
        Self {
            list_catalog: ListCatalogHandler::new(loader.clone(), roots.clone()),
            read_catalog_item: ReadCatalogItemHandler::new(loader.clone()),
            watch_catalog: WatchCatalogHandler::new(
                sources,
                watcher.clone(),
                publisher,
                roots.clone(),
            ),
            unwatch_catalog: UnwatchCatalogHandler::new(watcher.clone(), loader),
            unwatch_all_catalogs: UnwatchAllCatalogsHandler::new(watcher),
            roots,
            changes,
        }
    }

    /// Where `CatalogChanged` is published (subscribe to follow the watched catalogs).
    pub fn changes(&self) -> &dyn EventBus<CatalogChanged> {
        self.changes.as_ref()
    }

    /// From now on only `known` roots are served (open projects' and live sessions' folders);
    /// until then any absolute folder is. Releasing a watcher works for any root.
    pub fn restrict_roots_to(&self, known: Arc<dyn KnownRoots>) {
        self.roots.restrict_to(known);
    }

    /// A (re)loaded page starts with no watched catalog: the folders the previous page showed
    /// are no longer watched.
    pub fn release_page(&self) {
        let catalogs = self.unwatch_all_catalogs.handle(UnwatchAllCatalogsCommand);
        tracing::info!(catalogs, "catalog watchers stopped");
    }

    /// The app's exit: no catalog folder stays watched.
    pub fn shutdown(&self) {
        self.release_page();
    }
}

/// The module's typed Tauri events, for `tauri_specta::Builder::events`.
pub fn ui_events() -> Events {
    collect_events![CatalogChangedEvent]
}

/// Forwards `CatalogChanged` from the bus to the UI. Call after `mount_events`.
///
/// # Errors
///
/// `NoAsyncRuntime` when called outside an async runtime.
pub fn forward_events_to_ui<R: Runtime>(
    app: &AppHandle<R>,
    handlers: &CatalogHandlers,
) -> Result<(), SharedError> {
    catalog_changed_gateway::start(app.clone(), handlers.changes.subscribe())?;
    Ok(())
}
