use tauri::State;
use tauri::ipc::Channel;

use crate::commands::update_command_error::UpdateCommandError;
use crate::updater::{AppUpdates, UpdateDownloadProgress};

/// Downloads the update the user confirmed, verifies its signature and installs it; the new
/// version runs on the next start (open sessions come back through the restore flow). The
/// download is reported on `on_progress`. Rejects with `disabled` when in-app updates are off,
/// `noUpdate` when there is nothing newer and `busy` while another install runs.
#[tauri::command]
pub async fn install_update(
    updates: State<'_, AppUpdates>,
    on_progress: Channel<UpdateDownloadProgress>,
) -> Result<(), UpdateCommandError> {
    updates
        .install(|progress| {
            if let Err(error) = on_progress.send(progress) {
                tracing::debug!(%error, "update progress not delivered");
            }
        })
        .await?;
    Ok(())
}
