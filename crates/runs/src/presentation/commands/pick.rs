use shared::run_blocking;
use tauri::{Runtime, State, Webview};

use crate::application::commands::record_preview_pick_command::RecordPreviewPickCommand;
use crate::domain::services::preview_webview_label;
use crate::wiring::RunHandlers;

/// The `preview` plugin's only command (`plugin:preview|pick`): what a preview's picker script
/// marked. The only call a previewed page may make (its capability allows nothing else, and
/// only from loopback origins). The preview is the calling webview's, never the page's word;
/// the payload is untrusted (`RecordPreviewPick` checks it). Not part of the UI's bindings.
#[tauri::command]
pub async fn pick<R: Runtime>(
    webview: Webview<R>,
    runs: State<'_, RunHandlers>,
    payload: serde_json::Value,
) -> Result<(), String> {
    let Some(preview_id) = preview_webview_label::preview_id(webview.label()) else {
        return Err("not a preview".to_owned());
    };
    let handler = runs.record_preview_pick.clone();
    run_blocking(move || {
        handler.handle(RecordPreviewPickCommand {
            preview_id,
            payload,
        })
    })
    .await
    .map_err(|error| {
        tracing::debug!(%error, "a preview's pick was refused");
        shared::error_chain(&error)
    })
}
