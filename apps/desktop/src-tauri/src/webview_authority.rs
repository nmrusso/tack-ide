//! Who may call the app's commands: the webviews the app makes for its own UI, by label.
//!
//! Every webview of the process shares one invoke handler, the previews (child webviews showing
//! a run's page) included. Tauri keeps a foreign page from app commands by the URL it reads for
//! each request, and with WebKitGTK's `postMessage` transport that URL is the webview's current
//! one, which a page can make change (a redirect towards the app's own origin). A label is given
//! by the app when it makes the webview and no page can change it, so the commands are bound to
//! it: a webview that is not listed is refused, whatever URL its request carries.
//!
//! Plugin commands (`plugin:…`) do not pass here: the capabilities bind them to labels
//! (`capabilities/`), the previews' `plugin:preview|pick` among them. An ACL manifest for the
//! app's commands would bind them the same way, but only by naming each command twice (the
//! manifest has no wildcard), and it refuses nothing this list accepts.

use tauri::ipc::Invoke;
use tauri::{Builder, Config, Runtime};

use crate::navigation_guards::{AppOrigins, navigation_plugin};
use crate::preview_host::MAIN;

/// The label of the popped-out diff's window, which the UI makes (`diffWindowApi.ts`).
pub const DIFF: &str = "diff";

/// Whether the webview labelled `label` shows the app's own UI.
pub fn is_app_webview(label: &str) -> bool {
    [MAIN, DIFF].contains(&label)
}

/// Registers the app's commands (`invoke_handler`) for its own webviews only, and the guard of
/// where each webview may navigate.
pub fn guard<R: Runtime>(
    builder: Builder<R>,
    invoke_handler: impl Fn(Invoke<R>) -> bool + Send + Sync + 'static,
    config: &Config,
) -> Builder<R> {
    builder
        .plugin(navigation_plugin(AppOrigins::of_this_build(config)))
        .invoke_handler(only_from_app_webviews(invoke_handler))
}

/// `invoke_handler`, refusing every call that does not come from a webview of the app's own.
fn only_from_app_webviews<R: Runtime>(
    invoke_handler: impl Fn(Invoke<R>) -> bool + Send + Sync + 'static,
) -> impl Fn(Invoke<R>) -> bool + Send + Sync + 'static {
    move |invoke| {
        let webview = invoke.message.webview_ref().label();
        if is_app_webview(webview) {
            return invoke_handler(invoke);
        }
        let command = invoke.message.command();
        tracing::warn!(webview, command, "an app command was refused to a webview");
        let reason = format!("{command} is not allowed from this webview");
        invoke.resolver.reject(reason);
        true
    }
}
