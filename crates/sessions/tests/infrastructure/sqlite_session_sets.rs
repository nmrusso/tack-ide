//! `SqliteSessionSetRepository` through `wiring` on a temporary database: session sets outlive
//! the app's runs (TECHNICAL.md §3.5 Session sets, §6 `session_sets`). Terminals are fakes;
//! projects are the real module on the same database.

use projects::ProjectId;
use serde_json::json;
use sessions::{
    CloseSessionCommand, DeleteSessionSetCommand, IsSessionGoneQuery, ListSessionSetsQuery,
    RenameSessionSetCommand, RestoreSessionSetCommand, SaveSessionForLaterCommand,
    SaveSessionSetCommand, SessionActivity, SessionError, SessionId, SessionSetEntryRestoreView,
    SessionSetKindView, SessionSetView,
};
use storage::{Database, block_on_storage};
use test_support::{close_database, open_migrated_database, reopen_newer_than_app};

use crate::sqlite_sessions::{Fixture, Run, report};

const LAYOUT: &str = r#"{"panes":["a","b"]}"#;

impl Run {
    fn park(&self, project_id: &str, name: &str) -> Result<SessionSetView, SessionError> {
        self.sessions
            .save_session_set
            .handle(SaveSessionSetCommand {
                project_id: project_id.to_owned(),
                name: name.to_owned(),
                session_ids: None,
                layout_json: LAYOUT.to_owned(),
                close_sessions: true,
            })
    }

    fn save_for_later(&self, session_id: &str) -> Result<SessionSetView, SessionError> {
        self.sessions
            .save_session_for_later
            .handle(SaveSessionForLaterCommand {
                session_id: session_id.to_owned(),
            })
    }

    fn sets(&self, project_id: &str) -> Vec<SessionSetView> {
        self.sessions
            .list_session_sets
            .handle(ListSessionSetsQuery {
                project_id: project_id.to_owned(),
            })
            .expect("listed")
    }
}

fn insert_set(database: &Database, id: &str, project_id: &str, entries: &str) {
    let pool = database.pool().clone();
    let (id, project_id, entries) = (id.to_owned(), project_id.to_owned(), entries.to_owned());
    block_on_storage(async move {
        sqlx::query(
            "INSERT INTO session_sets (id, project_id, name, entries, layout, created_at, updated_at)
             VALUES (?, ?, 'Raw', ?, '{}', 1, 1)",
        )
        .bind(id)
        .bind(project_id)
        .bind(entries)
        .execute(&pool)
        .await
    })
    .expect("row inserted");
}

fn execute(database: &Database, sql: &'static str) {
    let pool = database.pool().clone();
    block_on_storage(async move { sqlx::query(sql).execute(&pool).await }).expect("executed");
}

#[test]
fn a_session_saved_for_later_survives_a_restart_and_comes_back_as_itself() {
    let fixture = Fixture::new();
    let database = open_migrated_database(fixture.data_dir());
    let run = Run::start(&database, 1_000);
    let project_id = run.open_project(fixture.root.path());
    let open = run.create(&project_id, "Open").expect("created");
    let later = run.create(&project_id, "Spike").expect("created");
    let saved = run.save_for_later(&later.id).expect("saved");
    drop(run);
    close_database(database);

    let database = open_migrated_database(fixture.data_dir());
    let run = Run::start(&database, 90_000);
    assert_eq!(run.sets(&project_id), std::slice::from_ref(&saved));
    assert_eq!(saved.kind, SessionSetKindView::Single);

    run.sessions
        .restore_session_set
        .handle(RestoreSessionSetCommand {
            set_id: saved.id,
            forget: true,
        })
        .expect("restored");

    let ids: Vec<String> = run.open_sessions().into_iter().map(|s| s.id).collect();
    assert_eq!(ids, [open.id, later.id.clone()]);
    drop(run);
    close_database(database);

    let database = open_migrated_database(fixture.data_dir());
    let run = Run::start(&database, 200_000);
    let back = run
        .open_sessions()
        .into_iter()
        .find(|session| session.id == later.id)
        .expect("its own row is open again");
    assert_eq!(back.provider_session_id, later.provider_session_id);
    assert!(run.sets(&project_id).is_empty());
}

#[test]
fn a_session_that_cannot_be_saved_for_later_is_not_closed() {
    let fixture = Fixture::new();
    let database = open_migrated_database(fixture.data_dir());
    let run = Run::start(&database, 1_000);
    let project_id = run.open_project(fixture.root.path());
    let session = run.create(&project_id, "Spike").expect("created");
    execute(
        &database,
        "CREATE TRIGGER full BEFORE INSERT ON session_sets BEGIN SELECT RAISE(ABORT, 'full'); END",
    );

    let refused = run.save_for_later(&session.id);

    assert!(matches!(refused, Err(SessionError::Storage(_))));
    assert_eq!(run.open_sessions().len(), 1);
    assert!(run.sets(&project_id).is_empty());
}

#[test]
fn a_session_that_cannot_be_closed_is_not_left_listed_as_saved_for_later() {
    let fixture = Fixture::new();
    let database = open_migrated_database(fixture.data_dir());
    let run = Run::start(&database, 1_000);
    let project_id = run.open_project(fixture.root.path());
    let session = run.create(&project_id, "Spike").expect("created");
    execute(
        &database,
        "CREATE TRIGGER full BEFORE UPDATE ON sessions WHEN NEW.closed_at IS NOT NULL
         BEGIN SELECT RAISE(ABORT, 'full'); END",
    );

    let refused = run.save_for_later(&session.id);

    assert!(matches!(refused, Err(SessionError::Storage(_))));
    assert_eq!(run.open_sessions().len(), 1);
    assert!(run.sets(&project_id).is_empty());
}

#[test]
fn a_saved_session_keeps_whether_its_conversation_was_seen() {
    let fixture = Fixture::new();
    let database = open_migrated_database(fixture.data_dir());
    let run = Run::start(&database, 1_000);
    let project_id = run.open_project(fixture.root.path());
    let written = run.create(&project_id, "Written").expect("created");
    run.create(&project_id, "Empty").expect("created");
    report(
        &run,
        &written.id,
        written.provider_session_id.as_deref(),
        SessionActivity::Working,
    );
    let parked = run.park(&project_id, "Billing").expect("parked");
    // An entry of an older app says nothing about it.
    insert_set(
        &database,
        "0192f0c0-0000-7000-8000-000000000002",
        &project_id,
        r#"{"schema_version": 1, "entries": [{"provider": "claude", "cwd": "/work/app",
            "conversation_id": "01890a5d-ac96-774b-bcce-b302099a8057", "layout_slot": "slot"}]}"#,
    );
    drop(run);

    let run = Run::start(&database, 90_000);
    for set_id in [parked.id, "0192f0c0-0000-7000-8000-000000000002".to_owned()] {
        run.sessions
            .restore_session_set
            .handle(RestoreSessionSetCommand {
                set_id,
                forget: true,
            })
            .expect("restored");
    }
    for session in run.open_sessions() {
        run.restore(&session).expect("resumed");
    }

    assert_eq!(run.seen_at_launch(), [true, false, false]);
}

#[test]
fn a_set_saved_before_kinds_is_a_group_and_one_of_an_unknown_kind_is_skipped() {
    let fixture = Fixture::new();
    let database = open_migrated_database(fixture.data_dir());
    let run = Run::start(&database, 1_000);
    let project_id = run.open_project(fixture.root.path());
    let entries = r#"{"schema_version": 1, "entries": [{"provider": "claude", "cwd": "/work/app",
        "layout_slot": "slot"}]}"#;
    insert_set(
        &database,
        "0192f0c0-0000-7000-8000-000000000001",
        &project_id,
        entries,
    );

    let sets = run.sets(&project_id);
    assert_eq!(sets.len(), 1);
    assert_eq!(
        sets[0].kind,
        SessionSetKindView::Group,
        "one session does not make it a single one"
    );

    execute(&database, "UPDATE session_sets SET kind = 'workspace'");
    assert!(run.sets(&project_id).is_empty());
}

#[test]
fn a_parked_set_survives_a_restart_and_brings_its_sessions_back_in_their_conversations() {
    let fixture = Fixture::new();
    let database = open_migrated_database(fixture.data_dir());
    let run = Run::start(&database, 1_000);
    let project_id = run.open_project(fixture.root.path());
    let first = run.create(&project_id, "Fix login").expect("created");
    let second = run.create(&project_id, "Refactor").expect("created");
    let parked = run.park(&project_id, "Billing").expect("parked");
    assert!(run.open_sessions().is_empty());
    drop(run);
    close_database(database);

    let database = open_migrated_database(fixture.data_dir());
    let run = Run::start(&database, 90_000);
    assert!(
        run.open_sessions().is_empty(),
        "parked sessions stay closed"
    );
    let sets = run.sets(&project_id);

    assert_eq!(
        sets,
        std::slice::from_ref(&parked),
        "the set comes back exactly as saved"
    );
    assert_eq!(sets[0].layout_json, LAYOUT);
    assert_eq!(
        serde_json::to_value(&sets[0].entries[0]).expect("json"),
        json!({
            "layoutSlot": first.id,
            "name": "Fix login",
            "provider": "claude",
            "launchOptions": first.launch_options,
            "dangerous": false,
            "cwd": first.cwd,
            "worktree": null,
            "conversationId": first.provider_session_id,
            "sessionId": first.id,
        })
    );

    let restored = run
        .sessions
        .restore_session_set
        .handle(RestoreSessionSetCommand {
            set_id: parked.id,
            forget: false,
        })
        .expect("restored");
    let ids: Vec<String> = restored
        .entries
        .iter()
        .map(|entry| match entry {
            SessionSetEntryRestoreView::Resume { session_id, .. } => session_id.clone(),
            other => panic!("resumes: {other:?}"),
        })
        .collect();
    let open = run.open_sessions();
    assert_eq!(open.len(), 2);
    let resumed = run.restore(&open[0]).expect("resumed");
    assert_eq!(resumed.id, ids[0]);
    assert_eq!(resumed.provider_session_id, first.provider_session_id);
    assert_eq!(open[1].provider_session_id, second.provider_session_id);
    drop(run);
    close_database(database);

    let database = open_migrated_database(fixture.data_dir());
    let run = Run::start(&database, 200_000);
    let holders: Vec<Option<String>> = run.sets(&project_id)[0]
        .entries
        .iter()
        .map(|entry| entry.session_id.clone())
        .collect();
    assert_eq!(
        holders,
        [Some(ids[0].clone()), Some(ids[1].clone())],
        "the set kept who holds each entry"
    );
    let reopened: Vec<String> = run.open_sessions().into_iter().map(|s| s.id).collect();
    assert_eq!(
        reopened, ids,
        "the restored sessions are open sessions like any other"
    );
}

#[test]
fn renamed_and_deleted_sets_stay_so_after_a_restart() {
    let fixture = Fixture::new();
    let database = open_migrated_database(fixture.data_dir());
    let run = Run::start(&database, 1_000);
    let project_id = run.open_project(fixture.root.path());
    run.create(&project_id, "A").expect("created");
    let kept = run.park(&project_id, "Kept").expect("parked");
    run.create(&project_id, "B").expect("created");
    let gone = run.park(&project_id, "Gone").expect("parked");
    run.sessions
        .rename_session_set
        .handle(RenameSessionSetCommand {
            set_id: kept.id.clone(),
            name: "Renamed".to_owned(),
        })
        .expect("renamed");
    run.sessions
        .delete_session_set
        .handle(DeleteSessionSetCommand { set_id: gone.id })
        .expect("deleted");
    drop(run);
    close_database(database);

    let database = open_migrated_database(fixture.data_dir());
    let run = Run::start(&database, 90_000);
    let sets = run.sets(&project_id);

    assert_eq!(sets.len(), 1);
    assert_eq!(
        (sets[0].id.as_str(), sets[0].name.as_str()),
        (kept.id.as_str(), "Renamed")
    );
}

#[test]
fn a_row_of_a_newer_app_or_an_older_ones_options_reads_safely() {
    let fixture = Fixture::new();
    let database = open_migrated_database(fixture.data_dir());
    let run = Run::start(&database, 1_000);
    let project_id = run.open_project(fixture.root.path());
    insert_set(
        &database,
        "0192f0c0-0000-7000-8000-000000000001",
        &project_id,
        r#"{"schema_version": 2, "entries": []}"#,
    );
    insert_set(
        &database,
        "0192f0c0-0000-7000-8000-000000000002",
        &project_id,
        r#"{"schema_version": 1, "entries": [{"provider": "claude", "cwd": "/work/app",
            "layout_slot": "slot", "launch_options": {"provider": "claude", "permissionMode": "nonsense"},
            "conversation_id": "abc", "future_field": true}]}"#,
    );

    let sets = run.sets(&project_id);

    assert_eq!(sets.len(), 1, "the newer row is skipped");
    let entry = &sets[0].entries[0];
    assert_eq!(entry.name, None);
    assert_eq!(entry.conversation_id.as_deref(), Some("abc"));
    assert_eq!(
        serde_json::to_value(&entry.launch_options).expect("json"),
        json!({ "provider": "claude", "permissionMode": "default", "model": null, "effort": null, "extraArgs": [] }),
        "options it cannot use read as the defaults"
    );
}

#[test]
fn a_database_newer_than_the_app_lists_the_sets_but_refuses_every_change() {
    let fixture = Fixture::new();
    let data = fixture.data_dir();
    let database = open_migrated_database(data);
    let run = Run::start(&database, 1_000);
    let project_id = run.open_project(fixture.root.path());
    run.create(&project_id, "A").expect("created");
    let set = run.park(&project_id, "Billing").expect("parked");
    run.create(&project_id, "B").expect("created");
    drop(run);
    close_database(database);

    let database = reopen_newer_than_app(data);
    let run = Run::start(&database, 90_000);

    assert_eq!(run.sets(&project_id).len(), 1);
    assert_eq!(
        run.park(&project_id, "Another").map(|_| ()),
        Err(SessionError::StorageReadOnly)
    );
    assert_eq!(
        run.sessions
            .rename_session_set
            .handle(RenameSessionSetCommand {
                set_id: set.id.clone(),
                name: "Renamed".to_owned(),
            })
            .map(|_| ()),
        Err(SessionError::StorageReadOnly)
    );
    assert_eq!(
        run.sessions
            .delete_session_set
            .handle(DeleteSessionSetCommand {
                set_id: set.id.clone(),
            }),
        Err(SessionError::StorageReadOnly)
    );
    assert_eq!(
        run.sessions
            .restore_session_set
            .handle(RestoreSessionSetCommand {
                set_id: set.id,
                forget: false,
            })
            .map(|_| ()),
        Err(SessionError::StorageReadOnly),
        "no session can be saved"
    );
    assert_eq!(run.open_sessions().len(), 1, "nothing was closed or added");
}

#[test]
fn an_entry_stores_its_launch_options_as_the_versioned_record_and_an_older_ones_still_load() {
    let fixture = Fixture::new();
    let database = open_migrated_database(fixture.data_dir());
    let run = Run::start(&database, 1_000);
    let project_id = run.open_project(fixture.root.path());
    run.create(&project_id, "Fix login").expect("created");
    let parked = run.park(&project_id, "Billing").expect("parked");
    insert_set(
        &database,
        "0192f0c0-0000-7000-8000-000000000001",
        &project_id,
        r#"{"schema_version": 1, "entries": [{"provider": "claude", "cwd": "/work/app",
            "layout_slot": "slot", "launch_options": {"provider": "claude",
            "permissionMode": "plan", "model": "opus", "effort": "high", "extraArgs": ["--verbose"]}}]}"#,
    );

    let stored: String = block_on_storage({
        let pool = database.pool().clone();
        let id = parked.id;
        async move {
            sqlx::query_scalar("SELECT entries FROM session_sets WHERE id = ?")
                .bind(id)
                .fetch_one(&pool)
                .await
        }
    })
    .expect("row");
    let entries: serde_json::Value = serde_json::from_str(&stored).expect("json");
    assert_eq!(
        entries["entries"][0]["launch_options"],
        json!({ "version": 1, "provider": "claude", "permissionMode": "default", "model": null,
                "effort": null, "extraArgs": [] })
    );
    let older = run
        .sets(&project_id)
        .into_iter()
        .find(|set| set.name == "Raw")
        .expect("the older set");
    assert_eq!(
        serde_json::to_value(&older.entries[0].launch_options).expect("json"),
        json!({ "provider": "claude", "permissionMode": "plan", "model": "opus", "effort": "high",
                "extraArgs": ["--verbose"] })
    );
}

impl Run {
    fn is_gone(&self, session_id: &str, project_id: &str) -> bool {
        self.sessions.is_session_gone.handle(IsSessionGoneQuery {
            session_id: SessionId::parse(session_id).expect("id"),
            project_id: ProjectId::parse(project_id).expect("id"),
        })
    }
}

#[test]
fn a_session_that_could_not_be_loaded_is_not_gone_and_one_a_previous_run_closed_is() {
    for damage in [
        // Every session fails to load.
        "UPDATE sessions SET name = CAST(x'ff' AS TEXT)",
        // Each is skipped.
        "UPDATE sessions SET tab_order = -1",
    ] {
        let fixture = Fixture::new();
        let database = open_migrated_database(fixture.data_dir());
        let run = Run::start(&database, 1_000);
        let project_id = run.open_project(fixture.root.path());
        let open = run.create(&project_id, "open").expect("created");
        let closed = run.create(&project_id, "closed").expect("created");
        run.sessions
            .close_session
            .handle(CloseSessionCommand {
                session_id: closed.id.clone(),
            })
            .expect("closed");
        execute(&database, damage);

        let run = Run::start(&database, 90_000);

        assert!(run.open_sessions().is_empty(), "{damage}");
        assert!(!run.is_gone(&open.id, &project_id), "{damage}");
        assert!(run.is_gone(&closed.id, &project_id), "{damage}");
    }
}

#[test]
fn a_closed_session_is_not_gone_while_a_set_of_its_project_cannot_be_read() {
    let fixture = Fixture::new();
    let database = open_migrated_database(fixture.data_dir());
    let run = Run::start(&database, 1_000);
    let project_id = run.open_project(fixture.root.path());
    let session = run.create(&project_id, "later").expect("created");
    run.save_for_later(&session.id).expect("saved for later");
    for damage in [
        "UPDATE session_sets SET kind = 'workspace'",
        "UPDATE session_sets SET name = CAST(x'ff' AS TEXT)",
    ] {
        execute(&database, damage);
        assert!(!run.is_gone(&session.id, &project_id), "{damage}");
    }

    execute(&database, "DELETE FROM session_sets");
    assert!(run.is_gone(&session.id, &project_id));
}
