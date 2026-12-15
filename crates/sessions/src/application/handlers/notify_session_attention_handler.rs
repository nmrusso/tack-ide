use std::sync::Arc;

use crate::application::commands::notify_session_attention_command::{
    AskingSubagent, NotifySessionAttentionCommand,
};
use crate::application::ports::attention_notifier::AttentionNotifier;
use crate::application::services::attention_preferences::AttentionPreferences;
use crate::application::services::session_changes::SessionChanges;
use crate::domain::types::attention_notice::AttentionNotice;
use crate::domain::types::attention_reason::AttentionReason;
use crate::domain::types::session_error::SessionError;

/// Shows an OS notification for a session that asks for attention: titled with its name (its
/// provider's when it has none), with the body for the reason in the user's language. Nothing
/// for the session the user is looking at (the active one, while the app's window has the
/// focus), for a closed one, or before the UI set the texts. A subagent's request names the
/// subagent too, and is said once: the CLI's later word about the prompt it shows
/// (`AttentionReason::Prompted`) adds nothing.
#[derive(Clone)]
pub struct NotifySessionAttentionHandler {
    changes: SessionChanges,
    preferences: Arc<AttentionPreferences>,
    notifier: Arc<dyn AttentionNotifier>,
}

impl NotifySessionAttentionHandler {
    pub(crate) fn new(
        changes: SessionChanges,
        preferences: Arc<AttentionPreferences>,
        notifier: Arc<dyn AttentionNotifier>,
    ) -> Self {
        Self {
            changes,
            preferences,
            notifier,
        }
    }

    pub fn handle(&self, command: NotifySessionAttentionCommand) -> Result<(), SessionError> {
        let id = command.session_id;
        if self.preferences.is_looked_at(id) {
            return Ok(());
        }
        let now = self.changes.now();
        if command.reason == AttentionReason::Prompted
            && self.preferences.is_notified_prompt(id, now)
        {
            return Ok(());
        }
        let session = self.changes.find(id)?;
        if session.is_closed() {
            return Ok(());
        }
        let Some(texts) = self.preferences.texts() else {
            tracing::debug!(session_id = %id, "no notification: the UI has not set its texts");
            return Ok(());
        };
        let name = match session.name() {
            Some(name) => name.as_str().to_owned(),
            None => provider_name(session.provider()).to_owned(),
        };
        let title = match &command.subagent {
            Some(AskingSubagent { label: Some(label) }) => format!("{label} · {name}"),
            Some(AskingSubagent { label: None }) | None => name,
        };
        if command.subagent.is_some() {
            self.preferences.subagent_notified(id, now);
        }
        self.notifier.notify(AttentionNotice {
            session_id: id.to_string(),
            title,
            body: texts.body(command.reason).to_owned(),
        });
        Ok(())
    }
}

/// The provider's product name (not translated).
fn provider_name(provider: providers::ProviderKind) -> &'static str {
    match provider {
        providers::ProviderKind::Claude => "Claude",
        providers::ProviderKind::Codex => "Codex",
    }
}
