//! A module's part in the app's life, as the composition root drives it (`AppModules`): it
//! starts once the app is set up, releases what a page held when the page (re)loads, and shuts
//! down when the event loop ends.
//!
//! Implemented for each module's handlers (`module_lifecycles`); the module itself is the
//! managed state its commands use, looked up by `AppModules`.

use std::error::Error;

use tauri::{AppHandle, Manager, Runtime};

/// How a module's start went (`AppModule::start`): a failure fails the app's setup.
pub type StartResult = Result<(), Box<dyn Error>>;

/// One module's lifecycle. Every step but `start` is optional (nothing to release or stop).
pub trait AppModule<R: Runtime>: Send + Sync + 'static {
    /// Its event handlers, the forwarding of its events to the UI and its jobs (kept as managed
    /// state, see `stop_jobs`). Called once, after `mount_events`, inside the app's async
    /// runtime; a failure fails the app's setup.
    ///
    /// # Errors
    ///
    /// Whatever kept the module from starting (no async runtime, a plugin that did not load).
    fn start(&self, _app: &AppHandle<R>) -> StartResult {
        Ok(())
    }

    /// Releases what the app's page held (watchers, output channels, previews…): the page that
    /// (re)loads asks again for what it shows.
    fn release_page(&self) {}

    /// Leaves nothing behind when the app exits (processes, watchers, unsaved state). Blocking.
    fn shutdown(&self) {}

    /// Stops the jobs `start` keeps as managed state, before `shutdown`. Called even when the
    /// module itself is not managed (a job outlives nothing).
    fn stop_jobs(_app: &AppHandle<R>) {}
}

/// A job a module keeps running while the app is up (managed state), stopped at exit.
pub trait AppJob: Send + Sync + 'static {
    /// Ends the job and waits for a run under way. Idempotent.
    fn stop(&self);
}

/// Stops the managed `J`, when there is one (`AppModule::stop_jobs`).
pub fn stop_job<R: Runtime, J: AppJob>(app: &AppHandle<R>) {
    if let Some(job) = app.try_state::<J>() {
        job.stop();
    }
}

/// Keeps a job `start` launched as managed state until `stop_job` stops it; a job that could
/// not start is logged (`what` names it) and the app goes on without it.
pub fn keep_job<R: Runtime, J: AppJob>(app: &AppHandle<R>, job: std::io::Result<J>, what: &str) {
    match job {
        Ok(job) => {
            app.manage(job);
        }
        Err(error) => tracing::error!(%error, "{what} not started"),
    }
}
