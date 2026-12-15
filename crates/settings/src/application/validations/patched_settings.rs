use providers::ProviderKindView;

use crate::application::commands::assistant_settings_patch::AssistantSettingsPatch;
use crate::application::commands::general_settings_patch::GeneralSettingsPatch;
use crate::application::commands::keybindings_patch::KeybindingsPatch;
use crate::application::commands::language_servers_patch::LanguageServersPatch;
use crate::application::commands::terminal_settings_patch::TerminalSettingsPatch;
use crate::application::commands::update_settings_command::UpdateSettingsCommand;
use crate::domain::model::app_settings::AppSettings;
use crate::domain::model::assistant_settings::AssistantSettings;
use crate::domain::model::general_settings::GeneralSettings;
use crate::domain::model::keybinding_overrides::KeybindingOverrides;
use crate::domain::model::language_server_mapping::LanguageServerMapping;
use crate::domain::model::stored_section::StoredSection;
use crate::domain::model::terminal_settings::TerminalSettings;
use crate::domain::types::assistant_provider::AssistantProvider;
use crate::domain::types::settings_error::SettingsError;

/// `settings` with `command`'s changes, every changed section checked by its rules.
pub(crate) fn patched_settings(
    mut settings: AppSettings,
    command: &UpdateSettingsCommand,
) -> Result<AppSettings, SettingsError> {
    if let Some(patch) = &command.general {
        if let Some(language) = patch.ui_language {
            settings.ui_language = language.into();
        }
        settings.general = patched_general(settings.general, patch)?;
    }
    if let Some(patch) = &command.terminal {
        settings.terminal = patched_terminal(settings.terminal, patch)?;
    }
    if let Some(patch) = &command.keybindings {
        settings.keybindings = patched_keybindings(settings.keybindings, patch)?;
    }
    if let Some(patch) = &command.language_servers {
        settings.language_servers = patched_language_servers(settings.language_servers, patch)?;
    }
    if let Some(patch) = &command.assistant {
        settings.assistant = patched_assistant(settings.assistant, patch)?;
    }
    Ok(settings)
}

fn patched_general(
    mut general: GeneralSettings,
    patch: &GeneralSettingsPatch,
) -> Result<GeneralSettings, SettingsError> {
    if let Some(shell) = &patch.shell {
        general.shell = Some(shell.clone()).filter(|shell| !shell.trim().is_empty());
    }
    if let Some(mode) = patch.default_worktree_mode {
        general.default_worktree_mode = mode.into();
    }
    if let Some(secs) = patch.lsp_idle_grace_secs {
        general.lsp_idle_grace_secs = secs;
    }
    if let Some(secs) = patch.stall_tool_after_secs {
        general.stall_tool_after_secs = secs;
    }
    if let Some(secs) = patch.stall_silent_after_secs {
        general.stall_silent_after_secs = secs;
    }
    if let Some(secs) = patch.resource_total_refresh_secs {
        general.resource_total_refresh_secs = secs;
    }
    general.validated()
}

fn patched_terminal(
    mut terminal: TerminalSettings,
    patch: &TerminalSettingsPatch,
) -> Result<TerminalSettings, SettingsError> {
    if let Some(family) = &patch.font_family {
        terminal.font_family = family.clone();
    }
    if let Some(size) = patch.font_size {
        terminal.font_size = size;
    }
    if let Some(theme) = &patch.theme {
        terminal.theme = theme.to_theme()?;
    }
    if let Some(style) = patch.cursor_style {
        terminal.cursor_style = style.into();
    }
    if let Some(blink) = patch.cursor_blink {
        terminal.cursor_blink = blink;
    }
    if let Some(scrollback) = patch.scrollback {
        terminal.scrollback = scrollback;
    }
    terminal.validated()
}

fn patched_keybindings(
    mut overrides: KeybindingOverrides,
    patch: &KeybindingsPatch,
) -> Result<KeybindingOverrides, SettingsError> {
    if patch.replace_all {
        overrides = KeybindingOverrides::default();
    }
    for action_id in &patch.reset {
        overrides.reset(action_id);
    }
    for (action_id, binding) in &patch.set {
        overrides.set(action_id, binding.as_deref())?;
    }
    Ok(overrides)
}

fn patched_language_servers(
    mut mapping: LanguageServerMapping,
    patch: &LanguageServersPatch,
) -> Result<LanguageServerMapping, SettingsError> {
    for language in &patch.reset {
        mapping.reset(language);
    }
    for (language, server) in &patch.set {
        mapping.set(language, &server.command, &server.args)?;
    }
    Ok(mapping)
}

fn patched_assistant(
    mut assistant: AssistantSettings,
    patch: &AssistantSettingsPatch,
) -> Result<AssistantSettings, SettingsError> {
    if let Some(provider) = patch.provider {
        assistant.provider = match provider {
            ProviderKindView::Claude => AssistantProvider::Claude,
            ProviderKindView::Codex => AssistantProvider::Codex,
        };
    }
    let model = |given: &str| Some(given.to_owned()).filter(|model| !model.trim().is_empty());
    if let Some(given) = &patch.claude_model {
        assistant.claude_model = model(given);
    }
    if let Some(given) = &patch.codex_model {
        assistant.codex_model = model(given);
    }
    if let Some(load) = patch.load_project_context {
        assistant.load_project_context = load;
    }
    if let Some(secs) = patch.timeout_secs {
        assistant.timeout_secs = secs;
    }
    assistant.validated()
}
