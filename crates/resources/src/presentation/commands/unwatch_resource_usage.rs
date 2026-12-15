use tauri::State;

use crate::application::commands::unwatch_resource_usage_command::UnwatchResourceUsageCommand;
use crate::wiring::ResourceHandlers;

/// Stops sampling at `detail` (nobody left watching: no sampling at all).
// Synchronous on purpose: see `watch_resource_usage`.
#[tauri::command]
pub fn unwatch_resource_usage(
    resources: State<'_, ResourceHandlers>,
    command: UnwatchResourceUsageCommand,
) {
    resources.unwatch_resource_usage.handle(command);
}
