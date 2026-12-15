//! The provider an open session runs, by id (the Inbox module asks it when a session waits).

use providers::ProviderKind;
use sessions::{CloseSessionCommand, FindSessionProviderQuery, SessionId};

use crate::fakes::fixture;

#[test]
fn a_session_runs_the_provider_it_was_created_with() {
    let fixture = fixture();
    let claude = fixture.create(None);
    let codex = fixture.create_codex(None);
    let provider_of = |id: &str| {
        fixture
            .handlers
            .find_session_provider
            .handle(FindSessionProviderQuery {
                session_id: SessionId::parse(id).expect("id"),
            })
    };

    assert_eq!(provider_of(&claude.id), Some(ProviderKind::Claude));
    assert_eq!(provider_of(&codex.id), Some(ProviderKind::Codex));
}

#[test]
fn a_closed_session_has_no_provider() {
    let fixture = fixture();
    let codex = fixture.create_codex(None);
    fixture
        .handlers
        .close_session
        .handle(CloseSessionCommand {
            session_id: codex.id.clone(),
        })
        .expect("closed");

    let found = fixture
        .handlers
        .find_session_provider
        .handle(FindSessionProviderQuery {
            session_id: SessionId::parse(&codex.id).expect("id"),
        });

    assert_eq!(found, None);
}

#[test]
fn an_unknown_session_has_no_provider() {
    let fixture = fixture();

    let found = fixture
        .handlers
        .find_session_provider
        .handle(FindSessionProviderQuery {
            session_id: SessionId::new(),
        });

    assert_eq!(found, None);
}
