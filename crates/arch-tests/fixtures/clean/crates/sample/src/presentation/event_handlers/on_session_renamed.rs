use crate::application::commands::rename_session_command::RenameSessionCommand;
use crate::domain::events::SessionRenamed;
use crate::wiring::Handlers;

pub async fn on_session_renamed(handlers: &Handlers, event: SessionRenamed) {
    let _ = handlers.rename_session.handle(RenameSessionCommand { name: event.name }).await;
}
