//! Builds the Agents module: the in-memory subagent repository, the JSONL transcript reader, the
//! `notify` transcript watcher, the session worktrees (Session and Project modules), the stall
//! thresholds (Settings module) and every handler. The composition root manages
//! `AgentHandlers` as Tauri state, registers `ui_events()`, then (once the app is set up) calls
//! `start_event_handlers` with the activity source, `forget_closed_sessions` and
//! `end_stopped_sessions` with the Session module's bus, `forward_events_to_ui`,
//! `notify_silent_agents` and `start_stall_detection` (keeping the returned job until exit).
//! Subagent events are published on the module's own bus; other modules subscribe to
//! `events()`.
//! The subscribers run on the current Tokio runtime (the app enters Tauri's first); outside
//! one, they are refused (`SharedError::NoAsyncRuntime`).
//!
//! With the `test-support` feature (tests only, enabled from `[dev-dependencies]`), the ports
//! have test defaults (`AgentPorts::with_defaults`) and the commands only the module's own event
//! handlers and job send are exported.

use std::io;
use std::sync::Arc;
use std::time::Duration;

use projects::wiring::ProjectHandlers;
use providers::ActivitySource;
use sessions::wiring::SessionHandlers;
use sessions::{AttentionNotifier, SessionEvent};
use settings::wiring::SettingsHandlers;
use shared::{BroadcastEventBus, Clock, EventBus, SharedError};
use tauri::{AppHandle, Runtime};
use tauri_specta::{Events, collect_events};

use crate::application::commands::unwatch_all_agent_transcripts_command::UnwatchAllAgentTranscriptsCommand;
use crate::application::handlers::detect_stalled_agents_handler::DetectStalledAgentsHandler;
use crate::application::handlers::dismiss_agent_handler::DismissAgentHandler;
use crate::application::handlers::dismiss_finished_agents_handler::DismissFinishedAgentsHandler;
use crate::application::handlers::end_session_agents_handler::EndSessionAgentsHandler;
use crate::application::handlers::find_session_agents_handler::FindSessionAgentsHandler;
use crate::application::handlers::forget_session_agents_handler::ForgetSessionAgentsHandler;
use crate::application::handlers::mark_waiting_agents_handler::MarkWaitingAgentsHandler;
use crate::application::handlers::notify_silent_agent_handler::NotifySilentAgentHandler;
use crate::application::handlers::read_agent_transcript_handler::ReadAgentTranscriptHandler;
use crate::application::handlers::record_agent_activity_handler::RecordAgentActivityHandler;
use crate::application::handlers::set_agent_notification_texts_handler::SetAgentNotificationTextsHandler;
use crate::application::handlers::unwatch_agent_transcript_handler::UnwatchAgentTranscriptHandler;
use crate::application::handlers::unwatch_all_agent_transcripts_handler::UnwatchAllAgentTranscriptsHandler;
use crate::application::handlers::watch_agent_transcript_handler::WatchAgentTranscriptHandler;
use crate::application::ports::agent_transcript_reader::AgentTranscriptReader;
use crate::application::ports::agent_transcript_watcher::AgentTranscriptWatcher;
use crate::application::ports::session_worktrees::SessionWorktrees;
use crate::application::ports::silence_notifier::SilenceNotifier;
use crate::application::ports::stall_thresholds_source::StallThresholdsSource;
use crate::application::services::agent_notification_settings::AgentNotificationSettings;
use crate::application::services::agent_runs::AgentRuns;
use crate::application::services::transcript_watches::TranscriptWatches;
use crate::domain::events::agent_event::AgentEvent;
#[cfg(any(test, feature = "test-support"))]
use crate::domain::types::stall_thresholds::StallThresholds;
use crate::infrastructure::jobs::stall_detection_job::StallDetectionJob;
use crate::infrastructure::repositories::in_memory_session_agents_repository::InMemorySessionAgentsRepository;
#[cfg(any(test, feature = "test-support"))]
use crate::infrastructure::services::fixed_stall_thresholds::FixedStallThresholds;
use crate::infrastructure::services::jsonl_agent_transcript_reader::JsonlAgentTranscriptReader;
use crate::infrastructure::services::module_session_worktrees::ModuleSessionWorktrees;
use crate::infrastructure::services::module_silence_notifier::ModuleSilenceNotifier;
use crate::infrastructure::services::module_stall_thresholds::ModuleStallThresholds;
#[cfg(any(test, feature = "test-support"))]
use crate::infrastructure::services::no_session_worktrees::NoSessionWorktrees;
use crate::infrastructure::services::notify_agent_transcript_watcher::NotifyAgentTranscriptWatcher;
use crate::presentation::event_handlers::on_activity_reported;
use crate::presentation::event_handlers::on_agent_went_silent;
use crate::presentation::event_handlers::on_session_closed;
use crate::presentation::event_handlers::on_session_stopped;
use crate::presentation::gateways::agents_changed_event::AgentsChangedEvent;
use crate::presentation::gateways::agents_changed_gateway;

/// How often running subagents are checked for stalls and silences.
pub const STALL_CHECK_EVERY: Duration = Duration::from_secs(15);

/// The module's use cases, ready to call from entry points (Tauri commands, event handlers,
/// the stall job).
#[derive(Clone)]
pub struct AgentHandlers {
    pub record_agent_activity: RecordAgentActivityHandler,
    pub detect_stalled_agents: DetectStalledAgentsHandler,
    /// The Inbox module tells which subagents wait for the user.
    pub mark_waiting_agents: MarkWaitingAgentsHandler,
    pub find_session_agents: FindSessionAgentsHandler,
    pub dismiss_agent: DismissAgentHandler,
    pub dismiss_finished_agents: DismissFinishedAgentsHandler,
    pub read_agent_transcript: ReadAgentTranscriptHandler,
    pub watch_agent_transcript: WatchAgentTranscriptHandler,
    pub unwatch_agent_transcript: UnwatchAgentTranscriptHandler,
    /// The app's exit stops every transcript watch.
    pub unwatch_all_agent_transcripts: UnwatchAllAgentTranscriptsHandler,
    pub set_agent_notification_texts: SetAgentNotificationTextsHandler,
    pub forget_session_agents: ForgetSessionAgentsHandler,
    pub end_session_agents: EndSessionAgentsHandler,
    notification_settings: AgentNotificationSettings,
    clock: Arc<dyn Clock>,
    runs: AgentRuns,
    events: Arc<dyn EventBus<AgentEvent>>,
}

/// Every port of the module: the transcripts (read and followed), the worktrees of each
/// session, the stall thresholds, the clock and where subagent events are published
/// (`AgentHandlers::new` passes the real ones and the module's own bus; the tests pass fakes).
pub struct AgentPorts {
    pub transcripts: Arc<dyn AgentTranscriptReader>,
    pub watcher: Arc<dyn AgentTranscriptWatcher>,
    pub worktrees: Arc<dyn SessionWorktrees>,
    pub thresholds: Arc<dyn StallThresholdsSource>,
    pub clock: Arc<dyn Clock>,
    pub events: Arc<dyn EventBus<AgentEvent>>,
}

#[cfg(any(test, feature = "test-support"))]
impl AgentPorts {
    /// Test defaults around the given ports: no session's worktrees are known (subagents get no
    /// active worktree) and the thresholds are the built-in ones.
    pub fn with_defaults(
        transcripts: Arc<dyn AgentTranscriptReader>,
        watcher: Arc<dyn AgentTranscriptWatcher>,
        clock: Arc<dyn Clock>,
        events: Arc<dyn EventBus<AgentEvent>>,
    ) -> Self {
        Self {
            transcripts,
            watcher,
            worktrees: Arc::new(NoSessionWorktrees),
            thresholds: Arc::new(FixedStallThresholds(StallThresholds::DEFAULT)),
            clock,
            events,
        }
    }
}

impl AgentHandlers {
    /// Production: transcripts read from disk and followed with `notify`; subagents' tool calls
    /// attributed to the worktrees of their session's project (Session and Project modules);
    /// subagents flagged with the thresholds of Settings → General, read on every use (a change
    /// applies at once). Events are published on a bus of the module's own (`events()`).
    pub fn new(
        sessions: SessionHandlers,
        projects: ProjectHandlers,
        settings: &SettingsHandlers,
        clock: Arc<dyn Clock>,
    ) -> Self {
        Self::build(AgentPorts {
            transcripts: transcript_reader(),
            watcher: transcript_watcher(NotifyAgentTranscriptWatcher::POLL_EVERY),
            worktrees: Arc::new(ModuleSessionWorktrees::new(sessions, projects)),
            thresholds: stall_thresholds(settings),
            clock,
            events: Arc::new(BroadcastEventBus::<AgentEvent>::default()),
        })
    }

    /// Builds every handler, once, on `ports`.
    pub fn build(ports: AgentPorts) -> Self {
        let AgentPorts {
            transcripts,
            watcher,
            worktrees,
            thresholds,
            clock,
            events,
        } = ports;
        let runs = AgentRuns::new(
            Arc::new(InMemorySessionAgentsRepository::default()),
            clock.clone(),
            events.clone(),
            thresholds,
        );
        let watches = TranscriptWatches::default();
        let notification_settings = AgentNotificationSettings::default();
        Self {
            record_agent_activity: RecordAgentActivityHandler::new(
                runs.clone(),
                transcripts.clone(),
                worktrees,
            ),
            detect_stalled_agents: DetectStalledAgentsHandler::new(
                runs.clone(),
                transcripts.clone(),
            ),
            mark_waiting_agents: MarkWaitingAgentsHandler::new(runs.clone()),
            find_session_agents: FindSessionAgentsHandler::new(runs.clone()),
            dismiss_agent: DismissAgentHandler::new(runs.clone()),
            dismiss_finished_agents: DismissFinishedAgentsHandler::new(runs.clone()),
            read_agent_transcript: ReadAgentTranscriptHandler::new(runs.clone(), transcripts),
            watch_agent_transcript: WatchAgentTranscriptHandler::new(
                runs.clone(),
                watcher,
                watches.clone(),
            ),
            unwatch_agent_transcript: UnwatchAgentTranscriptHandler::new(watches.clone()),
            unwatch_all_agent_transcripts: UnwatchAllAgentTranscriptsHandler::new(watches.clone()),
            forget_session_agents: ForgetSessionAgentsHandler::new(runs.clone(), watches),
            end_session_agents: EndSessionAgentsHandler::new(runs.clone()),
            set_agent_notification_texts: SetAgentNotificationTextsHandler::new(
                notification_settings.clone(),
            ),
            notification_settings,
            clock,
            runs,
            events,
        }
    }

    /// Where subagent events are published (subscribe to follow the subagents).
    pub fn events(&self) -> &dyn EventBus<AgentEvent> {
        self.events.as_ref()
    }

    /// Subscribes now and records every session's reported activity from then on. Call once,
    /// before any session starts.
    ///
    /// # Errors
    ///
    /// `NoAsyncRuntime` when called outside an async runtime (the subscribers run on its blocking
    /// pool).
    pub fn start_event_handlers(&self, activity: &dyn ActivitySource) -> Result<(), SharedError> {
        on_activity_reported::start(
            activity.subscribe(),
            self.record_agent_activity.clone(),
            self.detect_stalled_agents.clone(),
        )?;
        Ok(())
    }

    /// Subscribes now and drops a session's subagents when it closes (`session_events`: the
    /// Session module's bus). Call once, before any session closes.
    ///
    /// # Errors
    ///
    /// `NoAsyncRuntime` when called outside an async runtime (the subscribers run on its blocking
    /// pool).
    pub fn forget_closed_sessions(
        &self,
        session_events: &dyn EventBus<SessionEvent>,
    ) -> Result<(), SharedError> {
        on_session_closed::start(
            session_events.subscribe(),
            self.forget_session_agents.clone(),
        )?;
        Ok(())
    }

    /// Subscribes now and ends a session's running subagents when its CLI stops (exits,
    /// fails, is interrupted or restarts; `session_events`: the Session module's bus). Call
    /// once, before any session starts.
    ///
    /// # Errors
    ///
    /// `NoAsyncRuntime` when called outside an async runtime (the subscribers run on its blocking
    /// pool).
    pub fn end_stopped_sessions(
        &self,
        session_events: &dyn EventBus<SessionEvent>,
    ) -> Result<(), SharedError> {
        on_session_stopped::start(session_events.subscribe(), self.end_session_agents.clone())?;
        Ok(())
    }

    /// Shows an OS notification when a subagent goes silent (once the UI set the texts), through
    /// the app's one OS notifier (the Session module's; its plugin registered by the caller).
    ///
    /// # Errors
    ///
    /// `NoAsyncRuntime` when called outside an async runtime (the subscribers run on its blocking
    /// pool).
    pub fn notify_silent_agents<R: Runtime>(&self, app: &AppHandle<R>) -> Result<(), SharedError> {
        self.notify_silent_agents_with(silence_notifier(::sessions::wiring::os_notifier(app)))
    }

    /// `notify_silent_agents` through any `SilenceNotifier` (tests use a fake).
    ///
    /// # Errors
    ///
    /// `NoAsyncRuntime` when called outside an async runtime (the subscribers run on its blocking
    /// pool).
    pub fn notify_silent_agents_with(
        &self,
        notifier: Arc<dyn SilenceNotifier>,
    ) -> Result<(), SharedError> {
        on_agent_went_silent::start(
            self.events.subscribe(),
            self.notify_silent_agent_with(notifier),
        )?;
        Ok(())
    }

    /// The `NotifySilentAgent` use case with `notifier` (`notify_silent_agents` runs it on
    /// every silence; tests call it directly).
    pub fn notify_silent_agent_with(
        &self,
        notifier: Arc<dyn SilenceNotifier>,
    ) -> NotifySilentAgentHandler {
        NotifySilentAgentHandler::new(
            self.notification_settings.clone(),
            notifier,
            self.clock.clone(),
            self.runs.clone(),
        )
    }

    /// Checks running subagents every `every` until the returned job stops (or is dropped).
    ///
    /// # Errors
    ///
    /// The OS error when the job's thread cannot be started.
    pub fn start_stall_detection(&self, every: Duration) -> io::Result<StallDetection> {
        StallDetectionJob::start(self.detect_stalled_agents.clone(), every)
            .map(|job| StallDetection { job })
    }

    /// A (re)loaded page follows no transcript: the previous page's watches stop.
    pub fn release_page(&self) {
        let transcripts = self
            .unwatch_all_agent_transcripts
            .handle(UnwatchAllAgentTranscriptsCommand);
        tracing::info!(transcripts, "transcript watches stopped");
    }

    /// The app's exit: no transcript stays watched (the stall detection is its own job).
    pub fn shutdown(&self) {
        self.release_page();
    }
}

/// The running stall-detection job.
pub struct StallDetection {
    job: StallDetectionJob,
}

impl StallDetection {
    /// Ends the job and waits for it. Idempotent.
    pub fn stop(&self) {
        self.job.stop();
    }
}

/// The stall thresholds of Settings → General (`settings`), read on every use; settings that
/// cannot be read give the built-in thresholds.
pub fn stall_thresholds(settings: &SettingsHandlers) -> Arc<dyn StallThresholdsSource> {
    Arc::new(ModuleStallThresholds::new(settings.clone()))
}

/// The production transcript reader (Claude's JSONL files).
pub fn transcript_reader() -> Arc<dyn AgentTranscriptReader> {
    Arc::new(JsonlAgentTranscriptReader)
}

/// The `SilenceNotifier` over the Session module's OS notifier (`notifier`): a silent subagent's
/// notification is its session's, and a click activates that session.
pub fn silence_notifier(notifier: Arc<dyn AttentionNotifier>) -> Arc<dyn SilenceNotifier> {
    Arc::new(ModuleSilenceNotifier::new(notifier))
}

/// The production transcript watcher (`notify`, plus a read every `poll_every`).
pub fn transcript_watcher(poll_every: Duration) -> Arc<dyn AgentTranscriptWatcher> {
    Arc::new(NotifyAgentTranscriptWatcher::new(poll_every))
}

/// The module's typed Tauri events, for `tauri_specta::Builder::events`.
pub fn ui_events() -> Events {
    collect_events![AgentsChangedEvent]
}

/// Forwards subagent events from the bus to the UI. Call after `mount_events`.
///
/// # Errors
///
/// `NoAsyncRuntime` when called outside an async runtime.
pub fn forward_events_to_ui<R: Runtime>(
    app: &AppHandle<R>,
    handlers: &AgentHandlers,
) -> Result<(), SharedError> {
    agents_changed_gateway::start(app.clone(), handlers.events.subscribe())?;
    Ok(())
}
