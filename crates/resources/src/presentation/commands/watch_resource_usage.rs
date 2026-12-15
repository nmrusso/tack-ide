use shared::ReportCommandFailure;
use tauri::State;

use crate::application::commands::watch_resource_usage_command::WatchResourceUsageCommand;
use crate::presentation::commands::resources_command_error::ResourcesCommandError;
use crate::wiring::ResourceHandlers;

/// Samples at `detail` every `intervalMs` from now on (the first at once), as
/// `resource-usage-changed`.
// Synchronous on purpose: watch and unwatch reach the backend in the order the UI sent them (a
// popover opened and closed quickly, React's StrictMode remounts). It only records the watch.
#[tauri::command]
pub fn watch_resource_usage(
    resources: State<'_, ResourceHandlers>,
    command: WatchResourceUsageCommand,
) -> Result<(), ResourcesCommandError> {
    resources
        .watch_resource_usage
        .handle(command)
        .report_failure()
}
