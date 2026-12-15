//! A Codex session learns the id its CLI chose (discovered from its rollout file) so it can
//! be resumed later; Claude sessions already have theirs.

use std::path::PathBuf;

use providers::{ProviderKind, ProviderKindView};
use sessions::{
    BindProviderSessionCommand, CloseSessionCommand, ListOpenSessionsQuery, SessionEvent,
};
use shared::{SessionId, Timestamp};

use crate::fakes::{ROOT, fixture};

fn bind(id: &str) -> BindProviderSessionCommand {
    BindProviderSessionCommand {
        session_id: SessionId::parse(id).expect("uuid"),
    }
}

#[test]
fn a_running_codex_session_gets_the_id_found_for_its_folder_and_launch() {
    let mut fixture = fixture();
    let claude = fixture.create(None);
    fixture.discovery.will_find(&["rollout-id"]);
    let codex = fixture.create_of(ProviderKindView::Codex, None);
    fixture.drain();

    fixture
        .handlers
        .bind_provider_session
        .handle(bind(&codex.id))
        .expect("bound");

    assert_eq!(
        fixture.discovery.waits(),
        [(
            ProviderKind::Codex,
            PathBuf::from(ROOT),
            Timestamp::from_millis(1_000),
            vec![claude.provider_session_id.expect("claude id")],
        )]
    );
    let listed = fixture
        .handlers
        .list_open_sessions
        .handle(ListOpenSessionsQuery {});
    assert_eq!(listed[1].provider_session_id.as_deref(), Some("rollout-id"));
    let bound: Vec<(String, String)> = fixture
        .drain()
        .into_iter()
        .filter_map(|event| match event {
            SessionEvent::ProviderSessionBound(bound) => Some((
                bound.session_id.to_string(),
                bound.provider_session_id.as_str().to_owned(),
            )),
            _ => None,
        })
        .collect();
    assert_eq!(bound, [(codex.id, "rollout-id".to_owned())]);
}

#[test]
fn a_claude_session_has_nothing_to_discover() {
    let fixture = fixture();
    let claude = fixture.create(None);

    fixture
        .handlers
        .bind_provider_session
        .handle(bind(&claude.id))
        .expect("nothing to do");

    assert!(fixture.discovery.waits().is_empty());
}

#[test]
fn nothing_found_in_time_leaves_the_session_without_an_id() {
    let fixture = fixture();
    let codex = fixture.create_of(ProviderKindView::Codex, None);

    fixture
        .handlers
        .bind_provider_session
        .handle(bind(&codex.id))
        .expect("nothing found");

    assert_eq!(fixture.discovery.waits().len(), 1);
    let listed = fixture
        .handlers
        .list_open_sessions
        .handle(ListOpenSessionsQuery {});
    assert_eq!(listed[0].provider_session_id, None);
}

#[test]
fn an_id_already_bound_to_another_session_is_never_taken() {
    let fixture = fixture();
    fixture.discovery.will_find(&["first"]);
    let first = fixture.create_of(ProviderKindView::Codex, None);
    fixture
        .handlers
        .bind_provider_session
        .handle(bind(&first.id))
        .expect("bound");
    fixture.discovery.will_find(&["first", "second"]);
    let second = fixture.create_of(ProviderKindView::Codex, None);

    fixture
        .handlers
        .bind_provider_session
        .handle(bind(&second.id))
        .expect("bound");

    let waits = fixture.discovery.waits();
    assert_eq!(waits[1].3, ["first"]);
    let listed = fixture
        .handlers
        .list_open_sessions
        .handle(ListOpenSessionsQuery {});
    let ids: Vec<Option<String>> = listed
        .into_iter()
        .map(|session| session.provider_session_id)
        .collect();
    assert_eq!(ids, [Some("first".to_owned()), Some("second".to_owned())]);
}

#[test]
fn a_closed_session_or_an_unknown_one_is_not_looked_for() {
    let fixture = fixture();
    let codex = fixture.create_of(ProviderKindView::Codex, None);
    fixture
        .handlers
        .close_session
        .handle(CloseSessionCommand {
            session_id: codex.id.clone(),
        })
        .expect("closed");

    fixture
        .handlers
        .bind_provider_session
        .handle(bind(&codex.id))
        .expect("nothing to do");
    let unknown = fixture
        .handlers
        .bind_provider_session
        .handle(bind("01890a5d-ac96-774b-bcce-b302099a8057"));

    assert!(fixture.discovery.waits().is_empty());
    assert!(unknown.is_err());
}
