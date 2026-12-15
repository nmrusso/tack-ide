//! Builds the Settings module: the settings storage (SQLite in the app, in memory for the
//! application tests and the Session module's in-memory build), the setting store, the app
//! settings (kept in memory once read) and every handler. The composition root manages
//! `SettingsHandlers` as Tauri state, registers `ui_events()` and calls `forward_events_to_ui`
//! once the app is set up.
//! Other modules read the settings through `read_settings` (cheap: a shared copy from memory)
//! or follow `changes()`.

use std::sync::Arc;

use shared::{BroadcastEventBus, EventBus, SharedError};
use storage::SqlitePool;
use tauri::{AppHandle, Runtime};
use tauri_specta::{Events, collect_events};

use crate::application::handlers::default_launch_options_handler::DefaultLaunchOptionsHandler;
use crate::application::handlers::get_settings_handler::GetSettingsHandler;
use crate::application::handlers::get_ui_language_handler::GetUiLanguageHandler;
use crate::application::handlers::read_settings_handler::ReadSettingsHandler;
use crate::application::handlers::remember_launch_options_handler::RememberLaunchOptionsHandler;
use crate::application::handlers::reset_settings_handler::ResetSettingsHandler;
use crate::application::handlers::set_ui_language_handler::SetUiLanguageHandler;
use crate::application::handlers::update_settings_handler::UpdateSettingsHandler;
use crate::application::services::app_settings_store::AppSettingsStore;
use crate::application::services::launch_options_memory::LaunchOptionsMemory;
use crate::application::services::setting_store::SettingStore;
use crate::domain::events::settings_changed::SettingsChanged;
use crate::domain::repositories::settings_repository::SettingsRepository;
use crate::infrastructure::repositories::in_memory_settings_repository::InMemorySettingsRepository;
use crate::infrastructure::repositories::sqlite_settings_repository::SqliteSettingsRepository;
use crate::presentation::gateways::settings_changed_event::SettingsChangedEvent;
use crate::presentation::gateways::settings_changed_gateway;

/// The module's use cases, ready to call from entry points and from other modules' adapters.
/// Clones share the same settings.
#[derive(Clone)]
pub struct SettingsHandlers {
    pub get_settings: GetSettingsHandler,
    pub read_settings: ReadSettingsHandler,
    pub update_settings: UpdateSettingsHandler,
    pub reset_settings: ResetSettingsHandler,
    pub get_ui_language: GetUiLanguageHandler,
    pub set_ui_language: SetUiLanguageHandler,
    pub remember_launch_options: RememberLaunchOptionsHandler,
    pub default_launch_options: DefaultLaunchOptionsHandler,
    changes: Arc<dyn EventBus<SettingsChanged>>,
}

/// Where settings are kept.
struct SettingsStorage(Arc<dyn SettingsRepository>);

impl SettingsStorage {
    /// Saved in `pool` (`settings`), across restarts; saves fail with `StorageReadOnly` when the
    /// database only accepts reads.
    fn sqlite(pool: SqlitePool) -> Self {
        Self(Arc::new(SqliteSettingsRepository::new(pool)))
    }

    /// In memory only.
    fn in_memory() -> Self {
        Self(Arc::new(InMemorySettingsRepository::default()))
    }
}

impl SettingsHandlers {
    /// Production: settings are saved in `pool` (saves fail with `StorageReadOnly` when the
    /// database only accepts reads). Blocking.
    pub fn new(pool: SqlitePool) -> Self {
        Self::build(SettingsStorage::sqlite(pool))
    }

    /// Settings in memory only (the application tests, and the Session module when it is built
    /// without the app's settings).
    pub fn in_memory() -> Self {
        Self::build(SettingsStorage::in_memory())
    }

    /// Builds every handler, once, on `storage`.
    fn build(storage: SettingsStorage) -> Self {
        let changes: Arc<dyn EventBus<SettingsChanged>> =
            Arc::new(BroadcastEventBus::<SettingsChanged>::default());
        let store = SettingStore::new(storage.0);
        let memory = LaunchOptionsMemory::new(store.clone());
        let settings = AppSettingsStore::new(store, changes.clone());
        Self {
            get_settings: GetSettingsHandler::new(settings.clone()),
            read_settings: ReadSettingsHandler::new(settings.clone()),
            update_settings: UpdateSettingsHandler::new(settings.clone()),
            reset_settings: ResetSettingsHandler::new(settings.clone()),
            get_ui_language: GetUiLanguageHandler::new(settings.clone()),
            set_ui_language: SetUiLanguageHandler::new(settings),
            remember_launch_options: RememberLaunchOptionsHandler::new(memory.clone()),
            default_launch_options: DefaultLaunchOptionsHandler::new(memory),
            changes,
        }
    }

    /// Where `SettingsChanged` is published (subscribe to follow the settings).
    pub fn changes(&self) -> &dyn EventBus<SettingsChanged> {
        self.changes.as_ref()
    }
}

/// The module's typed Tauri events, for `tauri_specta::Builder::events`.
pub fn ui_events() -> Events {
    collect_events![SettingsChangedEvent]
}

/// Forwards `SettingsChanged` to the UI (`settings-changed`). Call after `mount_events`.
///
/// # Errors
///
/// `NoAsyncRuntime` when called outside an async runtime.
pub fn forward_events_to_ui<R: Runtime>(
    app: &AppHandle<R>,
    handlers: &SettingsHandlers,
) -> Result<(), SharedError> {
    settings_changed_gateway::start(app.clone(), handlers.changes.subscribe())?;
    Ok(())
}
