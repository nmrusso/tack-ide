//! App-level Tauri commands. Module commands live in each module's `presentation/commands` and are
//! only registered here (in `bindings::specta_builder`); a command the UI sends once for several
//! modules (`set_notification_texts`) lives here and hands each module its part, and so does
//! what every output channel shares (`acknowledge_output`).

pub mod acknowledge_output;
pub mod check_for_update;
pub mod get_storage_status;
pub mod install_update;
pub mod open_web_page;
pub mod ping;
pub mod restart_app;
pub mod set_notification_texts;
pub mod set_window_theme;
pub mod update_command_error;
