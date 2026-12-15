use serde_json::json;
use settings::wiring::SettingsHandlers;
use settings::{GetUiLanguageQuery, SetUiLanguageCommand, UiLanguageView};

fn get(handlers: &SettingsHandlers) -> UiLanguageView {
    handlers
        .get_ui_language
        .handle(GetUiLanguageQuery {})
        .expect("read")
}

#[test]
fn follows_the_os_until_the_user_chooses_a_language() {
    assert_eq!(get(&SettingsHandlers::in_memory()), UiLanguageView::System);
}

#[test]
fn a_chosen_language_is_returned_and_read_back() {
    let handlers = SettingsHandlers::in_memory();

    let saved = handlers
        .set_ui_language
        .handle(SetUiLanguageCommand {
            language: UiLanguageView::Es,
        })
        .expect("saved");

    assert_eq!(saved, UiLanguageView::Es);
    assert_eq!(get(&handlers), UiLanguageView::Es);
}

#[test]
fn the_ui_sees_the_language_as_a_plain_string() {
    assert_eq!(
        serde_json::to_value(UiLanguageView::System).expect("json"),
        json!("system")
    );
    let command: SetUiLanguageCommand =
        serde_json::from_value(json!({ "language": "en" })).expect("command");
    assert_eq!(command.language, UiLanguageView::En);
}
