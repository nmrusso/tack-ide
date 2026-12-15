use tauri::State;

use crate::commands::update_command_error::UpdateCommandError;
use crate::updater::{AppUpdates, UpdateAvailable};

/// Asks the release endpoint for a newer signed version: `null` when the app is up to date or
/// in-app updates are off (a `.deb`, or a build without the updater key). The release found is
/// the one `install_update` installs.
#[tauri::command]
pub async fn check_for_update(
    updates: State<'_, AppUpdates>,
) -> Result<Option<UpdateAvailable>, UpdateCommandError> {
    Ok(updates.check().await?)
}
