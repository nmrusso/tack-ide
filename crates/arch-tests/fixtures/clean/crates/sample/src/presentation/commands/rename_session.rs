use crate::application::commands::rename_session_command::RenameSessionCommand;
use crate::wiring::Handlers;

#[tauri::command]
pub async fn rename_session(handlers: tauri::State<'_, Handlers>, name: String) -> Result<(), String> {
    handlers.rename_session.handle(RenameSessionCommand { name }).await
}
