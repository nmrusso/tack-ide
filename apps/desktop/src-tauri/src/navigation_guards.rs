//! Where webviews may navigate, failing closed: a URL that is refused or cannot be read is not
//! followed.
//!
//! - The app's own webviews (`main`, `diff`) stay on the app's origin ([`AppOrigins`]): a link,
//!   a form or a refresh in content the UI shows never replaces the app. A plugin's hook, since
//!   it is the only one that reaches the diff's window, which the UI makes.
//! - A preview has its own guard (loopback pages, `preview_host`); any other webview goes
//!   nowhere.
//!
//! Two steps, because the first alone fails open. Tauri's navigation hooks run before a page is
//! requested, but Tauri allows, without calling them, a URL that Rust's parser rejects. They
//! answer WebKit's `decide-policy` signal, which stops at the first handler that answers, and
//! theirs is connected before the app can reach the view, so no handler of the app's runs before
//! it or replaces it (from safe Rust). It leaves WebKit's *response* decisions unanswered,
//! though, and those come after the request and before the page replaces the previous one: there
//! the app refuses the URL again, unparseable ones included (`native::refuse_responses`). What
//! remains is that such a URL is requested once; its page is never shown.
//!
//! That second step is WebKitGTK's (Linux). WKWebView (macOS) and WebView2 (Windows) give their
//! response decisions only through calls Rust cannot make without `unsafe`, which the workspace
//! forbids: there only the navigation hooks guard (WebView2's `NavigationStarting`, which fires for
//! each redirect too), so a URL Rust cannot parse may be shown.

use tauri::plugin::TauriPlugin;
use tauri::{Config, Runtime, Url, Webview};

use crate::preview_host::MAIN;
use crate::webview_authority::is_app_webview;

/// Where the webview serves the bundled UI (Tauri's `tauri` protocol), which depends on the
/// platform's webview: WebKit (Linux, macOS) takes a custom scheme, `tauri://localhost`; WebView2
/// (Windows) does not, and Tauri serves it from `http://tauri.localhost` there, or
/// `https://tauri.localhost` for a webview that sets `useHttpsScheme`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BundleOrigin {
    /// `tauri://localhost`.
    CustomScheme,
    /// `http://tauri.localhost`.
    Http,
    /// `https://tauri.localhost`.
    Https,
}

impl BundleOrigin {
    /// This platform's, for a webview with `useHttpsScheme` set or not (it only matters on
    /// Windows). The same rule as Tauri's own (`tauri::protocol::origin`, which it does not export).
    pub const fn of_this_platform(use_https_scheme: bool) -> Self {
        if !cfg!(windows) {
            Self::CustomScheme
        } else if use_https_scheme {
            Self::Https
        } else {
            Self::Http
        }
    }

    /// The origin as a URL, without a path.
    pub const fn url(self) -> &'static str {
        match self {
            Self::CustomScheme => "tauri://localhost",
            Self::Http => "http://tauri.localhost",
            Self::Https => "https://tauri.localhost",
        }
    }

    /// Whether `url` is on this origin: its scheme and host, and no port but the scheme's own.
    fn serves(self, url: &Url) -> bool {
        let (scheme, host) = match self {
            Self::CustomScheme => ("tauri", "localhost"),
            Self::Http => ("http", "tauri.localhost"),
            Self::Https => ("https", "tauri.localhost"),
        };
        url.scheme() == scheme && url.host_str() == Some(host) && url.port().is_none()
    }
}

/// The origins the app's own UI is served from.
#[derive(Debug, Clone)]
pub struct AppOrigins {
    bundle: BundleOrigin,
    dev_server: Option<Url>,
}

impl AppOrigins {
    /// The bundled UI's origin and, in a development build, the dev server's.
    pub fn new(bundle: BundleOrigin, dev_server: Option<Url>) -> Self {
        Self { bundle, dev_server }
    }

    /// Those of this build: the bundle's origin on this platform, for the scheme the main window
    /// is configured with (the diff's window, which the UI makes, uses the default, `http`: the
    /// bundle's configuration test keeps the main window on it too); only a build that loads its
    /// UI from the dev server (Tauri's own test, so it never disagrees with the URL Tauri opens)
    /// may go there.
    pub fn of_this_build(config: &Config) -> Self {
        let use_https_scheme = config
            .app
            .windows
            .iter()
            .find(|window| window.label == MAIN)
            .is_some_and(|window| window.use_https_scheme);
        Self::new(
            BundleOrigin::of_this_platform(use_https_scheme),
            config.build.dev_url.clone().filter(|_| tauri::is_dev()),
        )
    }

    /// Whether `url` is a page of the app's own. A URL that cannot be parsed is not.
    pub fn allows(&self, url: &str) -> bool {
        let Ok(url) = url.parse::<Url>() else {
            return false;
        };
        self.bundle.serves(&url)
            || self
                .dev_server
                .as_ref()
                .is_some_and(|dev_server| dev_server.origin() == url.origin())
    }
}

/// Whether a response may replace the page: `urls` are the ones it is known by (its request's,
/// its own), and `allows` must accept each. One known by none is refused. `about:` documents
/// (`srcdoc` frames) bring nothing from anywhere: the navigation hooks alone decide on them.
pub fn may_commit<'a>(
    urls: impl IntoIterator<Item = Option<&'a str>>,
    allows: impl Fn(&str) -> bool,
) -> bool {
    let mut known = urls.into_iter().flatten().peekable();
    known.peek().is_some() && known.all(|url| url.starts_with("about:") || allows(url))
}

/// Keeps every webview where its label says: see the module's description.
pub fn navigation_plugin<R: Runtime>(origins: AppOrigins) -> TauriPlugin<R> {
    let on_response = origins.clone();
    tauri::plugin::Builder::new("navigation-guards")
        .on_navigation(move |webview, url| {
            let label = webview.label();
            let goes = runs::wiring::is_preview_label(label)
                || (is_app_webview(label) && origins.allows(url.as_str()));
            if !goes {
                tracing::warn!(
                    webview = label,
                    scheme = url.scheme(),
                    "a navigation was refused"
                );
            }
            goes
        })
        .on_webview_ready(move |webview| {
            if is_app_webview(webview.label()) {
                keep_on_origin(&webview, on_response.clone());
            }
        })
        .build()
}

#[cfg(target_os = "linux")]
fn keep_on_origin<R: Runtime>(webview: &Webview<R>, origins: AppOrigins) {
    let guarded = webview.with_webview(move |platform| {
        native::refuse_responses(&platform.inner(), move |url| origins.allows(url));
    });
    if let Err(error) = guarded {
        tracing::error!(%error, webview = webview.label(), "responses are not guarded");
    }
}

#[cfg(not(target_os = "linux"))]
fn keep_on_origin<R: Runtime>(_webview: &Webview<R>, _origins: AppOrigins) {}

/// The guards on WebKitGTK's own signals.
#[cfg(target_os = "linux")]
pub(crate) mod native {
    use std::cell::Cell;

    use gtk::glib::prelude::Cast;
    use webkit2gtk::{
        PolicyDecisionExt, PolicyDecisionType, ResponsePolicyDecision, ResponsePolicyDecisionExt,
        URIRequestExt, URIResponseExt, UserContentManagerExt, WebView, WebViewExt,
    };

    use super::may_commit;

    /// The script message wry receives IPC on (`window.ipc.postMessage`).
    const IPC_MESSAGE: &str = "ipc";

    /// Drops every response `allows` does not accept, before its page replaces the current one.
    /// The others are left to WebKit (a download, an unsupported type).
    pub(crate) fn refuse_responses(view: &WebView, allows: impl Fn(&str) -> bool + 'static) {
        view.connect_decide_policy(move |_, decision, kind| {
            if kind != PolicyDecisionType::Response {
                return false;
            }
            let Some(response) = decision.downcast_ref::<ResponsePolicyDecision>() else {
                return false;
            };
            let requested = response.request().and_then(|request| request.uri());
            let answered = response.response().and_then(|response| response.uri());
            if may_commit([requested.as_deref(), answered.as_deref()], &allows) {
                return false;
            }
            tracing::warn!("a page the navigation guard refuses was not shown");
            decision.ignore();
            true
        });
    }

    /// Takes no `postMessage` IPC while the view's URL is one `allows` does not accept. wry
    /// stamps each message with the view's current URL, which is the target's while a navigation
    /// is under way: Tauri would read the app's own origin there as the app, and end the process
    /// on a URL it cannot parse. WebKit drops messages to a name nobody registered.
    pub(crate) fn mute_ipc_elsewhere(view: &WebView, allows: impl Fn(&str) -> bool + 'static) {
        let listening = Cell::new(true);
        view.connect_uri_notify(move |view| {
            let Some(manager) = view.user_content_manager() else {
                return;
            };
            let listens = view.uri().is_some_and(|url| allows(&url));
            if listening.replace(listens) == listens {
                return;
            }
            if listens {
                manager.register_script_message_handler(IPC_MESSAGE);
            } else {
                manager.unregister_script_message_handler(IPC_MESSAGE);
            }
        });
    }
}
