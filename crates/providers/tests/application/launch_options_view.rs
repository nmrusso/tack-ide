use providers::{LaunchOptions, LaunchOptionsView, ProviderError, ProviderKind};
use serde_json::json;

fn parsed(value: serde_json::Value) -> Result<LaunchOptions, ProviderError> {
    LaunchOptions::try_from(serde_json::from_value::<LaunchOptionsView>(value).expect("a view"))
}

#[test]
fn claude_options_round_trip_through_their_json() {
    let value = json!({
        "provider": "claude",
        "permissionMode": "bypassPermissions",
        "model": "opus",
        "effort": "xhigh",
        "extraArgs": ["--verbose"],
    });

    let options = parsed(value.clone()).expect("valid");

    assert!(options.is_dangerous());
    assert_eq!(
        serde_json::to_value(LaunchOptionsView::from(&options)).expect("json"),
        value
    );
}

#[test]
fn codex_options_need_only_the_provider() {
    let options = parsed(json!({ "provider": "codex" })).expect("valid");

    assert_eq!(options, LaunchOptions::default_for(ProviderKind::Codex));
    assert_eq!(
        serde_json::to_value(LaunchOptionsView::from(&options)).expect("json"),
        json!({
            "provider": "codex",
            "sandbox": null,
            "approval": null,
            "model": null,
            "bypassApprovalsAndSandbox": false,
            "extraArgs": [],
        })
    );
}

#[test]
fn codex_enums_use_the_cli_spelling() {
    let options = parsed(json!({
        "provider": "codex",
        "sandbox": "danger-full-access",
        "approval": "on-request",
    }))
    .expect("valid");

    assert_eq!(
        options.flags(),
        ["-s", "danger-full-access", "-a", "on-request"]
    );
}

#[test]
fn invalid_options_are_refused() {
    assert!(matches!(
        parsed(json!({ "provider": "claude", "permissionMode": "default", "extraArgs": ["a\0b"] })),
        Err(ProviderError::InvalidLaunchOptions(_))
    ));
}
