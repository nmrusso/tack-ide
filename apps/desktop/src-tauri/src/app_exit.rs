//! How a run of the app ends: its process exit code, decided once the event loop returned, so
//! `run` can drop the log guard (the last lines reach the file) before the process exits.
//!
//! Tauri panics when `setup` returns an error, which skips that flush; so a failed setup is
//! remembered here (and the app asked to exit) instead of being returned to Tauri. Tauri creates
//! the windows of its configuration before `setup`: a failed setup hides them first, so no
//! window that looks usable (its commands would fail, their state not managed) is left showing
//! while the app exits. A failure the user must act on (the old build's folders could not move)
//! is also shown to them in a native dialog: a desktop launch has no stderr to read.
//!
//! On Windows an update the user installed is the next release's installer, which runs once the
//! app has shut down and its log is closed (`install_after_run`; the installer replaces the app's
//! files, and the process ends as it starts).

use std::error::Error;
use std::process::ExitCode;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, PoisonError};

use tauri::{AppHandle, Manager, Runtime};
use tauri_plugin_dialog::{Dialog, DialogExt, MessageDialogButtons, MessageDialogKind};

use crate::updater::UpdateInstaller;

/// The title of the dialog a failed setup shows.
const DIALOG_TITLE: &str = "Tack IDE";

/// What a failed setup ends (`AppHandle` in the app).
pub trait EndingApp {
    /// Hides every window of the app.
    fn hide_windows(&self);

    /// Asks the event loop to end with `code`.
    fn request_exit(&self, code: i32);

    /// Shows `message` to the user (one OK button) and asks the event loop to end with `code`
    /// once it is dismissed.
    fn tell_user_then_exit(&self, message: &str, code: i32);
}

impl<R: Runtime> EndingApp for AppHandle<R> {
    fn hide_windows(&self) {
        for (label, window) in self.windows() {
            if let Err(error) = window.hide() {
                tracing::warn!(%error, %label, "cannot hide a window of the app");
            }
        }
    }

    fn request_exit(&self, code: i32) {
        self.exit(code);
    }

    /// A native error dialog without a parent window (none is created when the old folders could
    /// not move). Not `blocking_show`: setup runs on the main thread, where the dialog is built,
    /// so waiting there would never let it open. The event loop runs, windowless, until it is
    /// dismissed. Without the dialog plugin, it just exits.
    fn tell_user_then_exit(&self, message: &str, code: i32) {
        if self.try_state::<Dialog<R>>().is_none() {
            tracing::warn!("no dialog plugin: the failure is not shown");
            self.exit(code);
            return;
        }
        let app = self.clone();
        self.dialog()
            .message(message)
            .title(DIALOG_TITLE)
            .kind(MessageDialogKind::Error)
            .buttons(MessageDialogButtons::Ok)
            .show(move |_| app.exit(code));
    }
}

/// Shared by `setup` (which reports its failure), the shutdown (which hands over an update's
/// installer) and `run` (which turns the run into a code, then runs the installer).
#[derive(Debug, Clone, Default)]
pub struct AppExit {
    setup_failed: Arc<AtomicBool>,
    installer: Arc<Mutex<Option<UpdateInstaller>>>,
}

impl AppExit {
    /// The shutdown is done: `installer` runs once the log is closed (Windows).
    pub fn install_after_run(&self, installer: UpdateInstaller) {
        *self
            .installer
            .lock()
            .unwrap_or_else(PoisonError::into_inner) = Some(installer);
    }

    /// The installer to run now that the app has shut down, if an update left one.
    pub fn take_installer(&self) -> Option<UpdateInstaller> {
        self.installer
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .take()
    }

    /// `setup` failed (logged here): the run fails whatever code the event loop ends with.
    pub fn setup_failed(&self, error: &dyn Error) {
        tracing::error!(%error, "the app failed to set up");
        eprintln!("tack-ide: {error}");
        self.setup_failed.store(true, Ordering::SeqCst);
    }

    /// `setup` failed (logged here): `app`'s windows are hidden and it is asked to exit; the run
    /// fails whatever code the event loop ends with.
    pub fn end_failed_setup(&self, app: &impl EndingApp, error: &dyn Error) {
        self.setup_failed(error);
        app.hide_windows();
        app.request_exit(1);
    }

    /// `setup` failed for a reason the user must act on (logged here): `app`'s windows are
    /// hidden, the message is shown to the user and the app exits once it is dismissed; the run
    /// fails whatever code the event loop ends with.
    pub fn end_failed_setup_telling_the_user(&self, app: &impl EndingApp, error: &dyn Error) {
        self.setup_failed(error);
        app.hide_windows();
        app.tell_user_then_exit(&error.to_string(), 1);
    }

    /// The exit code of a run that ended with `ran`: the event loop's code (a failure when it is
    /// not a valid process code, or when setup failed), or a failure when the app could not run.
    pub fn code(&self, ran: Result<i32, tauri::Error>) -> ExitCode {
        match ran {
            Err(error) => {
                tracing::error!(%error, "the app failed to run");
                eprintln!("tack-ide: {error}");
                ExitCode::FAILURE
            }
            Ok(_) if self.setup_failed.load(Ordering::SeqCst) => ExitCode::FAILURE,
            Ok(code) => u8::try_from(code).map_or(ExitCode::FAILURE, ExitCode::from),
        }
    }
}
