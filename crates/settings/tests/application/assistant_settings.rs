//! Settings → Assistant: the code assistant's provider, model per provider, whether project
//! instructions and skills are loaded, and its timeout.

use providers::ProviderKindView;
use serde_json::json;
use settings::wiring::SettingsHandlers;
use settings::{
    AppSettingsView, AssistantSettingsPatch, GetSettingsQuery, ResetSettingsCommand, SettingsError,
    SettingsSectionView, UpdateSettingsCommand,
};

fn get(handlers: &SettingsHandlers) -> AppSettingsView {
    handlers
        .get_settings
        .handle(GetSettingsQuery {})
        .expect("read")
}

fn assistant(patch: AssistantSettingsPatch) -> UpdateSettingsCommand {
    UpdateSettingsCommand {
        assistant: Some(patch),
        ..UpdateSettingsCommand::default()
    }
}

fn update(
    handlers: &SettingsHandlers,
    patch: AssistantSettingsPatch,
) -> Result<AppSettingsView, SettingsError> {
    handlers.update_settings.handle(assistant(patch))
}

#[test]
fn defaults_use_claude_with_its_default_model_and_the_project_context() {
    let settings = get(&SettingsHandlers::in_memory());

    assert_eq!(settings.assistant.provider, ProviderKindView::Claude);
    assert_eq!(settings.assistant.claude_model, None);
    assert_eq!(settings.assistant.codex_model, None);
    assert!(settings.assistant.load_project_context);
    assert_eq!(settings.assistant.timeout_secs, 120);
}

#[test]
fn provider_models_context_and_timeout_change_and_are_read_back() {
    let handlers = SettingsHandlers::in_memory();

    let saved = update(
        &handlers,
        AssistantSettingsPatch {
            provider: Some(ProviderKindView::Codex),
            claude_model: Some(" haiku ".to_owned()),
            codex_model: Some("gpt-5-codex".to_owned()),
            load_project_context: Some(false),
            timeout_secs: Some(300),
        },
    )
    .expect("saved");

    assert_eq!(saved.assistant.provider, ProviderKindView::Codex);
    assert_eq!(saved.assistant.claude_model.as_deref(), Some("haiku"));
    assert_eq!(saved.assistant.codex_model.as_deref(), Some("gpt-5-codex"));
    assert!(!saved.assistant.load_project_context);
    assert_eq!(saved.assistant.timeout_secs, 300);
    assert_eq!(get(&handlers).assistant, saved.assistant);
}

#[test]
fn an_empty_model_goes_back_to_the_cli_default() {
    let handlers = SettingsHandlers::in_memory();
    update(
        &handlers,
        AssistantSettingsPatch {
            claude_model: Some("sonnet".to_owned()),
            ..AssistantSettingsPatch::default()
        },
    )
    .expect("saved");

    let saved = update(
        &handlers,
        AssistantSettingsPatch {
            claude_model: Some("  ".to_owned()),
            ..AssistantSettingsPatch::default()
        },
    )
    .expect("cleared");

    assert_eq!(saved.assistant.claude_model, None);
}

#[test]
fn a_model_that_is_not_one_word_or_looks_like_a_flag_and_a_timeout_out_of_range_are_rejected() {
    let handlers = SettingsHandlers::in_memory();
    let field_of = |patch| match update(&handlers, patch) {
        Err(SettingsError::InvalidInput { field, .. }) => field,
        other => panic!("expected invalid input, got {other:?}"),
    };

    assert_eq!(
        field_of(AssistantSettingsPatch {
            claude_model: Some("son net".to_owned()),
            ..AssistantSettingsPatch::default()
        }),
        "assistant.claudeModel"
    );
    assert_eq!(
        field_of(AssistantSettingsPatch {
            codex_model: Some("--dangerously-bypass-approvals-and-sandbox".to_owned()),
            ..AssistantSettingsPatch::default()
        }),
        "assistant.codexModel"
    );
    assert_eq!(
        field_of(AssistantSettingsPatch {
            timeout_secs: Some(9),
            ..AssistantSettingsPatch::default()
        }),
        "assistant.timeoutSecs"
    );
    assert_eq!(
        field_of(AssistantSettingsPatch {
            timeout_secs: Some(901),
            ..AssistantSettingsPatch::default()
        }),
        "assistant.timeoutSecs"
    );
    assert!(
        update(
            &handlers,
            AssistantSettingsPatch {
                claude_model: Some("opus[1m]".to_owned()),
                ..AssistantSettingsPatch::default()
            }
        )
        .is_ok()
    );
}

#[test]
fn resetting_the_assistant_page_restores_its_defaults_only() {
    let handlers = SettingsHandlers::in_memory();
    handlers
        .update_settings
        .handle(UpdateSettingsCommand {
            assistant: Some(AssistantSettingsPatch {
                provider: Some(ProviderKindView::Codex),
                timeout_secs: Some(60),
                ..AssistantSettingsPatch::default()
            }),
            general: Some(settings::GeneralSettingsPatch {
                lsp_idle_grace_secs: Some(90),
                ..settings::GeneralSettingsPatch::default()
            }),
            ..UpdateSettingsCommand::default()
        })
        .expect("saved");

    let reset = handlers
        .reset_settings
        .handle(ResetSettingsCommand {
            section: SettingsSectionView::Assistant,
        })
        .expect("reset");

    assert_eq!(reset.assistant.provider, ProviderKindView::Claude);
    assert_eq!(reset.assistant.timeout_secs, 120);
    assert_eq!(reset.general.lsp_idle_grace_secs, 90);
}

#[test]
fn the_ui_sends_and_receives_the_assistant_page_camel_case() {
    let command: UpdateSettingsCommand = serde_json::from_value(json!({
        "assistant": { "provider": "codex", "loadProjectContext": false }
    }))
    .expect("command");
    let patch = command.assistant.expect("assistant patch");
    assert_eq!(patch.provider, Some(ProviderKindView::Codex));
    assert_eq!(patch.load_project_context, Some(false));
    assert_eq!(patch.timeout_secs, None);

    let view = serde_json::to_value(get(&SettingsHandlers::in_memory())).expect("json");
    assert_eq!(
        view["assistant"],
        json!({
            "provider": "claude",
            "claudeModel": null,
            "codexModel": null,
            "loadProjectContext": true,
            "timeoutSecs": 120
        })
    );
    let reset: ResetSettingsCommand =
        serde_json::from_value(json!({ "section": "assistant" })).expect("reset");
    assert_eq!(reset.section, SettingsSectionView::Assistant);
}
