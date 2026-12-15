use providers::{
    ClaudeLaunchOptions, ClaudePermissionMode, LaunchOptions, LaunchOptionsView, ProviderKind,
    ProviderKindView,
};
use settings::wiring::SettingsHandlers;
use settings::{DefaultLaunchOptionsQuery, RememberLaunchOptionsCommand};

const PROJECT: &str = "0190a5d0-0000-7000-8000-000000000001";
const OTHER: &str = "0190a5d0-0000-7000-8000-000000000002";

fn default_for(
    handlers: &SettingsHandlers,
    project: &str,
    provider: ProviderKindView,
) -> LaunchOptionsView {
    handlers
        .default_launch_options
        .handle(DefaultLaunchOptionsQuery {
            project_id: project.to_owned(),
            provider,
        })
        .expect("read")
}

fn plan_mode() -> LaunchOptions {
    LaunchOptions::Claude(ClaudeLaunchOptions {
        permission_mode: ClaudePermissionMode::Plan,
        model: Some("opus".to_owned()),
        ..ClaudeLaunchOptions::default()
    })
}

#[test]
fn without_a_remembered_choice_the_defaults_are_the_providers() {
    let handlers = SettingsHandlers::in_memory();

    assert_eq!(
        default_for(&handlers, PROJECT, ProviderKindView::Codex),
        LaunchOptionsView::from(&LaunchOptions::default_for(ProviderKind::Codex))
    );
}

#[test]
fn the_last_options_are_remembered_per_project_and_provider() {
    let handlers = SettingsHandlers::in_memory();

    handlers
        .remember_launch_options
        .handle(RememberLaunchOptionsCommand {
            project_id: PROJECT.to_owned(),
            options: plan_mode(),
        })
        .expect("remembered");

    assert_eq!(
        default_for(&handlers, PROJECT, ProviderKindView::Claude),
        LaunchOptionsView::from(&plan_mode())
    );
    assert_eq!(
        default_for(&handlers, OTHER, ProviderKindView::Claude),
        LaunchOptionsView::from(&LaunchOptions::default_for(ProviderKind::Claude)),
        "another project"
    );
    assert_eq!(
        default_for(&handlers, PROJECT, ProviderKindView::Codex),
        LaunchOptionsView::from(&LaunchOptions::default_for(ProviderKind::Codex)),
        "another provider"
    );
}
