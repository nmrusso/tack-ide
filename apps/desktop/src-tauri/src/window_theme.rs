//! The color of a window before its page paints: the app's own background, dark or light as it was
//! last shown, so the app opens with no flash of the other one.
//!
//! The theme is a preference of the UI, in the webview's local storage, which nothing can read
//! before the window exists. The UI tells the app what it shows (`set_window_theme`), and a small
//! file in the app's data folder keeps it for the next start. On the System theme that is a guess:
//! right unless the system changed while the app was closed. Only the background follows: the
//! window's own theme (title bar) stays the system's, since setting it would change what the pages
//! are told of the system, the previews' included (`prefers-color-scheme`).

use std::path::Path;

use serde::Deserialize;
use storage::app_data_dir_in;
use tauri::Config;
use tauri::utils::config::Color;

const FILE_NAME: &str = "window-theme";

/// `--background` of `index.css`, dark and light.
const DARK: Color = Color(0x0a, 0x0a, 0x0a, 0xff);
const LIGHT: Color = Color(0xff, 0xff, 0xff, 0xff);

/// What the app shows: the theme chosen in Settings → Appearance, or the system's on System.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub enum WindowTheme {
    /// Until another is chosen.
    #[default]
    Dark,
    Light,
}

impl WindowTheme {
    const ALL: [Self; 2] = [Self::Dark, Self::Light];

    /// What a window shows before its page does.
    pub const fn background(self) -> Color {
        match self {
            Self::Dark => DARK,
            Self::Light => LIGHT,
        }
    }

    const fn name(self) -> &'static str {
        match self {
            Self::Dark => "dark",
            Self::Light => "light",
        }
    }

    /// What the last run saved under `data_dir`; the default when nothing readable is there.
    pub fn saved_in(data_dir: &Path) -> Self {
        let saved = std::fs::read_to_string(app_data_dir_in(data_dir).join(FILE_NAME));
        let saved = saved.unwrap_or_default();
        Self::ALL
            .into_iter()
            .find(|theme| theme.name() == saved.trim())
            .unwrap_or_default()
    }

    /// Keeps it for the next start (nothing is written when it is already there).
    ///
    /// # Errors
    ///
    /// The file cannot be written.
    pub fn save_in(self, data_dir: &Path) -> std::io::Result<()> {
        if self == Self::saved_in(data_dir) {
            return Ok(());
        }
        std::fs::write(app_data_dir_in(data_dir).join(FILE_NAME), self.name())
    }
}

/// Gives the windows about to be made (`tauri.conf.json`) the background of the theme saved under
/// the user's data folder.
pub fn color_windows(config: &mut Config) {
    let theme = dirs::data_dir()
        .map(|data_dir| WindowTheme::saved_in(&data_dir))
        .unwrap_or_default();
    for window in &mut config.app.windows {
        window.background_color = Some(theme.background());
    }
}
