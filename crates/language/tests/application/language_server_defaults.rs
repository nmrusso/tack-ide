use std::sync::Arc;

use language::{
    GetLanguageServerDefaultsQuery, LanguageId, LanguageServerPreferences, LanguageServerSpec,
};
use serde_json::json;

use crate::fakes::fixture;

/// A user override (Settings) that must not show among the defaults.
struct PythonOverride;

impl LanguageServerPreferences for PythonOverride {
    fn stop_grace(&self) -> Option<std::time::Duration> {
        None
    }

    fn servers(&self) -> Vec<LanguageServerSpec> {
        vec![LanguageServerSpec::new(
            vec![LanguageId::new("python").expect("id")],
            "basedpyright-langserver",
            vec!["--stdio".to_owned()],
            "",
        )]
    }
}

#[test]
fn every_language_of_the_built_in_table_with_its_command_and_install_hint() {
    let fixture = fixture();

    let defaults = fixture
        .handlers
        .get_language_server_defaults
        .handle(GetLanguageServerDefaultsQuery);

    let typescript = defaults.get("typescriptreact").expect("tsx");
    assert_eq!(typescript.command, "typescript-language-server");
    assert_eq!(typescript.args, ["--stdio"]);
    assert_eq!(
        typescript.install_hint.as_deref(),
        Some("npm install -g typescript-language-server typescript")
    );
    assert_eq!(
        defaults.get("rust").map(|server| server.command.as_str()),
        Some("rust-analyzer")
    );
    for language in [
        "typescript",
        "javascript",
        "php",
        "python",
        "sql",
        "json",
        "jsonc",
        "css",
        "html",
        "yaml",
        "shellscript",
    ] {
        assert!(defaults.contains_key(language), "{language}");
    }
}

#[test]
fn the_user_overrides_are_not_defaults() {
    let mut fixture = fixture();
    fixture.handlers = fixture.handlers.with_preferences(Arc::new(PythonOverride));

    let defaults = fixture
        .handlers
        .get_language_server_defaults
        .handle(GetLanguageServerDefaultsQuery);

    assert_eq!(
        defaults.get("python").map(|server| server.command.as_str()),
        Some("pyright-langserver")
    );
}

#[test]
fn the_ui_gets_a_map_by_language_with_the_hint_only_when_there_is_one() {
    let view = language::LanguageServerDefaultView {
        command: "x".to_owned(),
        args: Vec::new(),
        install_hint: None,
    };
    assert_eq!(
        serde_json::to_value(view).expect("json"),
        json!({ "command": "x", "args": [] })
    );
}
