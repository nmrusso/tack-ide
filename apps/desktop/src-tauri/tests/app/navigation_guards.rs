//! Where each webview may go: the app's own stay on the app's origin (`tauri://localhost`, or
//! `http://tauri.localhost` on Windows), a preview on loopback pages. A URL that cannot be parsed
//! is refused like any other.

#![expect(
    clippy::expect_used,
    reason = "test helpers outside `#[test]` fns fail loudly on broken setup"
)]

use runs::wiring::preview_label;
use runs::{NavigationGuard, PreviewId};
use tack_ide_lib::navigation_guards::{AppOrigins, BundleOrigin, may_commit, navigation_plugin};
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

/// The bundle's origin on this platform.
const THIS_PLATFORM: BundleOrigin = BundleOrigin::of_this_platform(false);
const EVERY_ORIGIN: [BundleOrigin; 3] = [
    BundleOrigin::CustomScheme,
    BundleOrigin::Http,
    BundleOrigin::Https,
];

fn dev_build() -> AppOrigins {
    AppOrigins::new(THIS_PLATFORM, Some(url("http://localhost:1420")))
}

fn bundle() -> AppOrigins {
    AppOrigins::new(THIS_PLATFORM, None)
}

/// `path` on `origin` (`path` starts with `/` or is empty).
fn on(origin: BundleOrigin, path: &str) -> String {
    format!("{}{path}", origin.url())
}

#[test]
fn the_unparseable_urls_are_unparseable() {
    for text in UNPARSEABLE {
        assert!(text.parse::<Url>().is_err(), "{text}");
    }
}

#[test]
fn the_app_s_webviews_reload_and_open_the_diff_window() {
    for path in ["", "/", "/index.html#diff-window"] {
        let text = on(THIS_PLATFORM, path);
        assert!(bundle().allows(&text), "{text}");
        assert!(dev_build().allows(&text), "{text}");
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
fn the_bundle_is_served_from_this_platform_s_webview_origin() {
    #[cfg(not(windows))]
    {
        assert_eq!(
            BundleOrigin::of_this_platform(false).url(),
            "tauri://localhost"
        );
        assert_eq!(
            BundleOrigin::of_this_platform(true).url(),
            "tauri://localhost"
        );
    }
    #[cfg(windows)]
    {
        assert_eq!(
            BundleOrigin::of_this_platform(false).url(),
            "http://tauri.localhost"
        );
        assert_eq!(
            BundleOrigin::of_this_platform(true).url(),
            "https://tauri.localhost"
        );
    }
}

#[test]
fn each_origin_allows_its_own_pages_and_no_other_s() {
    for origin in EVERY_ORIGIN {
        let origins = AppOrigins::new(origin, None);
        for other in EVERY_ORIGIN {
            for path in ["", "/", "/index.html#diff-window"] {
                let text = on(other, path);
                assert_eq!(origins.allows(&text), other == origin, "{origin:?}: {text}");
            }
        }
    }
}

#[test]
fn the_bundle_s_origin_takes_no_other_port_or_host() {
    for (origin, text) in [
        (BundleOrigin::CustomScheme, "tauri://localhost:1/"),
        (BundleOrigin::CustomScheme, "tauri://LOCALHOST/"),
        (BundleOrigin::Http, "http://tauri.localhost:8080/"),
        (BundleOrigin::Http, "http://evil.tauri.localhost/"),
        (BundleOrigin::Http, "http://tauri.localhost.evil.example/"),
        (BundleOrigin::Http, "http://localhost/"),
        (BundleOrigin::Http, "ws://tauri.localhost/"),
        (BundleOrigin::Https, "https://tauri.localhost:8443/"),
    ] {
        assert!(
            !AppOrigins::new(origin, None).allows(text),
            "{origin:?}: {text}"
        );
    }
    // The scheme's own port is the same origin.
    assert!(AppOrigins::new(BundleOrigin::Http, None).allows("http://tauri.localhost:80/"));
}

#[test]
fn the_origin_of_this_build_is_the_one_tauri_loads_the_ui_from() {
    let app = app();
    let main = WebviewWindowBuilder::new(&app, "main", WebviewUrl::default())
        .build()
        .expect("mock webview builds");
    let loaded = main.url().expect("its url");

    assert!(
        AppOrigins::of_this_build(app.config()).allows(loaded.as_str()),
        "{loaded}"
    );
    assert!(loaded.as_str().starts_with(THIS_PLATFORM.url()), "{loaded}");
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
        "http://tauri.localhost:1420/",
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
    // Another platform's origin.
    for origin in EVERY_ORIGIN
        .into_iter()
        .filter(|origin| *origin != THIS_PLATFORM)
    {
        assert!(!dev_build().allows(origin.url()), "{origin:?}");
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
        "http://tauri.localhost/",
        "https://tauri.localhost/",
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
    let app = on(THIS_PLATFORM, "/");
    let app = app.as_str();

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
