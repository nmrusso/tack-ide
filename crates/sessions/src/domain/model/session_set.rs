use projects::ProjectId;
use shared::{Id, Timestamp};

use crate::domain::events::session_sets_changed::SessionSetsChanged;
use crate::domain::model::session::Session;
use crate::domain::model::session_name::SessionName;
use crate::domain::model::session_set_entry::SessionSetEntry;
use crate::domain::model::session_set_name::SessionSetName;
use crate::domain::types::session_error::SessionError;
use crate::domain::types::session_set_kind::SessionSetKind;
use crate::domain::types::session_set_snapshot::SessionSetSnapshot;
use shared::SessionId;

pub type SessionSetId = Id<SessionSet>;

/// The layout of a set with no panes to arrange: JSON's `null`, for the UI.
const NO_LAYOUT: &str = "null";

/// A project's sessions put away under a name (TECHNICAL.md §3.5 Session sets): one entry per
/// session, in tab order, and the UI's pane arrangement, to bring them all back later. One session
/// saved for later is a set too, of kind `Single`.
///
/// Rules:
/// - A set holds at least one session; every one open and of the set's project.
/// - Saving it again (update) replaces its entries and layout; renaming to the same name
///   changes nothing.
/// - Restoring it points each entry at the session that now holds it.
/// - A single one holds one session and goes by its name: renaming it renames the session it brings
///   back. Saved again with other sessions it is a group.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SessionSet {
    id: SessionSetId,
    project_id: ProjectId,
    kind: SessionSetKind,
    name: SessionSetName,
    entries: Vec<SessionSetEntry>,
    layout: String,
    created_at: Timestamp,
    updated_at: Timestamp,
}

impl SessionSet {
    /// A new set `name` of `sessions` (open, of `project_id`) arranged as `layout`. Refused
    /// when there is none, one is closed or one belongs to another project.
    pub(crate) fn save(
        project_id: ProjectId,
        name: SessionSetName,
        sessions: &[Session],
        layout: String,
        at: Timestamp,
    ) -> Result<(Self, SessionSetsChanged), SessionError> {
        let set = Self {
            id: SessionSetId::new(),
            project_id,
            kind: SessionSetKind::Group,
            name,
            entries: entries_of(project_id, sessions)?,
            layout,
            created_at: at,
            updated_at: at,
        };
        Ok((set, SessionSetsChanged { project_id }))
    }

    /// `session` (open) saved for later, under its own name. Refused when it is closed, or has no
    /// name.
    pub(crate) fn save_for_later(
        session: &Session,
        at: Timestamp,
    ) -> Result<(Self, SessionSetsChanged), SessionError> {
        let name = session.name().ok_or(SessionError::EmptySessionSetName)?;
        let (mut set, changed) = Self::save(
            session.project_id(),
            SessionSetName::from(name),
            std::slice::from_ref(session),
            NO_LAYOUT.to_owned(),
            at,
        )?;
        set.kind = SessionSetKind::Single;
        Ok((set, changed))
    }

    /// A set as it was saved.
    pub(crate) fn from_saved(snapshot: SessionSetSnapshot) -> Self {
        Self {
            id: snapshot.id,
            project_id: snapshot.project_id,
            kind: snapshot.kind,
            name: snapshot.name,
            entries: snapshot.entries,
            layout: snapshot.layout,
            created_at: snapshot.created_at,
            updated_at: snapshot.updated_at,
        }
    }

    pub fn id(&self) -> SessionSetId {
        self.id
    }

    pub fn project_id(&self) -> ProjectId {
        self.project_id
    }

    pub fn kind(&self) -> SessionSetKind {
        self.kind
    }

    /// One session saved for later.
    pub fn is_single(&self) -> bool {
        self.kind == SessionSetKind::Single
    }

    pub fn name(&self) -> &SessionSetName {
        &self.name
    }

    pub fn entries(&self) -> &[SessionSetEntry] {
        &self.entries
    }

    /// The UI's pane arrangement (opaque JSON).
    pub fn layout(&self) -> &str {
        &self.layout
    }

    pub fn created_at(&self) -> Timestamp {
        self.created_at
    }

    /// When its sessions were last saved into it.
    pub fn updated_at(&self) -> Timestamp {
        self.updated_at
    }

    /// Restoring it brings session `session_id` back.
    pub fn holds(&self, session_id: SessionId) -> bool {
        self.entries
            .iter()
            .any(|entry| entry.session_id == Some(session_id))
    }

    pub fn belongs_to(&self, project_id: ProjectId) -> bool {
        self.project_id == project_id
    }

    /// Gives it a new name (a single one's session too); `None` when it already had that name.
    pub(crate) fn rename(&mut self, name: SessionSetName) -> Option<SessionSetsChanged> {
        if self.name == name {
            return None;
        }
        if self.is_single() {
            let session_name = SessionName::new(name.as_str()).ok();
            for entry in &mut self.entries {
                entry.name.clone_from(&session_name);
            }
        }
        self.name = name;
        Some(self.changed())
    }

    /// Saves `sessions` (open, of its project) arranged as `layout` into it, in place of what it
    /// held: a group, even if it was a single one. Refused (nothing changed) like `save`.
    pub(crate) fn replace_sessions(
        &mut self,
        sessions: &[Session],
        layout: String,
        at: Timestamp,
    ) -> Result<SessionSetsChanged, SessionError> {
        self.entries = entries_of(self.project_id, sessions)?;
        self.kind = SessionSetKind::Group;
        self.layout = layout;
        self.updated_at = at;
        Ok(self.changed())
    }

    /// It was restored: entry `i` is held by `holders[i]` now. One whose session could not be
    /// brought back (`None`) keeps the session it came from, to be it when it is.
    pub(crate) fn restored_as(&mut self, holders: &[Option<SessionId>]) -> SessionSetsChanged {
        for (entry, holder) in self.entries.iter_mut().zip(holders) {
            if holder.is_some() {
                entry.session_id = *holder;
            }
        }
        self.changed()
    }

    /// It is being deleted.
    pub(crate) fn delete(&self) -> SessionSetsChanged {
        self.changed()
    }

    fn changed(&self) -> SessionSetsChanged {
        SessionSetsChanged {
            project_id: self.project_id,
        }
    }
}

/// The entries of `sessions`, in tab order; refused when there is none, one is closed or one
/// belongs to another project than `project_id`.
fn entries_of(
    project_id: ProjectId,
    sessions: &[Session],
) -> Result<Vec<SessionSetEntry>, SessionError> {
    if sessions.is_empty() {
        return Err(SessionError::EmptySessionSet);
    }
    if let Some(closed) = sessions.iter().find(|session| session.is_closed()) {
        return Err(SessionError::SessionClosed(closed.id().to_string()));
    }
    if let Some(other) = sessions
        .iter()
        .find(|session| !session.belongs_to(project_id))
    {
        return Err(SessionError::SessionOfAnotherProject {
            session_id: other.id().to_string(),
            project_id: project_id.to_string(),
        });
    }
    let mut ordered: Vec<&Session> = sessions.iter().collect();
    ordered.sort_by_key(|session| (session.tab_order(), session.created_at(), session.id()));
    Ok(ordered.into_iter().map(SessionSetEntry::of).collect())
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use providers::{LaunchOptions, ProviderKind};

    use super::*;
    use crate::domain::model::session_name::SessionName;

    const AT: Timestamp = Timestamp::from_millis(1_000);
    const LATER: Timestamp = Timestamp::from_millis(5_000);

    fn session(project: ProjectId, name: &str, tab_order: u32) -> Session {
        Session::create(
            project,
            ProviderKind::Claude,
            PathBuf::from("/work/app"),
            SessionName::new(name).expect("name"),
            LaunchOptions::default_for(ProviderKind::Claude),
            tab_order,
            AT,
        )
        .expect("session")
        .0
    }

    fn name(raw: &str) -> SessionSetName {
        SessionSetName::new(raw).expect("name")
    }

    #[test]
    fn a_set_keeps_its_sessions_in_tab_order_with_what_brings_each_back() {
        let project = ProjectId::new();
        let second = session(project, "Second", 1);
        let first = session(project, "First", 0);

        let (set, changed) = SessionSet::save(
            project,
            name("Billing"),
            &[second, first.clone()],
            "{}".to_owned(),
            AT,
        )
        .expect("saved");

        assert_eq!(
            changed,
            SessionSetsChanged {
                project_id: project
            }
        );
        let names: Vec<&str> = set
            .entries()
            .iter()
            .map(|entry| entry.name.as_ref().expect("named").as_str())
            .collect();
        assert_eq!(names, ["First", "Second"]);
        let entry = &set.entries()[0];
        assert_eq!(entry.layout_slot, first.id().to_string());
        assert_eq!(entry.session_id, Some(first.id()));
        assert_eq!(entry.conversation_id.as_ref(), first.provider_session_id());
        assert_eq!(entry.cwd, PathBuf::from("/work/app"));
        assert!(entry.resumes_conversation());
        assert_eq!((set.created_at(), set.updated_at()), (AT, AT));
    }

    #[test]
    fn a_set_needs_a_session() {
        let saved = SessionSet::save(ProjectId::new(), name("Empty"), &[], "{}".to_owned(), AT);
        assert_eq!(saved.err(), Some(SessionError::EmptySessionSet));
    }

    #[test]
    fn a_closed_session_or_one_of_another_project_is_refused() {
        let project = ProjectId::new();
        let mut closed = session(project, "Closed", 0);
        closed.close(AT);
        let other = session(ProjectId::new(), "Other", 1);

        let with_closed = SessionSet::save(
            project,
            name("A"),
            std::slice::from_ref(&closed),
            "{}".to_owned(),
            AT,
        );
        let with_other = SessionSet::save(
            project,
            name("B"),
            std::slice::from_ref(&other),
            "{}".to_owned(),
            AT,
        );

        assert_eq!(
            with_closed.err(),
            Some(SessionError::SessionClosed(closed.id().to_string()))
        );
        assert_eq!(
            with_other.err(),
            Some(SessionError::SessionOfAnotherProject {
                session_id: other.id().to_string(),
                project_id: project.to_string(),
            })
        );
    }

    #[test]
    fn saving_again_replaces_the_entries_and_layout() {
        let project = ProjectId::new();
        let (mut set, _) = SessionSet::save(
            project,
            name("Billing"),
            &[session(project, "Old", 0)],
            "{\"old\":true}".to_owned(),
            AT,
        )
        .expect("saved");
        let fresh = session(project, "New", 3);

        let changed = set
            .replace_sessions(
                std::slice::from_ref(&fresh),
                "{\"new\":true}".to_owned(),
                LATER,
            )
            .expect("updated");

        assert_eq!(
            changed,
            SessionSetsChanged {
                project_id: project
            }
        );
        assert_eq!(set.entries().len(), 1);
        assert_eq!(set.entries()[0].session_id, Some(fresh.id()));
        assert_eq!(set.layout(), "{\"new\":true}");
        assert_eq!((set.created_at(), set.updated_at()), (AT, LATER));
        assert_eq!(
            set.replace_sessions(&[], "{}".to_owned(), LATER).err(),
            Some(SessionError::EmptySessionSet)
        );
        assert_eq!(set.entries()[0].session_id, Some(fresh.id()), "unchanged");
    }

    #[test]
    fn renaming_to_the_same_name_changes_nothing() {
        let project = ProjectId::new();
        let (mut set, _) = SessionSet::save(
            project,
            name("Billing"),
            &[session(project, "A", 0)],
            "{}".to_owned(),
            AT,
        )
        .expect("saved");

        assert_eq!(set.rename(name("Billing")), None);
        assert_eq!(
            set.rename(name("Invoices")),
            Some(SessionSetsChanged {
                project_id: project
            })
        );
        assert_eq!(set.name().as_str(), "Invoices");
    }

    #[test]
    fn a_session_saved_for_later_is_a_single_one_under_its_own_name() {
        let session = session(ProjectId::new(), "Spike", 4);

        let (mut set, changed) = SessionSet::save_for_later(&session, AT).expect("saved");

        assert_eq!(changed.project_id, session.project_id());
        assert!(set.is_single());
        assert_eq!(set.name().as_str(), "Spike");
        assert_eq!(set.entries().len(), 1);
        assert_eq!(set.entries()[0].session_id, Some(session.id()));
        assert_eq!(set.layout(), "null", "no panes to arrange");

        set.rename(name("Spike, later"));
        let entry_name = set.entries()[0].name.as_ref().expect("named");
        assert_eq!(
            entry_name.as_str(),
            "Spike, later",
            "it comes back under the name it has in the list"
        );
    }

    #[test]
    fn a_closed_session_cannot_be_saved_for_later() {
        let mut closed = session(ProjectId::new(), "Closed", 0);
        closed.close(AT);

        assert_eq!(
            SessionSet::save_for_later(&closed, AT).err(),
            Some(SessionError::SessionClosed(closed.id().to_string()))
        );
    }

    #[test]
    fn a_set_of_one_session_is_a_group_and_renaming_it_leaves_its_session_alone() {
        let project = ProjectId::new();
        let (mut set, _) = SessionSet::save(
            project,
            name("Billing"),
            &[session(project, "A", 0)],
            "{}".to_owned(),
            AT,
        )
        .expect("saved");

        set.rename(name("Invoices"));

        assert!(!set.is_single());
        let entry_name = set.entries()[0].name.as_ref().expect("named");
        assert_eq!(entry_name.as_str(), "A");
    }

    #[test]
    fn saving_sessions_into_a_single_one_makes_it_a_group() {
        let project = ProjectId::new();
        let (mut set, _) =
            SessionSet::save_for_later(&session(project, "A", 0), AT).expect("saved");

        set.replace_sessions(
            &[session(project, "A", 0), session(project, "B", 1)],
            "{}".to_owned(),
            LATER,
        )
        .expect("updated");

        assert!(!set.is_single());
    }

    #[test]
    fn a_restore_points_each_entry_at_its_new_session() {
        let project = ProjectId::new();
        let (mut set, _) = SessionSet::save(
            project,
            name("Billing"),
            &[session(project, "A", 0), session(project, "B", 1)],
            "{}".to_owned(),
            AT,
        )
        .expect("saved");
        let slots: Vec<String> = set
            .entries()
            .iter()
            .map(|e| e.layout_slot.clone())
            .collect();
        let new = SessionId::new();

        let before = set.entries()[1].session_id;
        set.restored_as(&[Some(new), None]);

        assert_eq!(set.entries()[0].session_id, Some(new));
        assert_eq!(
            set.entries()[1].session_id,
            before,
            "not brought back: still the session it was"
        );
        let after: Vec<String> = set
            .entries()
            .iter()
            .map(|e| e.layout_slot.clone())
            .collect();
        assert_eq!(after, slots, "the layout keeps naming the saved slots");
    }
}
