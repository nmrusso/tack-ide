use tauri::{Runtime, Window};

use crate::window_theme::WindowTheme;

/// The app shows dark or light from now on: the calling window takes that background (what shows
/// behind the page, while it is resized), and the next start opens in it. The page colors itself.
/// A failure is only logged: the theme the page shows does not depend on it.
// Synchronous on purpose: one word written, and only when it changed.
#[tauri::command]
pub fn set_window_theme<R: Runtime>(window: Window<R>, theme: WindowTheme) {
    if let Err(error) = window.set_background_color(Some(theme.background())) {
        tracing::warn!(%error, "the window keeps its background");
    }
    let saved = dirs::data_dir().map_or(Ok(()), |data_dir| theme.save_in(&data_dir));
    if let Err(error) = saved {
        tracing::warn!(%error, "the next start may open in another theme's color");
    }
}
