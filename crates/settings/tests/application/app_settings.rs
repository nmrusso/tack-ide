use std::collections::BTreeMap;
use std::sync::Arc;

use serde_json::json;
use settings::wiring::SettingsHandlers;
use settings::{
    AppSettingsView, CursorStyleView, DefaultWorktreeModeView, GeneralSettingsPatch,
    GetSettingsQuery, GetUiLanguageQuery, KeybindingsPatch, LanguageServerCommandView,
    LanguageServersPatch, ReadSettingsQuery, ResetSettingsCommand, SetUiLanguageCommand,
    SettingsError, SettingsSectionView, TerminalSettingsPatch, TerminalThemeView, UiLanguageView,
    UpdateSettingsCommand,
};

fn get(handlers: &SettingsHandlers) -> AppSettingsView {
    handlers
        .get_settings
        .handle(GetSettingsQuery {})
        .expect("read")
}

fn update(
    handlers: &SettingsHandlers,
    command: UpdateSettingsCommand,
) -> Result<AppSettingsView, SettingsError> {
    handlers.update_settings.handle(command)
}

fn terminal(patch: TerminalSettingsPatch) -> UpdateSettingsCommand {
    UpdateSettingsCommand {
        terminal: Some(patch),
        ..UpdateSettingsCommand::default()
    }
}

fn general(patch: GeneralSettingsPatch) -> UpdateSettingsCommand {
    UpdateSettingsCommand {
        general: Some(patch),
        ..UpdateSettingsCommand::default()
    }
}

fn keys(patch: KeybindingsPatch) -> UpdateSettingsCommand {
    UpdateSettingsCommand {
        keybindings: Some(patch),
        ..UpdateSettingsCommand::default()
    }
}

#[test]
fn defaults_are_the_app_as_it_was_before_settings() {
    let settings = get(&SettingsHandlers::in_memory());

    assert_eq!(settings.general.ui_language, UiLanguageView::System);
    assert_eq!(settings.general.shell, None);
    assert_eq!(
        settings.general.default_worktree_mode,
        DefaultWorktreeModeView::Off
    );
    assert_eq!(settings.general.lsp_idle_grace_secs, 30);
    assert_eq!(settings.general.stall_tool_after_secs, 300);
    assert_eq!(settings.general.stall_silent_after_secs, 180);
    assert_eq!(settings.general.resource_total_refresh_secs, 30);
    assert_eq!(settings.terminal.font_size, 13.0);
    assert_eq!(settings.terminal.scrollback, 10_000);
    assert_eq!(settings.terminal.cursor_style, CursorStyleView::Block);
    assert!(settings.terminal.cursor_blink);
    assert_eq!(settings.terminal.theme.name, "default");
    assert_eq!(settings.terminal.theme.background, None);
    assert!(settings.keybindings.is_empty());
    assert!(settings.language_servers.is_empty());
}

#[test]
fn a_partial_update_changes_only_what_it_gives_and_is_read_back() {
    let handlers = SettingsHandlers::in_memory();

    let saved = update(
        &handlers,
        UpdateSettingsCommand {
            general: Some(GeneralSettingsPatch {
                ui_language: Some(UiLanguageView::Es),
                shell: Some("/usr/bin/fish".to_owned()),
                default_worktree_mode: Some(DefaultWorktreeModeView::Ask),
                lsp_idle_grace_secs: Some(60),
                stall_tool_after_secs: Some(600),
                stall_silent_after_secs: Some(120),
                resource_total_refresh_secs: Some(0),
            }),
            terminal: Some(TerminalSettingsPatch {
                font_size: Some(15.5),
                cursor_style: Some(CursorStyleView::Underline),
                ..TerminalSettingsPatch::default()
            }),
            ..UpdateSettingsCommand::default()
        },
    )
    .expect("saved");

    assert_eq!(saved, get(&handlers));
    assert_eq!(saved.general.ui_language, UiLanguageView::Es);
    assert_eq!(saved.general.shell.as_deref(), Some("/usr/bin/fish"));
    assert_eq!(
        saved.general.default_worktree_mode,
        DefaultWorktreeModeView::Ask
    );
    assert_eq!(saved.general.lsp_idle_grace_secs, 60);
    assert_eq!(saved.general.stall_tool_after_secs, 600);
    assert_eq!(saved.general.stall_silent_after_secs, 120);
    assert_eq!(
        saved.general.resource_total_refresh_secs, 0,
        "off: the total is not refreshed in the background"
    );
    assert_eq!(saved.terminal.font_size, 15.5);
    assert_eq!(saved.terminal.cursor_style, CursorStyleView::Underline);
    assert_eq!(saved.terminal.scrollback, 10_000, "untouched");
    assert_eq!(
        handlers
            .get_ui_language
            .handle(GetUiLanguageQuery {})
            .expect("language"),
        UiLanguageView::Es,
        "the UI language is the same setting"
    );
}

#[test]
fn an_empty_shell_goes_back_to_the_user_shell() {
    let handlers = SettingsHandlers::in_memory();
    let with_shell = |shell: &str| {
        general(GeneralSettingsPatch {
            shell: Some(shell.to_owned()),
            ..GeneralSettingsPatch::default()
        })
    };
    update(&handlers, with_shell("zsh")).expect("set");

    let saved = update(&handlers, with_shell("  ")).expect("cleared");

    assert_eq!(saved.general.shell, None);
}

#[test]
fn an_invalid_change_is_rejected_whole_naming_the_field() {
    let handlers = SettingsHandlers::in_memory();
    let before = get(&handlers);

    let rejected = update(
        &handlers,
        UpdateSettingsCommand {
            general: Some(GeneralSettingsPatch {
                lsp_idle_grace_secs: Some(60),
                ..GeneralSettingsPatch::default()
            }),
            terminal: Some(TerminalSettingsPatch {
                font_size: Some(400.0),
                ..TerminalSettingsPatch::default()
            }),
            ..UpdateSettingsCommand::default()
        },
    );

    assert!(matches!(
        rejected,
        Err(SettingsError::InvalidInput { ref field, .. }) if field == "terminal.fontSize"
    ));
    assert_eq!(get(&handlers), before, "nothing saved");
}

#[test]
fn every_rule_is_checked() {
    let handlers = SettingsHandlers::in_memory();
    let field = |command| match update(&handlers, command) {
        Err(SettingsError::InvalidInput { field, .. }) => field,
        other => panic!("not rejected: {other:?}"),
    };

    assert_eq!(
        field(general(GeneralSettingsPatch {
            stall_silent_after_secs: Some(1),
            ..GeneralSettingsPatch::default()
        })),
        "general.stallSilentAfterSecs"
    );
    assert_eq!(
        field(general(GeneralSettingsPatch {
            resource_total_refresh_secs: Some(2),
            ..GeneralSettingsPatch::default()
        })),
        "general.resourceTotalRefreshSecs"
    );
    assert_eq!(
        field(terminal(TerminalSettingsPatch {
            font_family: Some(String::new()),
            ..TerminalSettingsPatch::default()
        })),
        "terminal.fontFamily"
    );
    assert_eq!(
        field(terminal(TerminalSettingsPatch {
            scrollback: Some(1_000_000),
            ..TerminalSettingsPatch::default()
        })),
        "terminal.scrollback"
    );
    let mut theme = get(&handlers).terminal.theme;
    theme.palette.insert(3, "yellow".to_owned());
    assert_eq!(
        field(terminal(TerminalSettingsPatch {
            theme: Some(theme),
            ..TerminalSettingsPatch::default()
        })),
        "terminal.theme.palette.3"
    );
    assert_eq!(
        field(keys(KeybindingsPatch {
            set: BTreeMap::from([("session.new".to_owned(), Some("Ctrl+".to_owned()))]),
            ..KeybindingsPatch::default()
        })),
        "keybindings.session.new"
    );
    assert_eq!(
        field(UpdateSettingsCommand {
            language_servers: Some(LanguageServersPatch {
                set: BTreeMap::from([(
                    "python".to_owned(),
                    LanguageServerCommandView {
                        command: " ".to_owned(),
                        args: Vec::new(),
                    }
                )]),
                ..LanguageServersPatch::default()
            }),
            ..UpdateSettingsCommand::default()
        }),
        "languageServers.python"
    );
}

#[test]
fn a_theme_replaces_the_whole_theme_with_normalized_colors() {
    let handlers = SettingsHandlers::in_memory();
    let theme = TerminalThemeView {
        name: "Solarized".to_owned(),
        background: Some("#002B36".to_owned()),
        foreground: Some("839496".to_owned()),
        cursor: None,
        cursor_accent: None,
        selection_background: Some("#ffffff33".to_owned()),
        selection_foreground: None,
        palette: BTreeMap::from([(0, "#073642".to_owned())]),
    };

    let saved = update(
        &handlers,
        terminal(TerminalSettingsPatch {
            theme: Some(theme),
            ..TerminalSettingsPatch::default()
        }),
    )
    .expect("saved");

    let theme = saved.terminal.theme;
    assert_eq!(theme.name, "Solarized");
    assert_eq!(theme.background.as_deref(), Some("#002b36"));
    assert_eq!(theme.foreground.as_deref(), Some("#839496"));
    assert_eq!(theme.selection_background.as_deref(), Some("#ffffff33"));
    assert_eq!(theme.palette.get(&0).map(String::as_str), Some("#073642"));
}

#[test]
fn shortcuts_can_be_rebound_unbound_reset_one_or_replaced_all() {
    let handlers = SettingsHandlers::in_memory();

    let saved = update(
        &handlers,
        keys(KeybindingsPatch {
            set: BTreeMap::from([
                ("palette.open".to_owned(), Some("Ctrl+Shift+P".to_owned())),
                ("files.toggle".to_owned(), None),
                ("session.next".to_owned(), Some("F6".to_owned())),
            ]),
            ..KeybindingsPatch::default()
        }),
    )
    .expect("saved");
    assert_eq!(
        saved.keybindings.get("palette.open"),
        Some(&Some("Ctrl+Shift+P".to_owned()))
    );
    assert_eq!(
        saved.keybindings.get("files.toggle"),
        Some(&None),
        "unbound"
    );

    let saved = update(
        &handlers,
        keys(KeybindingsPatch {
            reset: vec!["palette.open".to_owned()],
            ..KeybindingsPatch::default()
        }),
    )
    .expect("reset one");
    assert_eq!(saved.keybindings.get("palette.open"), None);
    assert_eq!(saved.keybindings.len(), 2);

    let saved = update(
        &handlers,
        keys(KeybindingsPatch {
            replace_all: true,
            set: BTreeMap::from([("rename".to_owned(), Some("F3".to_owned()))]),
            ..KeybindingsPatch::default()
        }),
    )
    .expect("imported");
    assert_eq!(
        saved.keybindings,
        BTreeMap::from([("rename".to_owned(), Some("F3".to_owned()))])
    );
}

#[test]
fn language_servers_can_be_mapped_and_reset() {
    let handlers = SettingsHandlers::in_memory();
    let command = |reset: Vec<String>, set: Vec<(&str, &str)>| UpdateSettingsCommand {
        language_servers: Some(LanguageServersPatch {
            reset,
            set: set
                .into_iter()
                .map(|(language, program)| {
                    (
                        language.to_owned(),
                        LanguageServerCommandView {
                            command: program.to_owned(),
                            args: vec!["--stdio".to_owned()],
                        },
                    )
                })
                .collect(),
        }),
        ..UpdateSettingsCommand::default()
    };

    let saved = update(
        &handlers,
        command(
            Vec::new(),
            vec![("Python", "basedpyright-langserver"), ("php", "phpactor")],
        ),
    )
    .expect("mapped");
    assert_eq!(
        saved.language_servers.get("python"),
        Some(&LanguageServerCommandView {
            command: "basedpyright-langserver".to_owned(),
            args: vec!["--stdio".to_owned()],
        })
    );

    let saved = update(&handlers, command(vec!["php".to_owned()], Vec::new())).expect("reset");
    assert!(!saved.language_servers.contains_key("php"));
    assert!(saved.language_servers.contains_key("python"));
}

#[test]
fn resetting_a_page_restores_its_defaults_only() {
    let handlers = SettingsHandlers::in_memory();
    update(
        &handlers,
        UpdateSettingsCommand {
            general: Some(GeneralSettingsPatch {
                ui_language: Some(UiLanguageView::En),
                lsp_idle_grace_secs: Some(90),
                ..GeneralSettingsPatch::default()
            }),
            terminal: Some(TerminalSettingsPatch {
                font_size: Some(20.0),
                ..TerminalSettingsPatch::default()
            }),
            keybindings: Some(KeybindingsPatch {
                set: BTreeMap::from([("rename".to_owned(), Some("F3".to_owned()))]),
                ..KeybindingsPatch::default()
            }),
            ..UpdateSettingsCommand::default()
        },
    )
    .expect("saved");
    let reset = |section| {
        handlers
            .reset_settings
            .handle(ResetSettingsCommand { section })
            .expect("reset")
    };

    let after_terminal = reset(SettingsSectionView::Terminal);
    assert_eq!(after_terminal.terminal.font_size, 13.0);
    assert_eq!(after_terminal.general.lsp_idle_grace_secs, 90);
    assert_eq!(after_terminal.keybindings.len(), 1);

    let after_keyboard = reset(SettingsSectionView::Keyboard);
    assert!(after_keyboard.keybindings.is_empty());

    let after_general = reset(SettingsSectionView::General);
    assert_eq!(after_general.general.ui_language, UiLanguageView::System);
    assert_eq!(after_general.general.lsp_idle_grace_secs, 30);
}

#[test]
fn every_change_is_announced_with_every_setting() {
    let handlers = SettingsHandlers::in_memory();
    let mut changes = handlers.changes().subscribe();

    update(
        &handlers,
        terminal(TerminalSettingsPatch {
            cursor_blink: Some(false),
            ..TerminalSettingsPatch::default()
        }),
    )
    .expect("saved");
    handlers
        .set_ui_language
        .handle(SetUiLanguageCommand {
            language: UiLanguageView::Es,
        })
        .expect("language");
    // A change to the same values announces nothing.
    update(
        &handlers,
        terminal(TerminalSettingsPatch {
            cursor_blink: Some(false),
            ..TerminalSettingsPatch::default()
        }),
    )
    .expect("same");

    let first = changes.try_recv().expect("bus").expect("first change");
    assert!(!first.settings.terminal.cursor_blink);
    let second = changes.try_recv().expect("bus").expect("second change");
    assert_eq!(second.settings.ui_language, settings::UiLanguage::Es);
    assert_eq!(changes.try_recv().expect("bus"), None, "no third change");
}

#[test]
fn the_ui_sends_partial_commands_and_receives_camel_case() {
    let command: UpdateSettingsCommand = serde_json::from_value(json!({
        "terminal": { "fontSize": 14 },
        "keybindings": { "set": { "palette.open": null } }
    }))
    .expect("command");
    assert_eq!(
        command.terminal.as_ref().and_then(|patch| patch.font_size),
        Some(14.0)
    );
    assert_eq!(command.general, None);

    let view = serde_json::to_value(get(&SettingsHandlers::in_memory())).expect("json");
    assert_eq!(view["general"]["defaultWorktreeMode"], json!("off"));
    assert_eq!(view["terminal"]["cursorStyle"], json!("block"));
    assert_eq!(view["terminal"]["theme"]["palette"], json!({}));
    assert_eq!(view["languageServers"], json!({}));

    let reset: ResetSettingsCommand =
        serde_json::from_value(json!({ "section": "languageServers" })).expect("reset");
    assert_eq!(reset.section, SettingsSectionView::LanguageServers);
}

#[test]
fn reads_share_one_copy_of_the_settings_until_a_change_is_saved() {
    let handlers = SettingsHandlers::in_memory();
    let read = || {
        handlers
            .read_settings
            .handle(ReadSettingsQuery {})
            .expect("read")
    };
    let font = |size: f64| {
        terminal(TerminalSettingsPatch {
            font_size: Some(size),
            ..TerminalSettingsPatch::default()
        })
    };

    let first = read();
    assert!(Arc::ptr_eq(&first, &read()), "a read copies nothing");
    assert_eq!(
        AppSettingsView::from(&*first),
        get(&handlers),
        "what the UI reads"
    );

    update(&handlers, font(13.0)).expect("unchanged");
    assert!(
        Arc::ptr_eq(&first, &read()),
        "a change that changes nothing keeps it"
    );

    update(&handlers, font(16.0)).expect("saved");
    let changed = read();
    assert!(
        !Arc::ptr_eq(&first, &changed),
        "a saved change is a new copy"
    );
    assert_eq!(changed.terminal.font_size, 16.0);
    assert_eq!(
        first.terminal.font_size, 13.0,
        "an earlier read is left as it was"
    );
    assert!(Arc::ptr_eq(&changed, &read()));
}
