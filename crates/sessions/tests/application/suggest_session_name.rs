use providers::ProviderKindView;
use sessions::{SessionError, SuggestSessionNameQuery};

use crate::fakes::{Fixture, fixture};

fn suggested(fixture: &Fixture, provider: ProviderKindView) -> String {
    fixture
        .handlers
        .suggest_session_name
        .handle(&SuggestSessionNameQuery {
            project_id: fixture.project.to_string(),
            provider,
        })
        .expect("suggested")
}

#[test]
fn the_name_suggested_is_the_one_a_session_created_without_a_name_gets() {
    let fixture = fixture();
    fixture.create(None);
    fixture.create(Some("Claude 3"));

    let claude = suggested(&fixture, ProviderKindView::Claude);
    let codex = suggested(&fixture, ProviderKindView::Codex);

    assert_eq!(claude, "Claude 2");
    assert_eq!(codex, "Codex 1");
    assert_eq!(fixture.create(None).name, Some(claude));
    assert_eq!(fixture.create_codex(None).name, Some(codex));
}

#[test]
fn a_suggestion_holds_nothing_so_the_next_session_gets_the_next_free_name() {
    let fixture = fixture();

    assert_eq!(suggested(&fixture, ProviderKindView::Claude), "Claude 1");
    assert_eq!(suggested(&fixture, ProviderKindView::Claude), "Claude 1");
    fixture.create(Some("Claude 1"));

    assert_eq!(fixture.create(None).name.as_deref(), Some("Claude 2"));
}

#[test]
fn a_malformed_project_id_is_refused() {
    let refused = fixture()
        .handlers
        .suggest_session_name
        .handle(&SuggestSessionNameQuery {
            project_id: "nope".to_owned(),
            provider: ProviderKindView::Claude,
        });

    assert_eq!(refused, Err(SessionError::InvalidId("nope".to_owned())));
}
