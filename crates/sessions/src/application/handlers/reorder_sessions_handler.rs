use std::collections::HashSet;

use crate::application::commands::reorder_sessions_command::ReorderSessionsCommand;
use crate::application::mappers::session_view::SessionView;
use crate::application::services::session_changes::SessionChanges;
use crate::application::validations::ids::session_id;
use crate::domain::types::session_error::SessionError;

/// Reorders open sessions' tabs: the listed sessions take, in the order given, the positions
/// they held between them; the others stay where they were. Tab orders are then renumbered
/// 0, 1, 2… Returns every open session in its new order.
#[derive(Clone)]
pub struct ReorderSessionsHandler {
    changes: SessionChanges,
}

impl ReorderSessionsHandler {
    pub(crate) fn new(changes: SessionChanges) -> Self {
        Self { changes }
    }

    pub fn handle(
        &self,
        command: ReorderSessionsCommand,
    ) -> Result<Vec<SessionView>, SessionError> {
        let mut listed = Vec::with_capacity(command.session_ids.len());
        let mut seen = HashSet::new();
        for raw in &command.session_ids {
            let id = session_id(raw)?;
            if !seen.insert(id) {
                return Err(SessionError::DuplicateSession(raw.clone()));
            }
            listed.push(id);
        }

        let _changing = self.changes.lock();
        let mut open = self.changes.open_sessions();
        for id in &listed {
            if !open.iter().any(|session| session.id() == *id) {
                let session = self.changes.find(*id)?;
                return Err(SessionError::SessionClosed(session.id().to_string()));
            }
        }
        let slots: Vec<usize> = open
            .iter()
            .enumerate()
            .filter(|(_, session)| seen.contains(&session.id()))
            .map(|(slot, _)| slot)
            .collect();
        let mut reordered = open.clone();
        for (slot, id) in slots.into_iter().zip(&listed) {
            if let Some(session) = open.iter().find(|session| session.id() == *id) {
                reordered[slot] = session.clone();
            }
        }
        open = reordered;
        for (position, session) in open.iter_mut().enumerate() {
            let position = u32::try_from(position).unwrap_or(u32::MAX);
            if session.tab_order() != position {
                session.move_to(position);
                self.changes.save(session.clone())?;
            }
        }
        Ok(open.iter().map(SessionView::from).collect())
    }
}
