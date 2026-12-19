use std::sync::{Arc, Mutex};
use std::time::Duration;

use language::{LanguageId, LanguageServerPreferences, LanguageServerSpec};

use crate::fakes::{GRACE, MAIN_RS, ROOT, fixture};

/// What the user set in Settings, changeable while the app runs.
#[derive(Default)]
struct UserPreferences {
    grace: Mutex<Option<Duration>>,
    servers: Mutex<Vec<LanguageServerSpec>>,
}

impl LanguageServerPreferences for UserPreferences {
    fn stop_grace(&self) -> Option<Duration> {
        *self.grace.lock().expect("lock")
    }

    fn servers(&self) -> Vec<LanguageServerSpec> {
        self.servers.lock().expect("lock").clone()
    }
}

fn python_server(program: &str) -> LanguageServerSpec {
    LanguageServerSpec::new(
        vec![LanguageId::new("python").expect("id")],
        program,
        vec!["--stdio".to_owned()],
        "",
    )
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn the_user_grace_applies_to_the_next_check() {
    let mut fixture = fixture();
    let preferences = Arc::new(UserPreferences::default());
    fixture.handlers = fixture.handlers.with_preferences(preferences.clone());
    fixture.locator.install("rust-analyzer");
    let id = fixture.ready(ROOT, "rust", MAIN_RS);
    fixture.close(id, MAIN_RS);

    *preferences.grace.lock().expect("lock") = Some(GRACE * 4);
    fixture.clock.advance(GRACE * 2);
    assert_eq!(fixture.stop_unused(), 0, "the user's longer grace");

    *preferences.grace.lock().expect("lock") = Some(GRACE);
    assert_eq!(fixture.stop_unused(), 1, "shortened: applies at once");
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn a_language_mapped_by_the_user_starts_its_command_from_then_on() {
    let mut fixture = fixture();
    let preferences = Arc::new(UserPreferences::default());
    fixture.handlers = fixture.handlers.with_preferences(preferences.clone());
    fixture.locator.install("pyright-langserver");
    fixture.locator.install("basedpyright-langserver");

    let built_in = fixture.open(ROOT, "python", "/work/app/a.py");
    assert_eq!(built_in["server"]["server"], "pyright-langserver");

    *preferences.servers.lock().expect("lock") = vec![python_server("basedpyright-langserver")];
    let mapped = fixture.open("/work/other", "python", "/work/other/b.py");
    assert_eq!(mapped["server"]["server"], "basedpyright-langserver");
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn a_missing_user_server_reports_no_install_command_unless_it_is_the_built_in_one() {
    let mut fixture = fixture();
    let preferences = Arc::new(UserPreferences::default());
    *preferences.servers.lock().expect("lock") = vec![python_server("my-python-lsp")];
    fixture.handlers = fixture.handlers.with_preferences(preferences.clone());

    let custom = fixture.open(ROOT, "python", "/work/app/a.py");
    assert_eq!(custom["status"], "notInstalled", "{custom}");
    assert_eq!(custom["installCommand"], "");

    *preferences.servers.lock().expect("lock") = vec![python_server("pyright-langserver")];
    let same_program = fixture.open(ROOT, "python", "/work/app/a.py");
    assert_eq!(same_program["installCommand"], "npm install -g pyright");
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn the_settings_module_is_read_through_its_contract() {
    let mut fixture = fixture();
    let settings = settings::wiring::SettingsHandlers::in_memory();
    fixture.handlers = fixture.handlers.reading_settings_from(&settings);
    settings
        .update_settings
        .handle(settings::UpdateSettingsCommand {
            general: Some(settings::GeneralSettingsPatch {
                lsp_idle_grace_secs: Some(5),
                ..settings::GeneralSettingsPatch::default()
            }),
            language_servers: Some(settings::LanguageServersPatch {
                set: std::collections::BTreeMap::from([(
                    "python".to_owned(),
                    settings::LanguageServerCommandView {
                        command: "basedpyright-langserver".to_owned(),
                        args: vec!["--stdio".to_owned()],
                    },
                )]),
                ..settings::LanguageServersPatch::default()
            }),
            ..settings::UpdateSettingsCommand::default()
        })
        .expect("saved");
    fixture.locator.install("basedpyright-langserver");

    let id = fixture.ready(ROOT, "python", "/work/app/a.py");
    fixture.close(id, "/work/app/a.py");
    fixture.clock.advance(Duration::from_secs(5));

    assert_eq!(fixture.stop_unused(), 1, "the five seconds of Settings");
}
