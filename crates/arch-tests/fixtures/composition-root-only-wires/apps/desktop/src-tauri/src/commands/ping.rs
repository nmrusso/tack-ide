//! Allowed: the root's own Tauri commands and their error type.
pub struct PingCommandError;

#[tauri::command]
pub fn ping() -> String {
    "pong".to_owned()
}
