use shared::ReportCommandFailure;
use tauri::State;

use crate::application::commands::restore_session_set_command::RestoreSessionSetCommand;
use crate::application::mappers::session_set_restore_view::SessionSetRestoreView;
use crate::presentation::commands::session_command_error::SessionCommandError;
use crate::wiring::SessionHandlers;

/// Brings a session set back: one new session per entry, open and awaiting its launch, after the
/// project's open sessions (which are not touched). Per entry: `resume` → call `restoreSession`,
/// `fresh` → call `restartSession` (no conversation to resume), `failed`. `cwdMissing`: its
/// folder is gone, it comes back at the project's root. With `forget` the set is deleted.
/// Announced as `session-sets-changed` (and each new session as `session-changed` `created`).
#[tauri::command]
pub async fn restore_session_set(
    sessions: State<'_, SessionHandlers>,
    command: RestoreSessionSetCommand,
) -> Result<SessionSetRestoreView, SessionCommandError> {
    let handler = sessions.restore_session_set.clone();
    // It asks the filesystem and writes the database: off the async workers.
    shared::run_blocking(move || Ok::<_, SessionCommandError>(handler.handle(command)?))
        .await
        .report_failure()
}
