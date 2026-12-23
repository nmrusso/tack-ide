use tauri::{AppHandle, Runtime, Url};

use crate::preview_host::open_in_browser;

/// Opens an `http` or `https` address in the user's browser; `false` when it is anything else or
/// the browser could not be asked to (logged). The app's own command rather than the opener
/// plugin's: in an AppImage that one starts the browser with the AppImage's libraries.
#[tauri::command]
pub async fn open_web_page<R: Runtime>(app: AppHandle<R>, url: String) -> bool {
    let Ok(url) = Url::parse(&url) else {
        tracing::warn!("a link that is no address was not opened");
        return false;
    };
    open_in_browser(&app, &url)
}
