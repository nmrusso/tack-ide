use std::sync::Arc;

use shared::{OutputFlows, ReportCommandFailure};
use tauri::State;
use tauri::ipc::Channel;

use crate::application::commands::connect_language_server_command::ConnectLanguageServerCommand;
use crate::presentation::commands::language_command_error::LanguageCommandError;
use crate::presentation::gateways::channel_language_client::ChannelLanguageClient;
use crate::presentation::gateways::language_server_output::LanguageServerOutput;
use crate::wiring::LanguageHandlers;

/// Connects `onMessage` to a running language server: its JSON-RPC messages, then its exit,
/// arrive there (a channel connected before gets nothing more). What the page took is said with
/// `acknowledge_output`.
#[tauri::command]
pub fn connect_language_server(
    language: State<'_, LanguageHandlers>,
    flows: State<'_, OutputFlows>,
    command: ConnectLanguageServerCommand,
    on_message: Channel<LanguageServerOutput>,
) -> Result<(), LanguageCommandError> {
    let client = Arc::new(ChannelLanguageClient::new(on_message, &flows));
    language
        .connect_language_server
        .handle(command, client)
        .report_failure()
}
