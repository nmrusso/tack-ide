//! Settings module (TECHNICAL.md §3.5 Settings, §6.1): the user's preferences, one JSON value
//! per key in SQLite (`settings`), each with the version of its shape (`schema_version`).
//!
//! - A setting is known by its `SettingDefinition`: its key and the pure upgrades of its shape
//!   (`vN → vN+1`). A value saved in an older shape is upgraded when read and written back in
//!   the current one; a shape this app does not know (a newer app's) is not guessed.
//! - First setting: the UI language (`ui.language`: `"system"`, the default, follows the OS
//!   locale; `"en"`; `"es"`), through `get_ui_language` / `set_ui_language`. A stored value that
//!   cannot be used reads as `system`.
//! - Remembered launch options (`sessions.lastLaunchOptions`): the options the last session of
//!   each (project, provider) was created with (`RememberLaunchOptions`, sent by the Session
//!   module); `default_launch_options` answers them, else the provider's defaults.
//! - App settings (`AppSettings`), one versioned key per section: `general` (shell, default
//!   worktree mode of new projects, LSP idle grace, stall thresholds, the resource total's refresh; the UI language keeps
//!   `ui.language`), `terminal` (font, theme colors, cursor, scrollback), `keybindings` (action
//!   id → binding or `null` = unbound), `languageServers` (language → command) and `assistant`
//!   (the editor's code assistant: provider, model per provider, project context, timeout; read
//!   by the Assist module). `get_settings` reads them for the UI; other modules read them with
//!   `ReadSettings` (kept in memory once read and shared: the same `Arc` until a change is
//!   saved, so they may read on every use);
//!   `update_settings` changes some (all checked first), `reset_settings` puts a page back to
//!   its defaults. Every change is published as `SettingsChanged` and reaches the UI as
//!   `settings-changed`. A section whose stored value cannot be used reads as its defaults.
//! - A database that only accepts reads makes saves fail with `StorageReadOnly`
//!   (`storageReadOnly` for the UI); reads still work.
//!
//! Contract: the commands/queries, the views, the event, the error, the Tauri commands and
//! `wiring`.

mod application;
mod domain;
mod infrastructure;
mod presentation;
pub mod wiring;

pub use application::commands::assistant_settings_patch::AssistantSettingsPatch;
pub use application::commands::general_settings_patch::GeneralSettingsPatch;
pub use application::commands::keybindings_patch::KeybindingsPatch;
pub use application::commands::language_servers_patch::LanguageServersPatch;
pub use application::commands::remember_launch_options_command::RememberLaunchOptionsCommand;
pub use application::commands::reset_settings_command::ResetSettingsCommand;
pub use application::commands::set_ui_language_command::SetUiLanguageCommand;
pub use application::commands::terminal_settings_patch::TerminalSettingsPatch;
pub use application::commands::update_settings_command::UpdateSettingsCommand;
pub use application::mappers::app_settings_view::AppSettingsView;
pub use application::mappers::cursor_style_view::CursorStyleView;
pub use application::mappers::default_worktree_mode_view::DefaultWorktreeModeView;
pub use application::mappers::language_server_command_view::LanguageServerCommandView;
pub use application::mappers::settings_section_view::SettingsSectionView;
pub use application::mappers::terminal_theme_view::TerminalThemeView;
pub use application::mappers::ui_language_view::UiLanguageView;
pub use application::queries::default_launch_options_query::DefaultLaunchOptionsQuery;
pub use application::queries::get_settings_query::GetSettingsQuery;
pub use application::queries::get_ui_language_query::GetUiLanguageQuery;
pub use application::queries::read_settings_query::ReadSettingsQuery;
pub use domain::events::settings_changed::SettingsChanged;
pub use domain::model::app_settings::AppSettings;
pub use domain::types::assistant_provider::AssistantProvider;
pub use domain::types::settings_error::SettingsError;
pub use domain::types::ui_language::UiLanguage;
pub use presentation::commands::default_launch_options::default_launch_options;
pub use presentation::commands::get_settings::get_settings;
pub use presentation::commands::get_ui_language::get_ui_language;
pub use presentation::commands::reset_settings::reset_settings;
pub use presentation::commands::set_ui_language::set_ui_language;
pub use presentation::commands::update_settings::update_settings;
