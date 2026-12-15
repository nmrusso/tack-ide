//! Where each webview may go: the app's own stay on the app's origin, a preview on loopback
//! pages. A URL that cannot be parsed is refused like any other.

#![expect(
    clippy::expect_used,
    reason = "test helpers outside `#[test]` fns fail loudly on broken setup"
)]

use runs::wiring::preview_label;
use runs::{NavigationGuard, PreviewId};
use tack_ide_lib::navigation_guards::{AppOrigins, may_commit, navigation_plugin};
use tack_ide_lib::preview_host::may_show;
use tauri::plugin::Plugin;
use tauri::test::{MockRuntime, mock_builder, mock_context, noop_assets};
use tauri::{App, Url, WebviewUrl, WebviewWindowBuilder};

/// URLs WebKit might accept and Rust's parser does not.
const UNPARSEABLE: [&str; 4] = [
    "http://xn--a.localhost:5173/",
    "http://xn--a.attacker.example/",
    "http://localhost.5:5173/",
    "",
];

fn url(text: &str) -> Url {
    text.parse().expect("valid url")
}

fn dev_build() -> AppOrigins {
    AppOrigins::new(Some(url("http://localhost:1420")))
}

fn bundle() -> AppOrigins {
    AppOrigins::new(None)
}

#[test]
fn the_unparseable_urls_are_unparseable() {
    for text in UNPARSEABLE {
        assert!(text.parse::<Url>().is_err(), "{text}");
    }
}

#[test]
fn the_app_s_webviews_reload_and_open_the_diff_window() {
    for text in [
        "tauri://localhost",
        "tauri://localhost/",
        "tauri://localhost/index.html#diff-window",
    ] {
        assert!(bundle().allows(text), "{text}");
        assert!(dev_build().allows(text), "{text}");
    }
    for text in [
        "http://localhost:1420/",
        "http://localhost:1420/index.html#diff-window",
        "http://localhost:1420/?t=1",
    ] {
        assert!(dev_build().allows(text), "{text}");
    }
}

#[test]
fn a_bundle_does_not_go_to_the_dev_server() {
    assert!(!bundle().allows("http://localhost:1420/"));
}

#[test]
fn the_app_s_webviews_go_nowhere_else() {
    for text in [
        "https://example.com/",
        "http://localhost:5173/",
        "http://127.0.0.1:1420/",
        "https://localhost:1420/",
        "http://localhost:1420@example.com/",
        "http://localhost:1420.example.com/",
        "tauri://other/",
        "tauri:localhost",
        "about:blank",
        "data:text/html,x",
        "file:///etc/hosts",
        "javascript:alert(1)",
    ]
    .into_iter()
    .chain(UNPARSEABLE)
    {
        assert!(!dev_build().allows(text), "{text}");
        assert!(!bundle().allows(text), "{text}");
    }
}

#[test]
fn a_preview_shows_loopback_pages_only() {
    let guard = NavigationGuard::refusing_ports(vec![1420]);

    for text in [
        "http://localhost:5173/a?b#c",
        "http://[::1]:80/",
        "about:blank",
    ] {
        assert!(may_show(&guard, text), "{text}");
    }
    for text in [
        "http://localhost:1420/",
        "tauri://localhost/",
        "https://example.com/",
    ]
    .into_iter()
    .chain(UNPARSEABLE)
    {
        assert!(!may_show(&guard, text), "{text}");
    }
}

#[test]
fn a_response_is_shown_only_when_every_url_of_it_is_allowed() {
    let origins = bundle();
    let allows = |text: &str| origins.allows(text);
    let app = "tauri://localhost/";

    assert!(may_commit([Some(app), Some(app)], allows));
    assert!(may_commit([Some(app), None], allows));
    assert!(!may_commit(
        [Some(app), Some("https://example.com/")],
        allows
    ));
    assert!(!may_commit([Some(UNPARSEABLE[0]), Some(app)], allows));
    // Nothing says where it comes from.
    assert!(!may_commit([None, None], allows));
}

#[test]
fn a_response_without_a_network_address_is_the_navigation_handler_s_to_decide() {
    assert!(may_commit([Some("about:srcdoc"), None], |_| false));
}

fn app() -> App<MockRuntime> {
    mock_builder()
        .build(mock_context(noop_assets()))
        .expect("mock app builds")
}

#[test]
fn every_webview_of_the_app_is_guarded_by_its_label() {
    let app = app();
    let mut plugin = navigation_plugin::<MockRuntime>(dev_build());
    let mut goes = |label: &str, to: &str| {
        let webview = WebviewWindowBuilder::new(&app, label, WebviewUrl::default())
            .build()
            .expect("mock webview builds");
        plugin.on_navigation(webview.as_ref(), &url(to))
    };

    assert!(goes("main", "http://localhost:1420/"));
    assert!(goes("diff", "http://localhost:1420/index.html#diff-window"));
    assert!(!goes("main-2", "http://localhost:1420/"));
    assert!(!goes("other", "https://example.com/"));
    // A preview has its own guard.
    let preview = preview_label(PreviewId::new());
    assert!(goes(&preview, "http://localhost:5173/"));
}

#[test]
fn the_app_s_webviews_are_kept_from_foreign_pages() {
    let app = app();
    let mut plugin = navigation_plugin::<MockRuntime>(dev_build());

    for label in ["main", "diff"] {
        let webview = WebviewWindowBuilder::new(&app, label, WebviewUrl::default())
            .build()
            .expect("mock webview builds");
        assert!(!plugin.on_navigation(webview.as_ref(), &url("https://example.com/")));
        assert!(!plugin.on_navigation(webview.as_ref(), &url("http://localhost:5173/")));
    }
}
