//! A (re)loaded page starts with nothing: the webview that held the editor's documents, the
//! watched roots, the transcript and output channels is gone. When a page starts loading,
//! everything the previous page held is released (its new self asks again for what it shows):
//!
//! - language documents expire (servers whose documents are not opened again stop);
//! - the Files module's root watchers, the followed worktrees' changes, the Workflows module's
//!   artifact watchers, the Catalog module's folder watchers and the subagent transcript watches
//!   stop; the projects' worktree watches are the backend's, not
//!   the page's, and keep running (this runs on the first page load of every run too);
//! - the flow of every output channel closes, so no process waits for a page that is gone; the
//!   sessions' channels are released (the CLIs keep running, the new page attaches again);
//! - the code assistant's running requests are cancelled (nobody waits for their answer);
//! - nobody watches the resources any more (no sampling until the new page asks).
//! - the runs' previews close (the runs keep running; the page opens again what it shows).
//!
//! Each module releases its own (`AppModule::release_page`), in the modules' order; one that is
//! not built (some tests) has nothing to release.

use shared::OutputFlows;
use tauri::{AppHandle, Manager, Runtime};

use crate::app_modules::AppModules;

/// Releases what the previous page held. Call on `PageLoadEvent::Started`.
pub fn release_page_resources<R: Runtime>(handle: &AppHandle<R>) {
    close_output_flows(handle);
    AppModules::of_this_app().release_page(handle);
    tracing::info!("page (re)loaded: its resources released");
}

/// Nobody takes what the output channels carry any more (terminals, sessions, runs, language
/// servers): whatever waits for the page goes on, its output dropped.
pub fn close_output_flows<R: Runtime>(handle: &AppHandle<R>) {
    if let Some(flows) = handle.try_state::<OutputFlows>() {
        let closed = flows.close_all();
        tracing::debug!(closed, "output channels closed");
    }
}
