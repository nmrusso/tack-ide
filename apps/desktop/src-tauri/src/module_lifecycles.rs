//! Each module's `AppModule`: what it starts once the app is set up (its event handlers on the
//! buses of the modules it follows, the forwarding of its own events to the UI, its jobs), what
//! a (re)loaded page releases and what the exit stops. What to release or stop is the module's
//! own (`release_page`, `shutdown` in its `wiring`); this only wires the modules together: a
//! bus is its module's (`TerminalHandlers::exits`, `SessionHandlers::events`…).
//!
//! `Self::shutdown(self)` and the like call the module's own method of that name (its
//! `wiring`): an inherent method is found before the trait's.

use std::error::Error;

use agents::wiring::{AgentHandlers, StallDetection};
use assist::wiring::AssistHandlers;
use catalog::wiring::CatalogHandlers;
use changes::wiring::ChangesHandlers;
use documents::wiring::DocumentHandlers;
use files::wiring::FileHandlers;
use inbox::wiring::InboxHandlers;
use language::wiring::{LanguageHandlers, UnusedServerCheck};
use projects::wiring::ProjectHandlers;
use providers::wiring::ProviderHandlers;
use pulls::wiring::{PullHandlers, PullRequestPolling};
use resources::wiring::{ResourceHandlers, ResourceSampling};
use reviews::wiring::ReviewHandlers;
use runs::wiring::RunHandlers;
use sessions::wiring::{SessionHandlers, SessionLocationPolling, SessionOutputTracking};
use settings::wiring::SettingsHandlers;
use tauri::{AppHandle, Manager, Runtime, State};
use terminals::wiring::TerminalHandlers;
use workflows::wiring::WorkflowHandlers;

use crate::activity::Activity;
use crate::app_module::{AppJob, AppModule, StartResult, keep_job, stop_job};
use crate::preview_host;

/// The open projects' worktrees, listed and kept fresh by a watcher (work attribution, the UI's
/// worktree list).
impl<R: Runtime> AppModule<R> for ProjectHandlers {
    fn start(&self, app: &AppHandle<R>) -> StartResult {
        self.start_worktree_watching()?;
        projects::wiring::forward_events_to_ui(app, self)?;
        Ok(())
    }

    fn shutdown(&self) {
        Self::shutdown(self);
    }
}

/// Session status from the terminals, the hooks and the output; OS notifications when a session
/// needs the user (the notification plugin is registered before any module starts).
impl<R: Runtime> AppModule<R> for SessionHandlers {
    fn start(&self, app: &AppHandle<R>) -> StartResult {
        self.start_event_handlers(
            module::<R, TerminalHandlers>(app)?.exits(),
            module::<R, ProjectHandlers>(app)?.closed(),
        )?;
        sessions::wiring::forward_events_to_ui(app, self)?;
        self.start_activity_tracking(activity(app)?.source())?;
        keep_job(
            app,
            self.start_output_tracking(sessions::wiring::OUTPUT_POLL),
            "session output tracking",
        );
        // Codex reports no folder with every step: it is read from its process.
        keep_job(
            app,
            self.start_location_polling(sessions::wiring::LOCATION_POLL),
            "session location polling",
        );
        self.start_attention_notifications(app)?;
        Ok(())
    }

    fn release_page(&self) {
        Self::release_page(self);
    }

    /// The jobs first: no status change lands after the sessions are interrupted.
    fn stop_jobs(app: &AppHandle<R>) {
        stop_job::<R, SessionOutputTracking>(app);
        stop_job::<R, SessionLocationPolling>(app);
    }

    fn shutdown(&self) {
        Self::shutdown(self);
    }
}

impl<R: Runtime> AppModule<R> for TerminalHandlers {
    fn start(&self, app: &AppHandle<R>) -> StartResult {
        terminals::wiring::forward_events_to_ui(app, self)?;
        Ok(())
    }

    fn shutdown(&self) {
        Self::shutdown(self);
    }
}

/// Nothing runs on its own: providers are asked when a session starts.
impl<R: Runtime> AppModule<R> for ProviderHandlers {}

/// Servers whose documents all closed stop once their grace runs out (a job); those that run
/// workspace code stop when their folder is no longer trusted.
impl<R: Runtime> AppModule<R> for LanguageHandlers {
    fn start(&self, app: &AppHandle<R>) -> StartResult {
        let projects = module::<R, ProjectHandlers>(app)?;
        self.follow_trust_changes(
            projects.trust_changed(),
            projects.opened(),
            projects.closed(),
        )?;
        keep_job(
            app,
            self.start_unused_server_check(),
            "unused language server check",
        );
        Ok(())
    }

    fn release_page(&self) {
        Self::release_page(self);
    }

    fn stop_jobs(app: &AppHandle<R>) {
        stop_job::<R, UnusedServerCheck>(app);
    }

    fn shutdown(&self) {
        Self::shutdown(self);
    }
}

/// Subagents of every session: hooks → runs, closed and stopped sessions, silent subagents
/// notified, stalls detected.
impl<R: Runtime> AppModule<R> for AgentHandlers {
    fn start(&self, app: &AppHandle<R>) -> StartResult {
        let sessions = module::<R, SessionHandlers>(app)?;
        self.start_event_handlers(activity(app)?.source().as_ref())?;
        // A closed session drops its subagents; a session whose CLI stopped ends them.
        self.forget_closed_sessions(sessions.events())?;
        self.end_stopped_sessions(sessions.events())?;
        agents::wiring::forward_events_to_ui(app, self)?;
        self.notify_silent_agents(app)?;
        keep_job(
            app,
            self.start_stall_detection(agents::wiring::STALL_CHECK_EVERY),
            "subagent stall detection",
        );
        Ok(())
    }

    fn release_page(&self) {
        Self::release_page(self);
    }

    fn stop_jobs(app: &AppHandle<R>) {
        stop_job::<R, StallDetection>(app);
    }

    fn shutdown(&self) {
        Self::shutdown(self);
    }
}

/// Requests from the hooks, Codex sessions waiting, closed sessions dropped, subagents' requests
/// notified by the system.
impl<R: Runtime> AppModule<R> for InboxHandlers {
    fn start(&self, app: &AppHandle<R>) -> StartResult {
        self.start_event_handlers(activity(app)?.source().as_ref())?;
        let sessions = module::<R, SessionHandlers>(app)?;
        self.track_sessions(sessions.events())?;
        self.notify_subagent_requests(
            sessions.inner().clone(),
            sessions::wiring::os_notifier(app),
        )?;
        inbox::wiring::forward_events_to_ui(app, self)?;
        Ok(())
    }
}

/// Settings changes reach the UI (terminals and shortcuts apply them live).
impl<R: Runtime> AppModule<R> for SettingsHandlers {
    fn start(&self, app: &AppHandle<R>) -> StartResult {
        settings::wiring::forward_events_to_ui(app, self)?;
        Ok(())
    }
}

impl<R: Runtime> AppModule<R> for FileHandlers {
    fn start(&self, app: &AppHandle<R>) -> StartResult {
        files::wiring::forward_events_to_ui(app, self)?;
        Ok(())
    }

    fn release_page(&self) {
        Self::release_page(self);
    }

    fn shutdown(&self) {
        Self::shutdown(self);
    }
}

/// Files changing in a worktree whose changes are shown refresh them (with its index, HEAD and
/// refs, which the module watches itself).
impl<R: Runtime> AppModule<R> for ChangesHandlers {
    fn start(&self, app: &AppHandle<R>) -> StartResult {
        changes::wiring::forward_events_to_ui(app, self)?;
        self.start_event_handlers(module::<R, FileHandlers>(app)?.changes())?;
        Ok(())
    }

    fn release_page(&self) {
        Self::release_page(self);
    }

    fn shutdown(&self) {
        Self::shutdown(self);
    }
}

impl<R: Runtime> AppModule<R> for WorkflowHandlers {
    fn start(&self, app: &AppHandle<R>) -> StartResult {
        workflows::wiring::forward_events_to_ui(app, self)?;
        Ok(())
    }

    fn release_page(&self) {
        Self::release_page(self);
    }

    fn shutdown(&self) {
        Self::shutdown(self);
    }
}

/// Review comments follow their lines when a shown worktree's changes are updated.
impl<R: Runtime> AppModule<R> for ReviewHandlers {
    fn start(&self, app: &AppHandle<R>) -> StartResult {
        self.start_event_handlers(module::<R, ChangesHandlers>(app)?.updated())?;
        reviews::wiring::forward_events_to_ui(app, self)?;
        Ok(())
    }
}

/// Sessions and subagents moving re-sync the tracked worktrees; the job tracks where work is
/// now, then refreshes what is due (refs changes, every minute).
impl<R: Runtime> AppModule<R> for PullHandlers {
    fn start(&self, app: &AppHandle<R>) -> StartResult {
        self.start_event_handlers(
            module::<R, SessionHandlers>(app)?.events(),
            module::<R, AgentHandlers>(app)?.events(),
        )?;
        pulls::wiring::forward_events_to_ui(app, self)?;
        keep_job(
            app,
            self.start_polling(pulls::wiring::POLL_TICK),
            "pull request polling",
        );
        Ok(())
    }

    fn stop_jobs(app: &AppHandle<R>) {
        stop_job::<R, PullRequestPolling>(app);
    }
}

impl<R: Runtime> AppModule<R> for CatalogHandlers {
    fn start(&self, app: &AppHandle<R>) -> StartResult {
        catalog::wiring::forward_events_to_ui(app, self)?;
        Ok(())
    }

    fn release_page(&self) {
        Self::release_page(self);
    }

    fn shutdown(&self) {
        Self::shutdown(self);
    }
}

/// The code assistant's progress reaches the editor.
impl<R: Runtime> AppModule<R> for AssistHandlers {
    fn start(&self, app: &AppHandle<R>) -> StartResult {
        assist::wiring::forward_events_to_ui(app, self)?;
        Ok(())
    }

    fn release_page(&self) {
        Self::release_page(self);
    }

    fn shutdown(&self) {
        Self::shutdown(self);
    }
}

/// Resource samples, only while the UI watches (the button's total, the popover).
impl<R: Runtime> AppModule<R> for ResourceHandlers {
    fn start(&self, app: &AppHandle<R>) -> StartResult {
        resources::wiring::forward_events_to_ui(app, self)?;
        keep_job(app, self.start_sampling(), "resource sampling");
        Ok(())
    }

    fn release_page(&self) {
        Self::release_page(self);
    }

    fn stop_jobs(app: &AppHandle<R>) {
        stop_job::<R, ResourceSampling>(app);
    }
}

/// Runs end with their terminals; their changes and the previews' reports reach the app's page.
impl<R: Runtime> AppModule<R> for RunHandlers {
    fn start(&self, app: &AppHandle<R>) -> StartResult {
        self.start_event_handlers(module::<R, TerminalHandlers>(app)?.exits())?;
        runs::wiring::forward_events_to_ui(app, self, preview_host::MAIN)?;
        Ok(())
    }

    fn release_page(&self) {
        Self::release_page(self);
    }
}

/// The documents of each session: what the CLIs report, what changes where a Codex session works,
/// the sessions that are gone.
impl<R: Runtime> AppModule<R> for DocumentHandlers {
    fn start(&self, app: &AppHandle<R>) -> StartResult {
        self.start_event_handlers(
            activity(app)?.source().as_ref(),
            module::<R, SessionHandlers>(app)?.events(),
            module::<R, FileHandlers>(app)?.changes(),
        )?;
        documents::wiring::forward_events_to_ui(app, self)?;
        Ok(())
    }

    fn shutdown(&self) {
        Self::shutdown(self);
    }
}

impl AppJob for SessionOutputTracking {
    fn stop(&self) {
        Self::stop(self);
    }
}

impl AppJob for SessionLocationPolling {
    fn stop(&self) {
        Self::stop(self);
    }
}

impl AppJob for StallDetection {
    fn stop(&self) {
        Self::stop(self);
    }
}

impl AppJob for PullRequestPolling {
    fn stop(&self) {
        Self::stop(self);
    }
}

impl AppJob for ResourceSampling {
    fn stop(&self) {
        Self::stop(self);
    }
}

impl AppJob for UnusedServerCheck {
    fn stop(&self) {
        Self::stop(self);
    }
}

/// Module `M` (managed by `build_modules`), whose buses another module follows.
fn module<R: Runtime, M: Send + Sync + 'static>(
    app: &AppHandle<R>,
) -> Result<State<'_, M>, Box<dyn Error>> {
    app.try_state::<M>()
        .ok_or_else(|| format!("{} is not built", std::any::type_name::<M>()).into())
}

/// The hook pipeline (managed by `build_modules`).
fn activity<R: Runtime>(app: &AppHandle<R>) -> Result<State<'_, Activity>, Box<dyn Error>> {
    app.try_state::<Activity>()
        .ok_or_else(|| "the hook pipeline is not built".into())
}
