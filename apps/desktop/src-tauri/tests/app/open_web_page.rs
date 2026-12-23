//! `open_web_page` hands the browser web pages and nothing else.

use tack_ide_lib::commands::open_web_page::open_web_page;
use tauri::test::{mock_builder, mock_context, noop_assets};

#[test]
fn only_web_pages_are_opened() {
    let app = mock_builder()
        .build(mock_context(noop_assets()))
        .expect("mock app builds");

    for url in [
        "file:///etc/passwd",
        "javascript:alert(1)",
        "mailto:dev@example.com",
        "vscode://open",
        "/etc/passwd",
        "",
    ] {
        let opened =
            tauri::async_runtime::block_on(open_web_page(app.handle().clone(), url.to_owned()));
        assert!(!opened, "{url}");
    }
}
