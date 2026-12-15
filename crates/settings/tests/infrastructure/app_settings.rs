use std::collections::BTreeMap;

use settings::wiring::SettingsHandlers;
use settings::{
    AppSettingsView, AssistantSettingsPatch, GeneralSettingsPatch, GetSettingsQuery,
    KeybindingsPatch, LanguageServerCommandView, LanguageServersPatch, SettingsError,
    TerminalSettingsPatch, UpdateSettingsCommand,
};
use sqlx::Row;
use storage::{Database, block_on_storage};
use test_support::{open_migrated_database, reopen_newer_than_app, scratch_dir};

fn get(database: &Database) -> AppSettingsView {
    SettingsHandlers::new(database.pool().clone())
        .get_settings
        .handle(GetSettingsQuery {})
        .expect("read")
}

fn stored(database: &Database, key: &str) -> Option<(String, i64)> {
    block_on_storage({
        let pool = database.pool().clone();
        let key = key.to_owned();
        async move {
            sqlx::query("SELECT value_json, schema_version FROM settings WHERE key = ?")
                .bind(key)
                .fetch_optional(&pool)
                .await
        }
    })
    .expect("row")
    .map(|row| (row.get(0), row.get(1)))
}

fn seed(database: &Database, key: &str, value_json: &str, schema_version: i64) {
    block_on_storage({
        let pool = database.pool().clone();
        let key = key.to_owned();
        let value_json = value_json.to_owned();
        async move {
            sqlx::query("INSERT INTO settings (key, value_json, schema_version) VALUES (?, ?, ?)")
                .bind(key)
                .bind(value_json)
                .bind(schema_version)
                .execute(&pool)
                .await
        }
    })
    .expect("seeded");
}

fn every_section() -> UpdateSettingsCommand {
    UpdateSettingsCommand {
        general: Some(GeneralSettingsPatch {
            shell: Some("/usr/bin/zsh".to_owned()),
            lsp_idle_grace_secs: Some(45),
            ..GeneralSettingsPatch::default()
        }),
        terminal: Some(TerminalSettingsPatch {
            font_size: Some(16.0),
            ..TerminalSettingsPatch::default()
        }),
        keybindings: Some(KeybindingsPatch {
            set: BTreeMap::from([("palette.open".to_owned(), None)]),
            ..KeybindingsPatch::default()
        }),
        language_servers: Some(LanguageServersPatch {
            set: BTreeMap::from([(
                "rust".to_owned(),
                LanguageServerCommandView {
                    command: "ra-multiplex".to_owned(),
                    args: Vec::new(),
                },
            )]),
            ..LanguageServersPatch::default()
        }),
        assistant: Some(AssistantSettingsPatch {
            timeout_secs: Some(60),
            ..AssistantSettingsPatch::default()
        }),
    }
}

#[test]
fn every_section_is_saved_versioned_under_its_key_and_survives_a_restart() {
    let scratch = scratch_dir();
    let database = open_migrated_database(scratch.path());
    let saved = SettingsHandlers::new(database.pool().clone())
        .update_settings
        .handle(every_section())
        .expect("saved");
    block_on_storage(database.close());

    let database = open_migrated_database(scratch.path());
    assert_eq!(get(&database), saved);
    for key in [
        "general",
        "terminal",
        "keybindings",
        "languageServers",
        "assistant",
    ] {
        let (_, version) = stored(&database, key).unwrap_or_else(|| panic!("{key} saved"));
        assert_eq!(version, 1, "{key}");
    }
    assert_eq!(
        stored(&database, "keybindings").map(|(json, _)| json),
        Some("{\"palette.open\":null}".to_owned())
    );
    assert_eq!(
        stored(&database, "ui.language"),
        None,
        "untouched sections are not written"
    );
}

#[test]
fn a_section_saved_by_a_newer_app_reads_as_its_defaults_and_is_left_untouched() {
    let scratch = scratch_dir();
    let database = open_migrated_database(scratch.path());
    seed(
        &database,
        "terminal",
        "{\"fontSize\":99,\"ligatures\":true}",
        2,
    );
    seed(&database, "general", "{\"lspIdleGraceSecs\":45}", 1);

    let settings = get(&database);

    assert_eq!(settings.terminal.font_size, 13.0);
    assert_eq!(
        settings.general.lsp_idle_grace_secs, 45,
        "the other sections are read"
    );
    assert_eq!(
        stored(&database, "terminal"),
        Some(("{\"fontSize\":99,\"ligatures\":true}".to_owned(), 2))
    );
}

/// The app once imported terminal settings from another terminal's config file (dropped): what
/// it saved is an ordinary terminal section, still read as it is, with any field this app does
/// not know ignored.
#[test]
fn a_terminal_section_from_the_dropped_import_still_loads_ignoring_unknown_fields() {
    let scratch = scratch_dir();
    let database = open_migrated_database(scratch.path());
    seed(
        &database,
        "terminal",
        r##"{"fontFamily":"\"JetBrains Mono\", monospace","fontSize":14.5,"cursorStyle":"bar","cursorBlink":false,"scrollback":10000,"theme":{"name":"Dracula","background":"#282a36","foreground":"#f8f8f2ff","cursor":null,"cursorAccent":null,"selectionBackground":null,"selectionForeground":null,"palette":{"1":"#ff5555"},"importedFrom":"/home/dev/.config/other/config"},"importSource":"/home/dev/.config/other/config"}"##,
        1,
    );

    let terminal = get(&database).terminal;

    assert_eq!(terminal.font_family, "\"JetBrains Mono\", monospace");
    assert_eq!(terminal.font_size, 14.5);
    assert!(!terminal.cursor_blink);
    assert_eq!(terminal.theme.name, "Dracula");
    assert_eq!(terminal.theme.background.as_deref(), Some("#282a36"));
    assert_eq!(terminal.theme.foreground.as_deref(), Some("#f8f8f2ff"));
    assert_eq!(
        terminal.theme.palette.get(&1).map(String::as_str),
        Some("#ff5555")
    );
}

#[test]
fn a_broken_section_reads_as_its_defaults() {
    let scratch = scratch_dir();
    let database = open_migrated_database(scratch.path());
    seed(&database, "terminal", "{\"fontSize\":1000}", 1);
    seed(&database, "keybindings", "[1,2]", 1);

    let settings = get(&database);

    assert_eq!(settings.terminal.font_size, 13.0);
    assert!(settings.keybindings.is_empty());
}

#[test]
fn on_a_read_only_database_changes_fail_and_reads_still_work() {
    let scratch = scratch_dir();
    let database = open_migrated_database(scratch.path());
    block_on_storage(database.close());
    let database = reopen_newer_than_app(scratch.path());
    let handlers = SettingsHandlers::new(database.pool().clone());

    assert_eq!(
        handlers.update_settings.handle(every_section()),
        Err(SettingsError::StorageReadOnly)
    );
    let settings = handlers
        .get_settings
        .handle(GetSettingsQuery {})
        .expect("read");
    assert_eq!(
        settings.terminal.font_size, 13.0,
        "nothing kept in memory either"
    );
}
