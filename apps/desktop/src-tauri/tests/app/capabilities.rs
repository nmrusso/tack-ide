//! What the UI may do beyond the app's own commands: the main window's capability.

#![expect(
    clippy::expect_used,
    reason = "test helpers outside `#[test]` fns fail loudly on broken setup"
)]

use serde_json::Value;

fn capability() -> Value {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("capabilities/default.json");
    serde_json::from_str(&std::fs::read_to_string(path).expect("capability")).expect("json")
}

#[test]
fn the_opener_plugin_is_never_called_from_the_ui() {
    // Links go through the app's own `open_web_page`: http(s) only, and without the AppImage's
    // environment, which the plugin hands to the browser.
    for name in ["default.json", "diff-window.json"] {
        let ids = permission_ids(&capability_file(name));

        assert!(ids.iter().all(|id| !id.starts_with("opener:")), "{ids:?}");
    }
}

fn permission_ids(capability: &Value) -> Vec<String> {
    capability["permissions"]
        .as_array()
        .expect("permissions")
        .iter()
        .map(|permission| {
            permission
                .as_str()
                .unwrap_or_else(|| permission["identifier"].as_str().unwrap_or_default())
                .to_owned()
        })
        .collect()
}

#[test]
fn the_ui_never_drives_the_process_directly() {
    // Restarting goes through the app's own `restart_app` (shutdown first, then relaunch).
    let ids = permission_ids(&capability());

    assert!(ids.iter().all(|id| !id.starts_with("process:")), "{ids:?}");
}

#[test]
fn the_updater_plugin_is_never_called_from_the_ui() {
    // Checks and installs go through the app's own commands (`check_for_update`,
    // `install_update`), which answer "off" when the updater is not registered.
    let ids = permission_ids(&capability());

    assert!(ids.iter().all(|id| !id.starts_with("updater:")), "{ids:?}");
}

fn capability_file(name: &str) -> Value {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("capabilities")
        .join(name);
    serde_json::from_str(&std::fs::read_to_string(path).expect("capability")).expect("json")
}

#[test]
fn the_app_s_permissions_are_its_own_webview_s_not_its_previews() {
    // A preview is a child webview of the main window: a window-wide capability would reach it.
    let capability = capability();

    assert_eq!(capability["webviews"], serde_json::json!(["main"]));
    assert!(capability.get("windows").is_none(), "{capability}");
}

#[test]
fn both_of_the_app_s_windows_may_apply_the_interface_size() {
    for file in ["default.json", "diff-window.json"] {
        let ids = permission_ids(&capability_file(file));

        assert!(
            ids.iter()
                .any(|id| id == "core:webview:allow-set-webview-zoom"),
            "{file}: {ids:?}"
        );
    }
}

#[test]
fn a_preview_may_only_send_picks_from_loopback_pages() {
    let preview = capability_file("preview.json");

    assert_eq!(preview["webviews"], serde_json::json!(["preview-*"]));
    assert!(preview.get("windows").is_none());
    assert_eq!(permission_ids(&preview), ["preview:allow-pick"]);
    let urls = preview["remote"]["urls"].as_array().expect("remote urls");
    assert!(
        urls.iter().all(|url| {
            let url = url.as_str().unwrap_or_default();
            url.starts_with("http://localhost:")
                || url.starts_with("http://127.0.0.1:")
                || url.starts_with("https://localhost:")
                || url.starts_with("https://127.0.0.1:")
        }),
        "{urls:?}"
    );
}
