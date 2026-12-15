use tauri::{AppHandle, Runtime, State};

use crate::relaunch::Relaunch;

/// Restarts the app (e.g. to apply an installed update): the normal shutdown runs first (open
/// sessions are saved for restore, terminals end), then the new process starts and waits for this
/// one to be gone before taking over. The UI hears nothing back: the app exits.
#[tauri::command]
pub fn restart_app<R: Runtime>(app: AppHandle<R>, relaunch: State<'_, Relaunch>) {
    relaunch.request();
    app.exit(0);
}
