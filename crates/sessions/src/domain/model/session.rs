use std::path::{Path, PathBuf};

use projects::ProjectId;
use providers::{LaunchMode, LaunchOptions, ProviderKind};
use shared::{SessionId, Timestamp};

use crate::domain::events::provider_session_bound::ProviderSessionBound;
use crate::domain::events::session_attention_requested::SessionAttentionRequested;
use crate::domain::events::session_closed::SessionClosed;
use crate::domain::events::session_created::SessionCreated;
use crate::domain::events::session_location_changed::SessionLocationChanged;
use crate::domain::events::session_renamed::SessionRenamed;
use crate::domain::events::session_status_changed::SessionStatusChanged;
use crate::domain::events::session_suspended::SessionSuspended;
use crate::domain::events::session_work_context_changed::SessionWorkContextChanged;
use crate::domain::model::activity_tracking::ActivityTracking;
use crate::domain::model::provider_session_id::ProviderSessionId;
use crate::domain::model::session_name::SessionName;
use crate::domain::model::session_placement::SessionPlacement;
use crate::domain::model::session_set_entry::SessionSetEntry;
use crate::domain::types::activity_outcome::ActivityOutcome;
use crate::domain::types::activity_timings::ActivityTimings;
use crate::domain::types::attention_reason::AttentionReason;
use crate::domain::types::input_blocker::InputBlocker;
use crate::domain::types::input_delivery::InputDelivery;
use crate::domain::types::launch_failure::LaunchFailure;
use crate::domain::types::location_source::LocationSource;
use crate::domain::types::reported_activity::ReportedActivity;
use crate::domain::types::restore_blocker::RestoreBlocker;
use crate::domain::types::session_activity::SessionActivity;
use crate::domain::types::session_error::SessionError;
use crate::domain::types::session_launch::SessionLaunch;
use crate::domain::types::session_snapshot::SessionSnapshot;
use crate::domain::types::session_status::SessionStatus;
use crate::domain::types::session_suspension::SessionSuspension;
use crate::domain::types::status_update::StatusUpdate;
use crate::domain::types::terminal_attachment::TerminalAttachment;
use crate::domain::types::terminal_ref::TerminalRef;
use crate::domain::types::wait_reason::WaitReason;
use crate::domain::types::worktree_kind::WorktreeKind;

/// An agent session: a provider CLI (Claude, Codex) running in its own terminal at the root of
/// its project, under a name the user may give it.
///
/// Rules:
/// - A closed session changes no more: no rename, no restart, and status reports are ignored.
/// - Only reports from its current terminal change its status: a terminal it left behind
///   (restart) or never had cannot mark it exited.
/// - A restart starts a *new* CLI session (Claude gets a new `--session-id`).
/// - Quitting the app does not close a session: only the user does (`closed_at`). Quitting
///   interrupts the ones whose CLI is live — starting, running, working, waiting or idle —
///   (their terminal's exit is then ignored). A session read back from a previous run has no
///   terminal; if its CLI was live then, it is `Interrupted` now.
/// - An open session left by a previous run awaits restore: it can be resumed once (its CLI
///   session again, conversation included) or discarded (closed). Restarting it starts a new
///   CLI session instead. Without its CLI session id (a Codex session never bound) it cannot be
///   resumed.
/// - A Codex session launched in this run learns its CLI session id from its CLI's `notify`
///   (`thread-id`) or, as the fallback, its rollout file; discovery binds it once (another id is
///   refused), while what its own CLI reports always wins. A Claude session follows the id its
///   CLI reports when it starts a conversation (new after `/clear`). Each change is announced
///   (`ProviderSessionBound`).
/// - Where its agent works now (`current_cwd`) is the folder its CLI's main agent last reported
///   (a hook's `cwd`, never a subagent's or a fork's, or for Codex, whose hooks rarely come, its
///   process's folder); it is launched and resumed at `cwd`. What placed it there, and when, is
///   kept (`location_source`, `located_at`; all in its `SessionPlacement`): only its main
///   agent's own signals move it; created or restarted it is where it was launched, brought
///   back from a previous run or a set it is at its launch folder (whatever an older build had
///   attributed to it), and resuming it in this run keeps where its own agent had moved it (its
///   CLI's first report places it again).
/// - Its worktree (`active_worktree`) is the worktree of its project its main agent moved to
///   last; it changes only when the session itself moves into another one (a subagent's work
///   never changes it), and a restart forgets it.
/// - The worktree it works in (`work_worktree`, what its pull request is looked up by) is the
///   linked worktree its main agent last moved into: moving to its project's main worktree (its
///   hooks report the main checkout again, back and forth) or to a folder of no worktree keeps
///   it; moving into another linked worktree replaces it. Unlike its location it is saved: a
///   session read back from a previous run, or brought back from a set, still works in it
///   (restored at its launch folder), and so does a restarted or resumed one. Closing it drops
///   it.
///
/// Activity (what its agent does, TECHNICAL.md §3.5 Provider, Status):
/// - Only a running CLI has activity: reports for a session that is starting, exited, failed or
///   closed change nothing, and so do reports older than the last one applied.
/// - Reports (Claude hooks, Codex `notify`) set Working / Waiting / Idle. `Ended` marks it
///   exited (code 0, until its terminal's exit brings the real code), but only when the report
///   names its current CLI session (a restarted session ignores the old CLI's end).
/// - Output activity (the terminal printed, or stayed quiet) drives the status only while the
///   CLI does not report: always for Codex (its `notify` only says a turn ended), and for Claude
///   until its first hook. Printing → Working (never over a wait, nor right after a report: that
///   is the CLI redrawing); quiet for `quiet_before_idle` after working → Idle.
/// - Turning Waiting, or Idle after working at least `finished_after`, asks for the user's
///   attention.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Session {
    id: SessionId,
    project_id: ProjectId,
    provider: ProviderKind,
    name: Option<SessionName>,
    /// Where it is launched and where its agent works now; only its launch folder is saved.
    placement: SessionPlacement,
    /// The linked worktree of its project its main agent last moved into; saved.
    work_worktree: Option<PathBuf>,
    provider_session_id: Option<ProviderSessionId>,
    /// Whether the app saw a conversation in `provider_session_id`; saved.
    conversation_seen: bool,
    /// The CLI options it was created with; reused when it restarts or resumes.
    launch_options: LaunchOptions,
    status: SessionStatus,
    /// When its status last changed.
    status_since: Timestamp,
    /// The reports and output of its current CLI seen so far; a launch starts it over.
    activity: ActivityTracking,
    /// The terminal its CLI runs (or ran) in; `None` while starting.
    terminal: Option<TerminalRef>,
    /// Terminals it ran in before a restart: their exits are stale.
    retired_terminals: Vec<TerminalRef>,
    tab_order: u32,
    created_at: Timestamp,
    last_active_at: Timestamp,
    closed_at: Option<Timestamp>,
    /// Open and left by a previous run, not restored, restarted or discarded yet. Not saved.
    awaiting_restore: bool,
    /// When its CLI was last launched in this run (`Starting`); `None` for a session of a
    /// previous run not launched again. Not saved.
    launched_at: Option<Timestamp>,
    /// Whether its next (or current) launch starts a new CLI session or resumes its own.
    launch_mode: LaunchMode,
}

impl Session {
    /// A new session of `provider` in `cwd` (its project's root), `Starting`, named `name` (the
    /// user's, or `default_session_name`'s) and launched with `launch_options`. Providers that
    /// take a session id at launch get a fresh one. Refused when the options are another
    /// provider's.
    pub(crate) fn create(
        project_id: ProjectId,
        provider: ProviderKind,
        cwd: PathBuf,
        name: SessionName,
        launch_options: LaunchOptions,
        tab_order: u32,
        at: Timestamp,
    ) -> Result<(Self, SessionCreated), SessionError> {
        if launch_options.provider() != provider {
            return Err(SessionError::InvalidLaunchOptions(format!(
                "{} options for a {provider} session",
                launch_options.provider()
            )));
        }
        let session = Self {
            id: SessionId::new(),
            project_id,
            provider,
            name: Some(name),
            placement: SessionPlacement::launched(cwd, at),
            work_worktree: None,
            provider_session_id: ProviderSessionId::for_new_session(provider),
            conversation_seen: false,
            launch_options,
            status: SessionStatus::Starting,
            status_since: at,
            activity: ActivityTracking::new(),
            terminal: None,
            retired_terminals: Vec::new(),
            tab_order,
            created_at: at,
            last_active_at: at,
            closed_at: None,
            awaiting_restore: false,
            launched_at: Some(at),
            launch_mode: LaunchMode::New,
        };
        let created = SessionCreated {
            session: session.snapshot(),
        };
        Ok((session, created))
    }

    /// A session saved by a previous run of the app. Its terminal ended with that run: a
    /// session whose CLI was live (starting, running, working, waiting or idle; not closed) is
    /// `Interrupted`; any other status
    /// (exited with its code, failed with its message, already interrupted) is kept. An open
    /// one awaits restore.
    pub(crate) fn from_previous_run(snapshot: SessionSnapshot) -> Self {
        let status = if snapshot.status.is_live() && snapshot.closed_at.is_none() {
            SessionStatus::Interrupted
        } else {
            snapshot.status
        };
        Self {
            id: snapshot.id,
            project_id: snapshot.project_id,
            provider: snapshot.provider,
            name: snapshot.name,
            placement: SessionPlacement::restored(snapshot.cwd, snapshot.last_active_at),
            work_worktree: snapshot
                .work_worktree
                .filter(|_| snapshot.closed_at.is_none()),
            provider_session_id: snapshot.provider_session_id,
            conversation_seen: snapshot.conversation_seen,
            launch_options: snapshot.launch_options,
            status,
            status_since: snapshot.last_active_at,
            activity: ActivityTracking::new(),
            terminal: None,
            retired_terminals: Vec::new(),
            tab_order: snapshot.tab_order,
            created_at: snapshot.created_at,
            last_active_at: snapshot.last_active_at,
            closed_at: snapshot.closed_at,
            awaiting_restore: snapshot.closed_at.is_none(),
            launched_at: None,
            launch_mode: LaunchMode::New,
        }
    }

    /// Session `id` bringing back `entry` of a set of `project_id`, at `cwd` (the entry's
    /// folder, or its project's root when that is gone): open, nothing running it, awaiting
    /// restore like one a previous run left (`Interrupted`), with the entry's name, options and
    /// conversation. Resuming it continues that conversation; without one it can only be
    /// restarted (a new CLI session). `id` is the closed session the entry was saved from, so
    /// what is kept by session (its review comments) comes back with it, or a new id while that
    /// one is open. It works in the entry's worktree, as it did when the set was saved.
    pub(crate) fn from_set_entry(
        id: SessionId,
        project_id: ProjectId,
        entry: &SessionSetEntry,
        cwd: PathBuf,
        tab_order: u32,
        at: Timestamp,
    ) -> (Self, SessionCreated) {
        let session = Self::from_previous_run(SessionSnapshot {
            id,
            project_id,
            provider: entry.provider,
            name: entry.name.clone(),
            cwd,
            provider_session_id: entry.conversation_id.clone(),
            conversation_seen: entry.conversation_seen,
            launch_options: entry.launch_options.clone(),
            status: SessionStatus::Interrupted,
            tab_order,
            created_at: at,
            last_active_at: at,
            closed_at: None,
            work_worktree: entry.worktree.clone(),
        });
        let created = SessionCreated {
            session: session.snapshot(),
        };
        (session, created)
    }

    pub fn id(&self) -> SessionId {
        self.id
    }

    pub fn project_id(&self) -> ProjectId {
        self.project_id
    }

    pub fn provider(&self) -> ProviderKind {
        self.provider
    }

    pub fn name(&self) -> Option<&SessionName> {
        self.name.as_ref()
    }

    /// Where its CLI is launched and resumed.
    pub fn cwd(&self) -> &Path {
        self.placement.launch_cwd()
    }

    /// Where its agent works now: the folder its current CLI last reported (it may have moved
    /// to a worktree), else where it was launched (`cwd`, where it is resumed).
    pub fn current_cwd(&self) -> &Path {
        self.placement.current_cwd()
    }

    /// The worktree of its project its main agent last moved to; `None` until it moved into
    /// one.
    pub fn active_worktree(&self) -> Option<&Path> {
        self.placement.active_worktree()
    }

    /// The worktree it works in: the linked worktree of its project its main agent last moved
    /// into, kept while it works in the main one or in no worktree; `None` until it moved into
    /// one, and once closed.
    pub fn work_worktree(&self) -> Option<&Path> {
        self.work_worktree.as_deref()
    }

    /// What placed it where it works now (`current_cwd`).
    pub fn location_source(&self) -> &LocationSource {
        self.placement.source()
    }

    /// When it was placed where it works now.
    pub fn located_at(&self) -> Timestamp {
        self.placement.located_at()
    }

    /// Whether where its agent works is followed through its process's folder (Codex: its
    /// reports do not come with every step, unlike Claude's hooks), while its CLI runs.
    pub fn follows_process_directory(&self) -> bool {
        self.provider == ProviderKind::Codex && self.is_open() && self.is_running()
    }

    pub fn provider_session_id(&self) -> Option<&ProviderSessionId> {
        self.provider_session_id.as_ref()
    }

    /// Whether the app saw a conversation in the CLI session it resumes (`provider_session_id`): a
    /// turn started in it, or its CLI resumed it. `false` proves nothing: its CLI may not report
    /// (no hooks), or an older app saved it.
    pub fn conversation_seen(&self) -> bool {
        self.conversation_seen
    }

    /// The CLI options it is launched with.
    pub fn launch_options(&self) -> &LaunchOptions {
        &self.launch_options
    }

    pub fn status(&self) -> &SessionStatus {
        &self.status
    }

    pub fn terminal(&self) -> Option<&TerminalRef> {
        self.terminal.as_ref()
    }

    /// The terminal its CLI runs in right now, the one input and resizes go to: only while it is
    /// open and running (`None` while starting, after its CLI ended, or once closed).
    pub fn live_terminal(&self) -> Option<&TerminalRef> {
        self.terminal
            .as_ref()
            .filter(|_| self.is_open() && self.is_running())
    }

    /// Its CLI runs in `terminal` right now (`live_terminal`).
    pub fn runs_in(&self, terminal: &TerminalRef) -> bool {
        self.live_terminal() == Some(terminal)
    }

    pub fn tab_order(&self) -> u32 {
        self.tab_order
    }

    pub fn created_at(&self) -> Timestamp {
        self.created_at
    }

    pub fn last_active_at(&self) -> Timestamp {
        self.last_active_at
    }

    pub fn closed_at(&self) -> Option<Timestamp> {
        self.closed_at
    }

    /// What is kept of it between runs: everything but its terminal (and where its agent moved
    /// it: its launch folder is its `cwd`; only the worktree it works in is kept).
    pub fn snapshot(&self) -> SessionSnapshot {
        SessionSnapshot {
            id: self.id,
            project_id: self.project_id,
            provider: self.provider,
            name: self.name.clone(),
            cwd: self.cwd().to_path_buf(),
            provider_session_id: self.provider_session_id.clone(),
            conversation_seen: self.conversation_seen,
            launch_options: self.launch_options.clone(),
            status: self.status.clone(),
            tab_order: self.tab_order,
            created_at: self.created_at,
            last_active_at: self.last_active_at,
            closed_at: self.closed_at,
            work_worktree: self.work_worktree.clone(),
        }
    }

    pub fn is_open(&self) -> bool {
        self.closed_at.is_none()
    }

    pub fn is_closed(&self) -> bool {
        !self.is_open()
    }

    pub fn belongs_to(&self, project_id: ProjectId) -> bool {
        self.project_id == project_id
    }

    pub fn is_starting(&self) -> bool {
        matches!(self.status, SessionStatus::Starting)
    }

    /// Its CLI runs (whatever its agent is doing).
    pub fn is_running(&self) -> bool {
        self.status.is_running()
    }

    /// Its CLI is starting or runs.
    pub fn is_live(&self) -> bool {
        self.status.is_live()
    }

    pub fn is_working(&self) -> bool {
        matches!(self.status, SessionStatus::Working)
    }

    pub fn is_waiting_for_user(&self) -> bool {
        matches!(self.status, SessionStatus::Waiting { .. })
    }

    pub fn is_idle(&self) -> bool {
        matches!(self.status, SessionStatus::Idle)
    }

    /// When its status last changed.
    pub fn status_since(&self) -> Timestamp {
        self.status_since
    }

    pub fn has_exited(&self) -> bool {
        matches!(self.status, SessionStatus::Exited { .. })
    }

    pub fn has_failed(&self) -> bool {
        matches!(self.status, SessionStatus::Failed { .. })
    }

    /// Its CLI was live when the app quit; nothing runs it now.
    pub fn was_interrupted(&self) -> bool {
        matches!(self.status, SessionStatus::Interrupted)
    }

    /// Left open by a previous run and neither restored, restarted nor discarded yet.
    pub fn is_awaiting_restore(&self) -> bool {
        self.awaiting_restore && self.is_open()
    }

    /// When its CLI was last launched in this run.
    pub fn launched_at(&self) -> Option<Timestamp> {
        self.launched_at
    }

    /// Its CLI runs (or ran) in this run under an id the CLI chose and the app does not know
    /// yet (Codex): it must be discovered and bound to resume it later.
    pub fn needs_provider_session_id(&self) -> bool {
        self.is_open()
            && self.provider_session_id.is_none()
            && self.launched_at.is_some()
            && !self.has_failed()
    }

    /// Why it cannot be resumed now, from what it knows itself (its project's folder is checked
    /// by the caller); `None` when it can.
    pub fn restore_blocker(&self) -> Option<RestoreBlocker> {
        if !self.is_awaiting_restore() {
            Some(RestoreBlocker::NothingToRestore)
        } else if self.provider_session_id.is_none() {
            Some(RestoreBlocker::ProviderSessionUnknown)
        } else {
            None
        }
    }

    /// Whether its CLI can take a message now, the terminal to write it to and how the CLI takes
    /// it: right away, or queued while its agent works on a turn (Claude Code and Codex both
    /// queue what is typed meanwhile). A closed session takes none (`SessionClosed`); one whose
    /// CLI is not running, or whose agent waits for an answer to its own prompt (the message
    /// would answer it), refuses it (`InputRefused`).
    pub fn input_delivery(&self) -> Result<(TerminalRef, InputDelivery), SessionError> {
        self.ensure_open()?;
        let refused = |blocker| SessionError::InputRefused {
            session_id: self.id.to_string(),
            blocker,
        };
        let blocker = match &self.status {
            SessionStatus::Starting => Some(InputBlocker::Starting),
            SessionStatus::Exited { .. } => Some(InputBlocker::Exited),
            SessionStatus::Failed { .. } => Some(InputBlocker::Failed),
            SessionStatus::Interrupted => Some(InputBlocker::NotRunning),
            SessionStatus::Waiting { .. } => Some(InputBlocker::AwaitingAnswer),
            SessionStatus::Running | SessionStatus::Working | SessionStatus::Idle => None,
        };
        if let Some(blocker) = blocker {
            return Err(refused(blocker));
        }
        let terminal = self
            .live_terminal()
            .cloned()
            .ok_or_else(|| refused(InputBlocker::NotRunning))?;
        let delivery = if self.is_working() {
            InputDelivery::Queued
        } else {
            InputDelivery::Delivered
        };
        Ok((terminal, delivery))
    }

    /// What starting its CLI needs, in a terminal of `cols` × `rows`.
    pub(crate) fn launch(&self, cols: u16, rows: u16) -> SessionLaunch {
        SessionLaunch {
            session_id: self.id,
            mode: self.launch_mode,
            provider: self.provider,
            cwd: self.cwd().to_path_buf(),
            provider_session_id: self
                .provider_session_id
                .as_ref()
                .map(|id| id.as_str().to_owned()),
            conversation_seen: self.conversation_seen,
            name: self.name.as_ref().map(|name| name.as_str().to_owned()),
            options: self.launch_options.clone(),
            cols,
            rows,
        }
    }

    /// Gives it a new name; `None` when it already had that name.
    pub(crate) fn rename(
        &mut self,
        name: SessionName,
    ) -> Result<Option<SessionRenamed>, SessionError> {
        self.ensure_open()?;
        if self.name.as_ref() == Some(&name) {
            return Ok(None);
        }
        self.name = Some(name.clone());
        Ok(Some(SessionRenamed {
            session_id: self.id,
            name,
        }))
    }

    /// Its CLI was started in `terminal`.
    pub(crate) fn attach_terminal(
        &mut self,
        terminal: TerminalRef,
        at: Timestamp,
    ) -> TerminalAttachment {
        if self.is_closed() {
            return TerminalAttachment::Refused;
        }
        if self.terminal.as_ref() == Some(&terminal) {
            // Its exit was reported while the start was finishing.
            return TerminalAttachment::AlreadyExited;
        }
        if !self.is_starting() {
            return TerminalAttachment::Refused;
        }
        self.terminal = Some(terminal);
        match self.set_status(SessionStatus::Running, at) {
            Some(changed) => TerminalAttachment::Attached(changed),
            None => TerminalAttachment::Refused,
        }
    }

    /// Its CLI could not be started; `None` when it was not starting (or is closed).
    pub(crate) fn fail_launch(
        &mut self,
        failure: LaunchFailure,
        at: Timestamp,
    ) -> Option<SessionStatusChanged> {
        if self.is_closed() || !self.is_starting() {
            return None;
        }
        self.set_status(SessionStatus::Failed { failure }, at)
    }

    /// Gives a session without a name (one an older app saved) `name`; `None` when it has one.
    pub(crate) fn name_if_unnamed(&mut self, name: SessionName) -> Option<SessionRenamed> {
        if self.name.is_some() || self.is_closed() {
            return None;
        }
        self.name = Some(name.clone());
        Some(SessionRenamed {
            session_id: self.id,
            name,
        })
    }

    /// A status reported for it, by `reported_by` (its terminal) when the report comes from one.
    /// Ignored (`None`) when it is closed, when the status is the same, or when the report comes
    /// from a terminal that is not its current one. An exit reported while it is starting is its
    /// new terminal ending before the start finished: that terminal becomes its own.
    pub(crate) fn change_status(
        &mut self,
        status: SessionStatus,
        reported_by: Option<&TerminalRef>,
        at: Timestamp,
    ) -> Option<SessionStatusChanged> {
        if self.is_closed() {
            return None;
        }
        if let Some(reporter) = reported_by {
            if self.retired_terminals.contains(reporter) {
                return None;
            }
            match &self.terminal {
                Some(current) if current != reporter => return None,
                Some(_) => {}
                None if self.is_starting() && matches!(status, SessionStatus::Exited { .. }) => {
                    self.terminal = Some(reporter.clone());
                }
                None => return None,
            }
        }
        self.set_status(status, at)
    }

    /// Starts over: `Starting` again with a fresh provider session id. Returns the terminal to
    /// stop (when its CLI still runs) and the status change.
    pub(crate) fn restart(
        &mut self,
        at: Timestamp,
    ) -> Result<(Option<TerminalRef>, SessionStatusChanged), SessionError> {
        self.ensure_open()?;
        if self.is_starting() {
            return Err(SessionError::StillStarting(self.id.to_string()));
        }
        let still_running = self.is_running();
        let previous = self.terminal.take();
        if let Some(previous) = &previous {
            self.retired_terminals.push(previous.clone());
        }
        self.follow(ProviderSessionId::for_new_session(self.provider));
        self.status = SessionStatus::Starting;
        self.status_since = at;
        self.last_active_at = at;
        self.awaiting_restore = false;
        self.launched_at = Some(at);
        self.launch_mode = LaunchMode::New;
        // The new CLI starts over; reports of the old one (received until now) are stale.
        self.activity = ActivityTracking::since_launch(at);
        self.placement.relaunch(at);
        let changed = SessionStatusChanged {
            session_id: self.id,
            status: SessionStatus::Starting,
            terminal: None,
        };
        Ok((previous.filter(|_| still_running), changed))
    }

    /// Closes it; `None` when it was already closed. Returns the terminal to stop when its CLI
    /// may still run.
    pub(crate) fn close(&mut self, at: Timestamp) -> Option<(SessionClosed, Option<TerminalRef>)> {
        if self.is_closed() {
            return None;
        }
        self.closed_at = Some(at);
        self.awaiting_restore = false;
        self.work_worktree = None;
        let to_stop = self.terminal.clone().filter(|_| self.is_running());
        Some((
            SessionClosed {
                session_id: self.id,
                project_id: self.project_id,
            },
            to_stop,
        ))
    }

    /// Resumes the CLI session it had in a previous run: `Starting` again with the same CLI
    /// session id, its launch a resume. Refused (nothing changed) when it is closed or
    /// `restore_blocker` says why not.
    pub(crate) fn resume(&mut self, at: Timestamp) -> Result<SessionStatusChanged, SessionError> {
        self.ensure_open()?;
        if let Some(reason) = self.restore_blocker() {
            return Err(SessionError::NotRestorable {
                session_id: self.id.to_string(),
                reason,
            });
        }
        self.status = SessionStatus::Starting;
        self.status_since = at;
        self.last_active_at = at;
        self.awaiting_restore = false;
        self.launched_at = Some(at);
        self.launch_mode = LaunchMode::Resume;
        self.placement.resume(at);
        // Its CLI starts again: nothing it reported before counts.
        self.activity = ActivityTracking::since_launch(at);
        Ok(SessionStatusChanged {
            session_id: self.id,
            status: SessionStatus::Starting,
            terminal: None,
        })
    }

    /// Closes a session awaiting restore that the user chose not to restore. Nothing runs it,
    /// so there is no terminal to stop.
    pub(crate) fn discard(&mut self, at: Timestamp) -> Result<SessionClosed, SessionError> {
        self.ensure_open()?;
        if !self.is_awaiting_restore() {
            return Err(SessionError::NotRestorable {
                session_id: self.id.to_string(),
                reason: RestoreBlocker::NothingToRestore,
            });
        }
        let (closed, _) = self
            .close(at)
            .ok_or_else(|| SessionError::SessionClosed(self.id.to_string()))?;
        Ok(closed)
    }

    /// The id its CLI gave its own session (discovered, Codex); `None` when it already had
    /// that one. Refused when it is closed or already has another.
    pub(crate) fn bind_provider_session(
        &mut self,
        id: ProviderSessionId,
    ) -> Result<Option<ProviderSessionBound>, SessionError> {
        self.ensure_open()?;
        match &self.provider_session_id {
            Some(current) if *current == id => Ok(None),
            Some(_) => Err(SessionError::ProviderSessionAlreadyBound(
                self.id.to_string(),
            )),
            None => {
                self.follow(Some(id.clone()));
                Ok(Some(ProviderSessionBound {
                    session_id: self.id,
                    provider_session_id: id,
                }))
            }
        }
    }

    /// Its project is being closed: a live CLI is interrupted (`Interrupted`, its terminal to
    /// stop, so that terminal's exit changes nothing) and the session, still open, awaits
    /// restore like one a previous run left. `None` when it is closed or already awaits restore.
    pub(crate) fn suspend(&mut self, at: Timestamp) -> Option<SessionSuspension> {
        if self.is_closed() || self.is_awaiting_restore() {
            return None;
        }
        let live = self.is_live();
        let to_stop = self.terminal.take().filter(|_| live);
        if let Some(terminal) = &to_stop {
            self.retired_terminals.push(terminal.clone());
        }
        let interrupted = if live {
            self.set_status(SessionStatus::Interrupted, at)
        } else {
            None
        };
        self.awaiting_restore = true;
        Some(SessionSuspension {
            suspended: SessionSuspended {
                session_id: self.id,
                project_id: self.project_id,
            },
            interrupted,
            to_stop,
        })
    }

    /// The app is quitting: a session whose CLI is live (starting, or running whatever its agent
    /// does) becomes `Interrupted`
    /// (still open) and leaves its terminal behind, so that terminal's exit changes nothing.
    /// `None` for any other session.
    pub(crate) fn interrupt(&mut self, at: Timestamp) -> Option<SessionStatusChanged> {
        if self.is_closed() || !self.is_live() {
            return None;
        }
        if let Some(terminal) = self.terminal.take() {
            self.retired_terminals.push(terminal);
        }
        self.awaiting_restore = true;
        self.set_status(SessionStatus::Interrupted, at)
    }

    /// A report of its CLI (a Claude hook, a Codex `notify`): its status, the CLI session it
    /// follows and where it works. Nothing changes (an empty outcome) for a stale report or a
    /// CLI that is not running.
    pub(crate) fn report_activity(
        &mut self,
        report: &ReportedActivity,
        timings: &ActivityTimings,
    ) -> ActivityOutcome {
        if !self.has_activity() || !self.activity.accept_report(report.order(), report.at) {
            return ActivityOutcome::default();
        }
        let moved = report.cwd.as_ref().and_then(|cwd| {
            let source = LocationSource::Agent {
                tool: report.tool.clone(),
            };
            self.work_in(cwd, source, report.at)
        });
        let bound = self.follow_cli_session(report);
        self.see_conversation(report);
        let status = match report.activity {
            SessionActivity::Working => SessionStatus::Working,
            SessionActivity::Waiting(reason) => SessionStatus::Waiting { reason },
            SessionActivity::Prompted => SessionStatus::Waiting {
                reason: WaitReason::Permission,
            },
            SessionActivity::Idle | SessionActivity::Started | SessionActivity::Resumed => {
                SessionStatus::Idle
            }
            SessionActivity::Ended
                if self.is_its_cli_session(report.provider_session_id.as_deref()) =>
            {
                SessionStatus::Exited { code: 0 }
            }
            SessionActivity::Ended | SessionActivity::Noted => {
                return ActivityOutcome {
                    applied: true,
                    update: None,
                    bound,
                    moved,
                };
            }
        };
        let mut update = self.update_status(status, report.at, timings);
        if report.activity == SessionActivity::Prompted
            && let Some(attention) = update.as_mut().and_then(|update| update.attention.as_mut())
        {
            attention.reason = AttentionReason::Prompted;
        }
        ActivityOutcome {
            applied: true,
            update,
            bound,
            moved,
        }
    }

    /// Its CLI's process was seen working in `cwd` (polled, for a CLI that does not report it
    /// with every step); `None` when it did not move or its CLI is not running.
    pub(crate) fn observe_location(
        &mut self,
        cwd: &Path,
        at: Timestamp,
    ) -> Option<SessionLocationChanged> {
        if !self.has_activity() {
            return None;
        }
        self.work_in(cwd, LocationSource::ProcessDirectory, at)
    }

    /// Its main agent moved into `worktree`, of `kind`: its active worktree, and the worktree
    /// it works in when that is a linked one. `None` when neither changed or it is closed.
    pub(crate) fn attribute_work(
        &mut self,
        worktree: &Path,
        kind: WorktreeKind,
    ) -> Option<SessionWorkContextChanged> {
        if self.is_closed() {
            return None;
        }
        let entered = self.placement.enter_worktree(worktree);
        let works_elsewhere = kind.is_linked() && self.work_worktree.as_deref() != Some(worktree);
        if works_elsewhere {
            self.work_worktree = Some(worktree.to_path_buf());
        }
        (entered || works_elsewhere).then(|| SessionWorkContextChanged {
            session_id: self.id,
            worktree: worktree.to_path_buf(),
            work_worktree: self.work_worktree.clone(),
        })
    }

    /// Its CLI works in `cwd` now, as `source` says, since `at`; `None` when it already did.
    fn work_in(
        &mut self,
        cwd: &Path,
        source: LocationSource,
        at: Timestamp,
    ) -> Option<SessionLocationChanged> {
        self.placement
            .move_to(cwd, source, at)
            .then(|| SessionLocationChanged {
                session_id: self.id,
                cwd: cwd.to_path_buf(),
            })
    }

    /// Reports of its CLI may have been lost: until its CLI reports again, its status follows
    /// its terminal's output. `false` when it was not following reports (nothing changes).
    pub(crate) fn forget_reported_activity(&mut self) -> bool {
        self.has_activity() && self.activity.forget_reports()
    }

    /// Its terminal's output count (`bytes` printed so far), observed at `at`. `Some` exactly
    /// when what is saved of it changed (its status, and so its last activity); what it only
    /// remembers to follow its output changes either way. Codex (and Claude before its first hook) works while it prints and is
    /// idle after `quiet_before_idle` of silence; Claude with hooks working and silent for
    /// `spinner_quiet_before_idle` is idle (its spinner stopped).
    pub(crate) fn observe_output(
        &mut self,
        bytes: u64,
        at: Timestamp,
        timings: &ActivityTimings,
    ) -> Option<StatusUpdate> {
        if !self.has_activity() {
            return None;
        }
        let printed = self.activity.observe_output(bytes, at);
        if !self.output_drives_status() {
            return self
                .spinner_stopped(at, timings)
                .then(|| self.update_status(SessionStatus::Idle, at, timings))
                .flatten();
        }
        if printed {
            if self.is_waiting_for_user() || self.just_reported(at, timings) {
                return None;
            }
            return self.update_status(SessionStatus::Working, at, timings);
        }
        if self.is_working() && self.activity.is_quiet_for(timings.quiet_before_idle, at) {
            return self.update_status(SessionStatus::Idle, at, timings);
        }
        None
    }

    /// Its position among the open sessions' tabs.
    pub(crate) fn move_to(&mut self, tab_order: u32) {
        self.tab_order = tab_order;
    }

    /// Whether what its agent does can change: its CLI runs and it is open.
    fn has_activity(&self) -> bool {
        self.is_open() && self.is_running()
    }

    /// Its status follows its terminal's output while its CLI does not report its activity:
    /// always for Codex (`notify` only tells a turn ended), for Claude until its first hook.
    fn output_drives_status(&self) -> bool {
        match self.provider {
            ProviderKind::Codex => true,
            ProviderKind::Claude => !self.activity.reports_activity(),
        }
    }

    /// Working with hooks, it printed nothing (no spinner) and reported nothing for
    /// `spinner_quiet_before_idle` before `at`: its turn stopped without a hook.
    fn spinner_stopped(&self, at: Timestamp, timings: &ActivityTimings) -> bool {
        let last_sign = self.activity.last_sign().unwrap_or(self.status_since);
        self.is_working()
            && at.saturating_duration_since(last_sign) >= timings.spinner_quiet_before_idle
    }

    /// A report was applied less than `quiet_before_idle` before `at`.
    fn just_reported(&self, at: Timestamp, timings: &ActivityTimings) -> bool {
        self.activity.reported_within(timings.quiet_before_idle, at)
    }

    /// A report naming `provider_session_id` comes from its current CLI session (a report that
    /// names none, or a session without one, cannot tell otherwise).
    fn is_its_cli_session(&self, provider_session_id: Option<&str>) -> bool {
        match (provider_session_id, &self.provider_session_id) {
            (Some(reported), Some(own)) => reported == own.as_str(),
            _ => true,
        }
    }

    /// The report says its CLI runs the conversation it names now: Claude when it starts one
    /// (new, resumed, or fresh after `/clear`), Codex in any report (its `thread-id`: the id
    /// `codex resume` takes, more reliable than its rollout file). From then on its end and a
    /// later resume refer to that one. `None` when nothing changes (no id named, or the same).
    fn follow_cli_session(&mut self, report: &ReportedActivity) -> Option<ProviderSessionBound> {
        let names_its_conversation = match self.provider {
            ProviderKind::Claude => report.activity.starts_conversation(),
            ProviderKind::Codex => true,
        };
        let reported = report
            .provider_session_id
            .as_deref()
            .filter(|_| names_its_conversation)
            .map(ProviderSessionId::reported)?;
        if self.provider_session_id.as_ref() == Some(&reported) {
            return None;
        }
        self.follow(Some(reported.clone()));
        Some(ProviderSessionBound {
            session_id: self.id,
            provider_session_id: reported,
        })
    }

    /// Its CLI session is another one now, with no conversation seen in it yet.
    fn follow(&mut self, provider_session_id: Option<ProviderSessionId>) {
        self.provider_session_id = provider_session_id;
        self.conversation_seen = false;
    }

    /// Remembers that its CLI session has a conversation when `report`, which must name that very
    /// session, shows it.
    fn see_conversation(&mut self, report: &ReportedActivity) {
        let own = self
            .provider_session_id
            .as_ref()
            .map(ProviderSessionId::as_str);
        if report.activity.shows_a_conversation()
            && own.is_some()
            && report.provider_session_id.as_deref() == own
        {
            self.conversation_seen = true;
        }
    }

    /// Sets an activity status; the change asks for attention when it waits for the user, or
    /// when it turns idle after working at least `finished_after`.
    fn update_status(
        &mut self,
        status: SessionStatus,
        at: Timestamp,
        timings: &ActivityTimings,
    ) -> Option<StatusUpdate> {
        let worked_for = self
            .is_working()
            .then(|| at.saturating_duration_since(self.status_since));
        let changed = self.set_status(status, at)?;
        let reason = match changed.status {
            SessionStatus::Waiting { reason } => Some(AttentionReason::Waiting(reason)),
            SessionStatus::Idle
                if worked_for.is_some_and(|worked| worked >= timings.finished_after) =>
            {
                Some(AttentionReason::Finished)
            }
            _ => None,
        };
        Some(StatusUpdate {
            attention: reason.map(|reason| SessionAttentionRequested {
                session_id: self.id,
                reason,
            }),
            changed,
        })
    }

    fn set_status(&mut self, status: SessionStatus, at: Timestamp) -> Option<SessionStatusChanged> {
        if self.status == status {
            return None;
        }
        self.status = status.clone();
        self.status_since = at;
        self.last_active_at = at;
        Some(SessionStatusChanged {
            session_id: self.id,
            status,
            terminal: self.live_terminal().cloned(),
        })
    }

    fn ensure_open(&self) -> Result<(), SessionError> {
        if self.is_open() {
            Ok(())
        } else {
            Err(SessionError::SessionClosed(self.id.to_string()))
        }
    }
}

#[cfg(test)]
mod tests;
