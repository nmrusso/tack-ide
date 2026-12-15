use settings::wiring::SettingsHandlers;
use settings::{
    GeneralSettingsPatch, GetSettingsQuery, GetUiLanguageQuery, SetUiLanguageCommand,
    SettingsError, TerminalSettingsPatch, UiLanguageView, UpdateSettingsCommand,
};
use sqlx::Row;
use storage::{Database, block_on_storage};
use test_support::{open_migrated_database, reopen_newer_than_app, scratch_dir};

fn get(database: &Database) -> UiLanguageView {
    SettingsHandlers::new(database.pool().clone())
        .get_ui_language
        .handle(GetUiLanguageQuery {})
        .expect("read")
}

fn set(database: &Database, language: UiLanguageView) -> Result<UiLanguageView, SettingsError> {
    SettingsHandlers::new(database.pool().clone())
        .set_ui_language
        .handle(SetUiLanguageCommand { language })
}

/// The stored `(value_json, schema_version)` of `ui.language`.
fn stored(database: &Database) -> Option<(String, i64)> {
    block_on_storage({
        let pool = database.pool().clone();
        async move {
            sqlx::query("SELECT value_json, schema_version FROM settings WHERE key = 'ui.language'")
                .fetch_optional(&pool)
                .await
        }
    })
    .expect("row")
    .map(|row| (row.get(0), row.get(1)))
}

fn seed(database: &Database, value_json: &str, schema_version: i64) {
    block_on_storage({
        let pool = database.pool().clone();
        let value_json = value_json.to_owned();
        async move {
            sqlx::query(
            "INSERT INTO settings (key, value_json, schema_version) VALUES ('ui.language', ?, ?)",
        )
        .bind(value_json)
        .bind(schema_version)
        .execute(&pool).await
        }
    })
    .expect("seeded");
}

#[test]
fn the_language_is_saved_as_a_versioned_json_value_and_survives_a_restart() {
    let scratch = scratch_dir();
    let database = open_migrated_database(scratch.path());
    assert_eq!(get(&database), UiLanguageView::System, "never set");

    set(&database, UiLanguageView::Es).expect("saved");
    set(&database, UiLanguageView::En).expect("saved again");
    block_on_storage(database.close());

    let database = open_migrated_database(scratch.path());
    assert_eq!(get(&database), UiLanguageView::En);
    assert_eq!(stored(&database), Some(("\"en\"".to_owned(), 1)));
}

#[test]
fn an_unknown_language_reads_as_system() {
    let scratch = scratch_dir();
    let database = open_migrated_database(scratch.path());
    seed(&database, "\"fr\"", 1);

    assert_eq!(get(&database), UiLanguageView::System);
}

#[test]
fn a_value_saved_by_a_newer_app_reads_as_system_and_is_left_untouched() {
    let scratch = scratch_dir();
    let database = open_migrated_database(scratch.path());
    seed(&database, "{\"tag\":\"es-AR\"}", 2);

    assert_eq!(get(&database), UiLanguageView::System);
    assert_eq!(
        stored(&database),
        Some(("{\"tag\":\"es-AR\"}".to_owned(), 2))
    );
}

#[test]
fn a_read_only_database_still_reads_the_language_but_refuses_to_change_it() {
    let scratch = scratch_dir();
    let dir = scratch.path();
    let database = open_migrated_database(dir);
    set(&database, UiLanguageView::Es).expect("saved");
    block_on_storage(database.close());

    let database = reopen_newer_than_app(dir);

    assert_eq!(get(&database), UiLanguageView::Es);
    assert_eq!(
        set(&database, UiLanguageView::En),
        Err(SettingsError::StorageReadOnly)
    );
    assert_eq!(stored(&database), Some(("\"es\"".to_owned(), 1)));
}

/// Makes every write of the terminal section fail, as a broken disk or a constraint would.
fn refuse_terminal_writes(database: &Database) {
    block_on_storage({
        let pool = database.pool().clone();
        async move {
            sqlx::query(
                "CREATE TRIGGER refuse_terminal BEFORE INSERT ON settings WHEN NEW.key = 'terminal'
             BEGIN SELECT RAISE(ABORT, 'refused'); END",
            )
            .execute(&pool)
            .await
        }
    })
    .expect("trigger");
}

fn keys(database: &Database) -> Vec<String> {
    block_on_storage({
        let pool = database.pool().clone();
        async move {
            sqlx::query("SELECT key FROM settings ORDER BY key")
                .fetch_all(&pool)
                .await
        }
    })
    .expect("rows")
    .into_iter()
    .map(|row| row.get(0))
    .collect()
}

#[test]
fn a_multi_section_save_that_fails_on_its_second_row_changes_no_section() {
    let scratch = scratch_dir();
    let database = open_migrated_database(scratch.path());
    refuse_terminal_writes(&database);
    let handlers = SettingsHandlers::new(database.pool().clone());

    let saved = handlers.update_settings.handle(UpdateSettingsCommand {
        general: Some(GeneralSettingsPatch {
            shell: Some("/usr/bin/zsh".to_owned()),
            ..GeneralSettingsPatch::default()
        }),
        terminal: Some(TerminalSettingsPatch {
            font_size: Some(16.0),
            ..TerminalSettingsPatch::default()
        }),
        keybindings: None,
        language_servers: None,
        assistant: None,
    });

    assert!(matches!(saved, Err(SettingsError::Storage(_))), "{saved:?}");
    assert!(keys(&database).is_empty(), "general was not written alone");
    let settings = handlers
        .get_settings
        .handle(GetSettingsQuery {})
        .expect("read");
    assert_ne!(settings.general.shell.as_deref(), Some("/usr/bin/zsh"));
}
