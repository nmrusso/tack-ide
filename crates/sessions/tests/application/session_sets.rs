//! Session sets (TECHNICAL.md §3.5 Session sets): park a project's sessions under a name and
//! bring them back later, each resuming its conversation where it ran.

use std::path::Path;

use projects::WorktreeMode;
use providers::{LaunchMode, ProviderKindView};
use serde_json::json;
use sessions::{
    DeleteSessionSetCommand, ListSessionSetsQuery, RenameSessionSetCommand, RestartSessionCommand,
    RestoreSessionCommand, RestoreSessionSetCommand, SaveSessionForLaterCommand,
    SaveSessionSetCommand, SessionError, SessionEvent, SessionSetEntryRestoreView,
    SessionSetKindView, SessionSetRestoreView, SessionSetView, SessionView,
    UpdateSessionSetCommand,
};

use crate::fakes::{Fixture, ROOT, fixture, output, status_json, terminal};

const LAYOUT: &str = r#"{"grid":"two panes"}"#;

fn save_command(fixture: &Fixture, name: &str, close: bool) -> SaveSessionSetCommand {
    SaveSessionSetCommand {
        project_id: fixture.project.to_string(),
        name: name.to_owned(),
        session_ids: None,
        layout_json: LAYOUT.to_owned(),
        close_sessions: close,
    }
}

impl Fixture {
    fn save_set(&self, name: &str, close: bool) -> Result<SessionSetView, SessionError> {
        self.handlers
            .save_session_set
            .handle(save_command(self, name, close))
    }

    fn save_for_later(&self, session_id: &str) -> Result<SessionSetView, SessionError> {
        self.handlers
            .save_session_for_later
            .handle(SaveSessionForLaterCommand {
                session_id: session_id.to_owned(),
            })
    }

    fn sets(&self) -> Vec<SessionSetView> {
        self.handlers
            .list_session_sets
            .handle(ListSessionSetsQuery {
                project_id: self.project.to_string(),
            })
            .expect("listed")
    }

    fn restore_set(&self, id: &str, forget: bool) -> Result<SessionSetRestoreView, SessionError> {
        self.handlers
            .restore_session_set
            .handle(RestoreSessionSetCommand {
                set_id: id.to_owned(),
                forget,
            })
    }

    fn resume(&self, session_id: &str) -> Result<SessionView, SessionError> {
        self.handlers.restore_session.handle(
            RestoreSessionCommand {
                session_id: session_id.to_owned(),
                cols: 80,
                rows: 24,
            },
            output(),
        )
    }

    fn start_fresh(&self, session_id: &str) -> Result<SessionView, SessionError> {
        self.handlers.restart_session.handle(
            RestartSessionCommand {
                session_id: session_id.to_owned(),
                cols: 80,
                rows: 24,
            },
            output(),
        )
    }

    fn sets_changed(&mut self) -> usize {
        self.drain()
            .into_iter()
            .filter(|event| matches!(event, SessionEvent::SetsChanged(_)))
            .count()
    }
}

/// `(result, session id)` of each restored entry.
fn outcome(entry: &SessionSetEntryRestoreView) -> (&'static str, Option<String>) {
    match entry {
        SessionSetEntryRestoreView::Resume { session_id, .. } => {
            ("resume", Some(session_id.clone()))
        }
        SessionSetEntryRestoreView::Fresh { session_id, .. } => ("fresh", Some(session_id.clone())),
        SessionSetEntryRestoreView::Failed { .. } => ("failed", None),
    }
}

#[test]
fn parking_saves_each_open_session_of_the_project_and_closes_them() {
    let mut fixture = fixture();
    let claude = fixture.create(Some("Fix login"));
    let codex = fixture.create_codex(Some("Refactor"));
    let other_project = fixture.projects.open("/work/other");
    fixture
        .handlers
        .create_session
        .handle(
            crate::fakes::create_command(
                other_project,
                ProviderKindView::Claude,
                Some("Elsewhere"),
            ),
            output(),
        )
        .expect("created elsewhere");
    fixture.drain();

    let set = fixture.save_set("  Billing  ", true).expect("parked");

    assert_eq!(set.name, "Billing");
    assert_eq!(set.project_id, fixture.project.to_string());
    assert_eq!(set.session_count, 2);
    assert_eq!(set.layout_json, LAYOUT);
    assert_eq!(set.created_at, 1_000);
    assert_eq!(set.updated_at, 1_000);
    let entries = serde_json::to_value(&set.entries).expect("json");
    assert_eq!(
        entries,
        json!([
            {
                "layoutSlot": claude.id,
                "name": "Fix login",
                "provider": "claude",
                "launchOptions": claude.launch_options,
                "dangerous": false,
                "cwd": ROOT,
                "worktree": null,
                "conversationId": claude.provider_session_id,
                "sessionId": claude.id,
            },
            {
                "layoutSlot": codex.id,
                "name": "Refactor",
                "provider": "codex",
                "launchOptions": codex.launch_options,
                "dangerous": false,
                "cwd": ROOT,
                "worktree": null,
                "conversationId": null,
                "sessionId": codex.id,
            },
        ])
    );
    let open: Vec<String> = fixture.open_ids();
    assert_eq!(open.len(), 1, "only the other project's session stays open");
    assert!(!open.contains(&claude.id) && !open.contains(&codex.id));
    assert_eq!(
        fixture.terminals.stopped_ids(),
        [terminal(1), terminal(2)],
        "their processes are stopped"
    );
    let events = fixture.drain();
    assert_eq!(
        events
            .iter()
            .filter(|event| matches!(event, SessionEvent::Closed(_)))
            .count(),
        2
    );
    assert!(
        events
            .iter()
            .any(|event| matches!(event, SessionEvent::SetsChanged(changed) if changed.project_id == fixture.project))
    );
}

#[test]
fn saving_without_closing_keeps_the_sessions_running_and_holding_the_set() {
    let fixture = fixture();
    let session = fixture.create(Some("Fix login"));

    let set = fixture.save_set("Billing", false).expect("saved");

    assert_eq!(fixture.open_ids(), std::slice::from_ref(&session.id));
    assert!(fixture.terminals.stopped().is_empty());
    assert_eq!(
        set.entries[0].session_id.as_deref(),
        Some(session.id.as_str())
    );
}

#[test]
fn only_the_sessions_named_are_saved() {
    let fixture = fixture();
    let first = fixture.create(Some("First"));
    let second = fixture.create(Some("Second"));
    let mut command = save_command(&fixture, "Just one", true);
    command.session_ids = Some(vec![second.id.clone()]);

    let set = fixture
        .handlers
        .save_session_set
        .handle(command)
        .expect("saved");

    assert_eq!(set.session_count, 1);
    assert_eq!(set.entries[0].layout_slot, second.id);
    assert_eq!(fixture.open_ids(), [first.id]);
}

#[test]
fn a_set_needs_a_name_and_open_sessions_of_its_project() {
    let fixture = fixture();
    assert_eq!(
        fixture.save_set("Nothing open", true).err(),
        Some(SessionError::EmptySessionSet)
    );
    let session = fixture.create(None);
    assert_eq!(
        fixture.save_set("   ", true).err(),
        Some(SessionError::EmptySessionSetName)
    );
    let elsewhere = fixture.projects.open("/work/other");
    let foreign = fixture
        .handlers
        .create_session
        .handle(
            crate::fakes::create_command(elsewhere, ProviderKindView::Claude, None),
            output(),
        )
        .expect("created");

    let mut twice = save_command(&fixture, "Twice", true);
    twice.session_ids = Some(vec![session.id.clone(), session.id.clone()]);
    let mut of_another = save_command(&fixture, "Foreign", true);
    of_another.session_ids = Some(vec![foreign.id.clone()]);
    let mut unknown = save_command(&fixture, "Unknown", true);
    unknown.session_ids = Some(vec!["0192f0c0-0000-7000-8000-00000000abcd".to_owned()]);

    let save = |command| fixture.handlers.save_session_set.handle(command).err();
    assert_eq!(
        save(twice),
        Some(SessionError::DuplicateSession(session.id))
    );
    assert_eq!(
        save(of_another),
        Some(SessionError::SessionOfAnotherProject {
            session_id: foreign.id,
            project_id: fixture.project.to_string(),
        })
    );
    assert_eq!(
        save(unknown),
        Some(SessionError::SessionNotFound(
            sessions::SessionId::parse("0192f0c0-0000-7000-8000-00000000abcd").expect("uuid")
        ))
    );
    assert_eq!(fixture.open_ids().len(), 2, "nothing was closed");
    assert!(fixture.sets().is_empty(), "nothing was saved");
}

#[test]
fn a_projects_sets_are_listed_most_recently_saved_first() {
    let fixture = fixture();
    fixture.create(Some("A"));
    let older = fixture.save_set("Older", false).expect("saved");
    fixture.advance(60);
    let newer = fixture.save_set("Newer", false).expect("saved");
    let elsewhere = fixture.projects.open("/work/other");

    let names: Vec<String> = fixture.sets().into_iter().map(|set| set.name).collect();
    let others = fixture
        .handlers
        .list_session_sets
        .handle(ListSessionSetsQuery {
            project_id: elsewhere.to_string(),
        })
        .expect("listed");

    assert_eq!(names, [newer.name, older.name]);
    assert!(others.is_empty());
}

#[test]
fn a_set_can_be_renamed_and_deleted() {
    let mut fixture = fixture();
    fixture.create(None);
    let set = fixture.save_set("Billing", true).expect("saved");
    fixture.drain();

    let renamed = fixture
        .handlers
        .rename_session_set
        .handle(RenameSessionSetCommand {
            set_id: set.id.clone(),
            name: "Invoices".to_owned(),
        })
        .expect("renamed");
    assert_eq!(renamed.name, "Invoices");
    assert_eq!(fixture.sets_changed(), 1);

    fixture
        .handlers
        .delete_session_set
        .handle(DeleteSessionSetCommand {
            set_id: set.id.clone(),
        })
        .expect("deleted");
    assert_eq!(fixture.sets_changed(), 1);
    assert!(fixture.sets().is_empty());

    let gone = fixture
        .handlers
        .rename_session_set
        .handle(RenameSessionSetCommand {
            set_id: set.id.clone(),
            name: "Again".to_owned(),
        })
        .err();
    assert_eq!(
        gone,
        Some(SessionError::SessionSetNotFound(
            shared::Id::parse(&set.id).expect("uuid")
        ))
    );
    assert_eq!(
        fixture.restore_set("not-an-id", false).err(),
        Some(SessionError::InvalidId("not-an-id".to_owned()))
    );
}

#[test]
fn restoring_brings_each_entry_back_as_the_session_it_was_resuming_its_conversation() {
    let mut fixture = fixture();
    let claude = fixture.create(Some("Fix login"));
    let codex = fixture.create_codex(Some("Refactor"));
    let set = fixture.save_set("Billing", true).expect("parked");
    fixture.drain();
    fixture.advance(10);

    let restored = fixture.restore_set(&set.id, false).expect("restored");

    assert_eq!(restored.set_id, set.id);
    assert!(!restored.forgotten);
    let outcomes: Vec<(&str, Option<String>)> = restored.entries.iter().map(outcome).collect();
    assert_eq!(
        outcomes
            .iter()
            .map(|(result, _)| *result)
            .collect::<Vec<_>>(),
        ["resume", "fresh"],
        "the Codex session never had its id: it starts fresh"
    );
    let resumed_id = outcomes[0].1.clone().expect("session");
    let fresh_id = outcomes[1].1.clone().expect("session");
    assert_eq!(
        [&resumed_id, &fresh_id],
        [&claude.id, &codex.id],
        "the same sessions: what is kept by session is still theirs"
    );
    let as_json = serde_json::to_value(&restored.entries[0]).expect("json");
    assert_eq!(
        as_json,
        json!({
            "result": "resume",
            "layoutSlot": claude.id,
            "sessionId": resumed_id,
            "cwd": ROOT,
            "cwdMissing": false,
        })
    );
    assert_eq!(restored.entries[1].layout_slot(), codex.id);

    // They are open, nothing runs them yet: the UI launches each with its output channel.
    assert_eq!(fixture.open_ids(), [resumed_id.clone(), fresh_id.clone()]);
    let waiting = fixture.view(&resumed_id);
    assert_eq!(status_json(&waiting), json!({ "state": "interrupted" }));
    assert_eq!(waiting.name.as_deref(), Some("Fix login"));
    assert_eq!(waiting.provider_session_id, claude.provider_session_id);
    assert_eq!(fixture.terminals.started().len(), 2, "nothing launched yet");
    let events = fixture.drain();
    assert_eq!(
        events
            .iter()
            .filter(|event| matches!(event, SessionEvent::Created(_)))
            .count(),
        2
    );
    assert!(
        events
            .iter()
            .any(|event| matches!(event, SessionEvent::SetsChanged(_)))
    );

    let resumed = fixture.resume(&resumed_id).expect("resumed");
    let fresh = fixture.start_fresh(&fresh_id).expect("started fresh");

    let launches = fixture.terminals.started();
    assert_eq!(launches[2].mode, LaunchMode::Resume);
    assert_eq!(
        launches[2].provider_session_id, claude.provider_session_id,
        "the same conversation"
    );
    assert_eq!(launches[2].options, launches[0].options, "with its options");
    assert_eq!(launches[3].mode, LaunchMode::New);
    assert_eq!(status_json(&resumed), json!({ "state": "running" }));
    assert_eq!(status_json(&fresh), json!({ "state": "running" }));

    let kept = fixture.sets();
    assert_eq!(kept.len(), 1, "the set stays");
    let holders: Vec<Option<String>> = kept[0]
        .entries
        .iter()
        .map(|entry| entry.session_id.clone())
        .collect();
    assert_eq!(holders, [Some(resumed_id), Some(fresh_id)]);
    let slots: Vec<String> = kept[0]
        .entries
        .iter()
        .map(|entry| entry.layout_slot.clone())
        .collect();
    assert_eq!(slots, [claude.id, codex.id], "the layout keeps its keys");
}

#[test]
fn a_conversation_that_cannot_be_resumed_starts_fresh_and_the_rest_restore_normally() {
    let fixture = fixture();
    fixture.create(Some("Gone conversation"));
    fixture.create(Some("Fine"));
    let set = fixture.save_set("Billing", true).expect("parked");
    let restored = fixture.restore_set(&set.id, false).expect("restored");
    let ids: Vec<String> = restored
        .entries
        .iter()
        .map(|entry| outcome(entry).1.expect("session"))
        .collect();

    let broken = fixture.resume(&ids[0]).expect("resumed");
    let fine = fixture.resume(&ids[1]).expect("resumed");
    // The CLI could not find the conversation and quit.
    fixture.exit(&broken, &terminal(3), 1);
    let fresh = fixture.start_fresh(&ids[0]).expect("started fresh");

    let launches = fixture.terminals.started();
    assert_eq!(launches[4].mode, LaunchMode::New);
    assert_ne!(
        fresh.provider_session_id, broken.provider_session_id,
        "a new conversation"
    );
    assert_eq!(status_json(&fresh), json!({ "state": "running" }));
    assert_eq!(fixture.view(&fine.id).status, fine.status);
    assert!(matches!(
        fixture.view(&ids[1]).status,
        sessions::SessionStatusView::Running
    ));
}

#[test]
fn a_session_whose_folder_is_gone_comes_back_at_the_project_root_and_says_so() {
    let fixture = fixture();
    fixture
        .worktrees
        .set_mode(fixture.project, WorktreeMode::Create, "wt-{session}");
    let session = fixture.create(Some("In a worktree"));
    let worktree = "/work/app/.claude/worktrees/wt-in-a-worktree";
    // Compared as paths: the folder has the system's separators (`\\` on Windows).
    assert_eq!(Path::new(&session.cwd), Path::new(worktree));
    let set = fixture.save_set("Billing", true).expect("parked");
    assert_eq!(Path::new(&set.entries[0].cwd), Path::new(worktree));
    fixture.projects.remove_folder(worktree);

    let restored = fixture.restore_set(&set.id, false).expect("restored");

    let SessionSetEntryRestoreView::Resume {
        session_id,
        cwd,
        cwd_missing,
        ..
    } = &restored.entries[0]
    else {
        panic!("resumes: {:?}", restored.entries[0]);
    };
    assert!(*cwd_missing);
    assert_eq!(cwd, ROOT);
    assert_eq!(fixture.view(session_id).cwd, ROOT);
}

#[test]
fn restore_and_forget_deletes_the_set() {
    let mut fixture = fixture();
    fixture.create(None);
    let set = fixture.save_set("Billing", true).expect("parked");
    fixture.drain();

    let restored = fixture.restore_set(&set.id, true).expect("restored");

    assert!(restored.forgotten);
    assert_eq!(restored.entries.len(), 1);
    assert!(fixture.sets().is_empty());
    assert_eq!(fixture.sets_changed(), 1);
}

#[test]
fn restoring_appends_after_the_sessions_left_open() {
    let fixture = fixture();
    fixture.create(Some("Parked"));
    let set = fixture.save_set("Billing", true).expect("parked");
    let kept = fixture.create(Some("Kept open"));

    let restored = fixture.restore_set(&set.id, false).expect("restored");

    let new_id = outcome(&restored.entries[0]).1.expect("session");
    assert_eq!(fixture.open_ids(), [kept.id.clone(), new_id.clone()]);
    assert!(fixture.view(&new_id).tab_order > kept.tab_order);
}

#[test]
fn a_set_of_a_closed_project_cannot_be_restored() {
    let fixture = fixture();
    fixture.create(None);
    let set = fixture.save_set("Billing", true).expect("parked");
    fixture.projects.close(fixture.project);

    assert_eq!(
        fixture.restore_set(&set.id, false).err(),
        Some(SessionError::ProjectNotOpen(fixture.project.to_string()))
    );
    assert!(fixture.open_ids().is_empty());
}

#[test]
fn saving_the_current_sessions_into_a_restored_set_replaces_what_it_held() {
    let fixture = fixture();
    fixture.create(Some("Old"));
    let set = fixture.save_set("Billing", true).expect("parked");
    let restored = fixture.restore_set(&set.id, false).expect("restored");
    let back = outcome(&restored.entries[0]).1.expect("session");
    fixture.resume(&back).expect("resumed");
    let added = fixture.create(Some("Added"));
    fixture.advance(30);

    let updated = fixture
        .handlers
        .update_session_set
        .handle(UpdateSessionSetCommand {
            set_id: set.id.clone(),
            session_ids: None,
            layout_json: r#"{"grid":"three"}"#.to_owned(),
            close_sessions: true,
        })
        .expect("updated");

    assert_eq!(updated.id, set.id);
    assert_eq!(updated.name, "Billing");
    assert_eq!(updated.session_count, 2);
    assert_eq!(updated.layout_json, r#"{"grid":"three"}"#);
    assert_eq!(updated.created_at, set.created_at);
    assert_eq!(updated.updated_at, set.updated_at + 30_000);
    let slots: Vec<String> = updated
        .entries
        .iter()
        .map(|entry| entry.layout_slot.clone())
        .collect();
    assert_eq!(slots, [back, added.id]);
    assert!(fixture.open_ids().is_empty(), "parked again");
    assert_eq!(fixture.sets().len(), 1, "no new set");
    assert!(matches!(
        fixture
            .handlers
            .update_session_set
            .handle(UpdateSessionSetCommand {
                set_id: set.id,
                session_ids: None,
                layout_json: "{}".to_owned(),
                close_sessions: true,
            })
            .err(),
        Some(SessionError::EmptySessionSet)
    ));
}

#[test]
fn a_session_awaiting_restore_can_be_parked_too() {
    let fixture = fixture();
    let session = fixture.create(Some("Left by the last run"));
    fixture.quit();

    let set = fixture.save_set("Billing", true).expect("parked");

    assert_eq!(
        set.entries[0].conversation_id, session.provider_session_id,
        "its conversation is kept"
    );
    assert!(fixture.open_ids().is_empty());
}

#[test]
fn restoring_a_set_while_its_session_is_open_brings_a_new_one_beside_it() {
    let fixture = fixture();
    let session = fixture.create(Some("Fix login"));
    let set = fixture.save_set("Billing", false).expect("saved");

    let restored = fixture.restore_set(&set.id, false).expect("restored");

    let added = outcome(&restored.entries[0]).1.expect("session");
    assert_ne!(added, session.id);
    assert_eq!(fixture.open_ids(), [session.id, added]);
}

#[test]
fn saving_a_session_for_later_closes_it_alone_and_lists_it_under_its_name() {
    let mut fixture = fixture();
    let first = fixture.create(Some("First"));
    let later = fixture.create(Some("Spike"));
    let last = fixture.create(Some("Last"));
    fixture.drain();

    let saved = fixture.save_for_later(&later.id).expect("saved");

    assert_eq!(saved.kind, SessionSetKindView::Single);
    assert_eq!(saved.name, "Spike");
    assert_eq!(saved.session_count, 1);
    assert_eq!(
        saved.entries[0].conversation_id, later.provider_session_id,
        "it can be resumed"
    );
    assert_eq!(saved.entries[0].launch_options, later.launch_options);
    assert_eq!(fixture.open_ids(), [first.id, last.id]);
    assert_eq!(fixture.terminals.stopped_ids(), [terminal(2)]);
    assert_eq!(fixture.sets(), [saved]);
    let events = fixture.drain();
    let saved_at = events
        .iter()
        .position(|event| matches!(event, SessionEvent::SetsChanged(_)));
    let closed_at = events
        .iter()
        .position(|event| matches!(event, SessionEvent::Closed(_)));
    assert!(saved_at.is_some() && saved_at < closed_at, "saved first");
}

#[test]
fn a_session_saved_for_later_comes_back_as_itself_beside_the_open_ones() {
    let fixture = fixture();
    let later = fixture.create(Some("Spike"));
    let saved = fixture.save_for_later(&later.id).expect("saved");
    let open = fixture.create(Some("Open"));
    let renamed = fixture
        .handlers
        .rename_session_set
        .handle(RenameSessionSetCommand {
            set_id: saved.id.clone(),
            name: "Spike, again".to_owned(),
        })
        .expect("renamed");
    assert_eq!(renamed.kind, SessionSetKindView::Single);

    let restored = fixture.restore_set(&saved.id, false).expect("restored");

    assert_eq!(
        outcome(&restored.entries[0]),
        ("resume", Some(later.id.clone()))
    );
    assert_eq!(fixture.open_ids(), [open.id, later.id.clone()]);
    let resumed = fixture.resume(&later.id).expect("resumed");
    assert_eq!(resumed.name.as_deref(), Some("Spike, again"));
    assert_eq!(resumed.provider_session_id, later.provider_session_id);
    assert_eq!(resumed.cwd, later.cwd);
    assert_eq!(
        fixture.sets().len(),
        1,
        "it stays listed until the UI knows it is back"
    );
}

#[test]
fn a_session_that_is_closed_or_unknown_is_not_saved_for_later() {
    let fixture = fixture();
    let session = fixture.create(Some("Spike"));
    fixture.save_for_later(&session.id).expect("saved");

    assert_eq!(
        fixture.save_for_later(&session.id).err(),
        Some(SessionError::SessionClosed(session.id))
    );
    assert_eq!(
        fixture.save_for_later("nonsense").err(),
        Some(SessionError::InvalidId("nonsense".to_owned()))
    );
    assert_eq!(fixture.sets().len(), 1, "nothing was saved twice");
}
