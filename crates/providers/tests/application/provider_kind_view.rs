use providers::{ProviderKind, ProviderKindView};
use serde_json::json;

#[test]
fn the_ui_sends_a_provider_kind_by_its_name() {
    let claude: ProviderKindView = serde_json::from_value(json!("claude")).expect("claude");
    let codex: ProviderKindView = serde_json::from_value(json!("codex")).expect("codex");

    assert_eq!(ProviderKind::from(claude), ProviderKind::Claude);
    assert_eq!(ProviderKind::from(codex), ProviderKind::Codex);
    assert!(serde_json::from_value::<ProviderKindView>(json!("gemini")).is_err());
}

#[test]
fn a_provider_kind_round_trips_through_its_view() {
    for kind in ProviderKind::ALL {
        assert_eq!(ProviderKind::from(ProviderKindView::from(kind)), kind);
    }
}
