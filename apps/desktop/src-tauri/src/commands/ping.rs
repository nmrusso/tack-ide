/// Health check of the IPC bridge: the UI calls it through the generated bindings at startup.
#[tauri::command]
pub fn ping() -> String {
    "pong".to_owned()
}
