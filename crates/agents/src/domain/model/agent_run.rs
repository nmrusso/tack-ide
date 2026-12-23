use std::path::{Path, PathBuf};
use std::time::Duration;

use providers::HookStamp;
use shared::{SessionId, Timestamp};

use crate::domain::model::agent_id::AgentId;
use crate::domain::model::tool_call::ToolCall;
use crate::domain::types::agent_error::AgentError;
use crate::domain::types::agent_parent::AgentParent;
use crate::domain::types::agent_ref::AgentRef;
use crate::domain::types::agent_status::AgentStatus;
use crate::domain::types::pending_launch::PendingLaunch;
use crate::domain::types::running_tool::RunningTool;
use crate::domain::types::stall_thresholds::StallThresholds;

/// One subagent of a session, from its start to its end (TECHNICAL.md §3.5 Agents).
///
/// Its status follows from what it is doing and the time: a request of it waiting for the user
/// → `Waiting`, and no time counts until it has its answer; a tool running longer than
/// `StallThresholds::tool_after` → `Stalled`; no tool running and no hook nor transcript write
/// for longer than `silent_after` → `Silent`; otherwise `Running`, until it ends (`Done`,
/// `Failed`). While a tool runs the subagent is quiet by nature, so only the tool's time counts.
/// An ended subagent can work again (the CLI resumes it with the same id, `work_again`).
///
/// The user can clear one that ended or that looks stuck (`Stalled`, `Silent`): it is listed
/// again as soon as it is anything else than stuck or ended.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AgentRun {
    id: AgentId,
    session_id: SessionId,
    parent: AgentParent,
    agent_type: Option<String>,
    description: Option<String>,
    started_at: Timestamp,
    finished_at: Option<Timestamp>,
    running_tools: Vec<RunningTool>,
    tool_count: u32,
    last_hook_at: Timestamp,
    /// When the last hook that showed it at work fired (its start, a tool it started): whatever
    /// says that it ended before that is about an earlier round of it.
    last_work: HookStamp,
    last_transcript_write_at: Option<Timestamp>,
    transcript: Option<PathBuf>,
    last_message: Option<String>,
    status: AgentStatus,
    /// Since when a request of it waits for the user.
    waiting_since: Option<Timestamp>,
    /// The `Agent` call that launched it, when known (exactly, or guessed by type).
    launch: Option<PendingLaunch>,
    /// Its launch is the one Claude recorded for it, not a guess.
    launch_confirmed: bool,
    /// The worktree of its session's project its last tool call working in one did.
    active_worktree: Option<PathBuf>,
    /// When the user cleared it from the lists.
    dismissed_at: Option<Timestamp>,
}

impl AgentRun {
    /// Tool calls started within this time of each other are one parallel batch. A subagent
    /// starts a new batch only once every call of the previous one returned, so a call older
    /// than that is over even if its `PostToolUse` never came (a failed tool reports
    /// `PostToolUseFailure` instead).
    pub const BATCH_WINDOW: Duration = Duration::from_secs(2);

    /// A subagent that started at `at`; `launch` is the `Agent` call that launched it, if known
    /// (it gives the description and the parent; without it, the parent is the session).
    pub fn start(
        session_id: SessionId,
        agent: AgentRef,
        launch: Option<PendingLaunch>,
        at: Timestamp,
    ) -> Self {
        let (parent, description, launch_type) = match &launch {
            Some(launch) => (
                launch.parent.clone(),
                launch.description.clone(),
                launch.agent_type.clone(),
            ),
            None => (AgentParent::Session, None, None),
        };
        Self {
            launch_confirmed: agent.launch.is_some(),
            launch,
            id: agent.id,
            session_id,
            parent,
            agent_type: agent.agent_type.or(launch_type),
            description,
            started_at: at,
            finished_at: None,
            running_tools: Vec::new(),
            tool_count: 0,
            last_hook_at: at,
            last_work: HookStamp {
                fired_at: at,
                seq: 0,
            },
            last_transcript_write_at: None,
            transcript: agent.transcript,
            last_message: None,
            status: AgentStatus::Running,
            waiting_since: None,
            active_worktree: None,
            dismissed_at: None,
        }
    }

    pub fn id(&self) -> &AgentId {
        &self.id
    }

    pub fn session_id(&self) -> SessionId {
        self.session_id
    }

    pub fn parent(&self) -> &AgentParent {
        &self.parent
    }

    pub fn agent_type(&self) -> Option<&str> {
        self.agent_type.as_deref()
    }

    pub fn description(&self) -> Option<&str> {
        self.description.as_deref()
    }

    /// The `tool_use_id` of the `Agent` call that launched it, when known.
    pub fn launched_by(&self) -> Option<&str> {
        self.launch
            .as_ref()
            .and_then(|launch| launch.tool_use_id.as_deref())
    }

    /// Its launch is the one Claude recorded for it (`agent-<id>.meta.json`), not a guess.
    pub fn knows_its_launch(&self) -> bool {
        self.launch_confirmed
    }

    pub fn started_at(&self) -> Timestamp {
        self.started_at
    }

    pub fn finished_at(&self) -> Option<Timestamp> {
        self.finished_at
    }

    /// The tool it is waiting on: the oldest one still running.
    pub fn current_tool(&self) -> Option<&RunningTool> {
        self.running_tools.first()
    }

    /// Tool calls it started.
    pub fn tool_count(&self) -> u32 {
        self.tool_count
    }

    /// Its last sign of life: a hook, or a write to its transcript.
    pub fn last_activity_at(&self) -> Timestamp {
        self.last_transcript_write_at
            .map_or(self.last_hook_at, |write| write.max(self.last_hook_at))
    }

    pub fn transcript(&self) -> Option<&Path> {
        self.transcript.as_deref()
    }

    /// What it said last, once it finished.
    pub fn last_message(&self) -> Option<&str> {
        self.last_message.as_deref()
    }

    pub fn status(&self) -> &AgentStatus {
        &self.status
    }

    /// The worktree it works in now: the one its most recent tool call working in a worktree
    /// of its session's project did; `None` until one did.
    pub fn active_worktree(&self) -> Option<&Path> {
        self.active_worktree.as_deref()
    }

    /// Its tool call works in `worktree`. Returns whether that changed its active worktree.
    pub fn work_in(&mut self, worktree: PathBuf) -> bool {
        if !self.is_active() || self.active_worktree.as_ref() == Some(&worktree) {
            return false;
        }
        self.active_worktree = Some(worktree);
        true
    }

    /// What the user knows it by: its description, else its type, else its id.
    pub fn label(&self) -> &str {
        self.description
            .as_deref()
            .or(self.agent_type.as_deref())
            .unwrap_or(self.id.as_str())
    }

    /// How long it has been silent at `now`; `None` unless it is silent.
    pub fn silent_for(&self, now: Timestamp) -> Option<Duration> {
        match self.status {
            AgentStatus::Silent { since } => Some(now.saturating_duration_since(since)),
            _ => None,
        }
    }

    /// Running, waiting, stalled or silent: it has not ended.
    pub fn is_active(&self) -> bool {
        matches!(
            self.status,
            AgentStatus::Running
                | AgentStatus::Waiting { .. }
                | AgentStatus::Stalled { .. }
                | AgentStatus::Silent { .. }
        )
    }

    /// A request of it waits for the user's answer.
    pub fn is_waiting_for_user(&self) -> bool {
        matches!(self.status, AgentStatus::Waiting { .. })
    }

    pub fn is_stalled(&self) -> bool {
        matches!(self.status, AgentStatus::Stalled { .. })
    }

    pub fn is_silent(&self) -> bool {
        matches!(self.status, AgentStatus::Silent { .. })
    }

    /// Stalled or silent: it may be stuck.
    pub fn is_flagged(&self) -> bool {
        self.is_stalled() || self.is_silent()
    }

    /// Whether it is stalled or silent at `now`, its transcript last written at `last_write`.
    pub fn is_flagged_at(
        &self,
        now: Timestamp,
        thresholds: &StallThresholds,
        last_write: Option<Timestamp>,
    ) -> bool {
        let mut then = self.clone();
        if let Some(written) = last_write {
            then.transcript_written_at(written);
        }
        then.review(now, thresholds);
        then.is_flagged()
    }

    /// Done or failed.
    pub fn has_ended(&self) -> bool {
        !self.is_active()
    }

    /// The user cleared it from the lists: it stays known (its transcript too) but is no longer
    /// listed nor reported, until it works again. One that runs or waits for the user cannot be
    /// cleared (`AgentStillRunning`); clearing it again changes nothing. Returns whether it was
    /// cleared now.
    pub fn dismiss(&mut self, at: Timestamp) -> Result<bool, AgentError> {
        if self.is_active() && !self.is_flagged() {
            return Err(AgentError::AgentStillRunning {
                session: self.session_id,
                agent: self.id.clone(),
            });
        }
        if self.is_dismissed() {
            return Ok(false);
        }
        self.dismissed_at = Some(at);
        Ok(true)
    }

    /// The user cleared it from the lists.
    pub fn is_dismissed(&self) -> bool {
        self.dismissed_at.is_some()
    }

    /// When the user cleared it, if they did.
    pub fn dismissed_at(&self) -> Option<Timestamp> {
        self.dismissed_at
    }

    /// Fills in what a later signal knows and the start did not (type, transcript path).
    pub fn learn(&mut self, agent: &AgentRef) {
        if self.agent_type.is_none() {
            self.agent_type.clone_from(&agent.agent_type);
        }
        if let Some(transcript) = &agent.transcript {
            self.transcript = Some(transcript.clone());
        }
    }

    /// `launch` is the one Claude recorded for it: it gives its parent, description and type.
    /// Returns the launch it had guessed when that was another one (it belongs to another
    /// subagent).
    pub fn confirm_launch(&mut self, launch: PendingLaunch) -> Option<PendingLaunch> {
        self.launch_confirmed = true;
        if self.launch.is_some() && self.launched_by() == launch.tool_use_id.as_deref() {
            return None;
        }
        self.parent = launch.parent.clone();
        self.description.clone_from(&launch.description);
        if self.agent_type.is_none() {
            self.agent_type.clone_from(&launch.agent_type);
        }
        self.launch.replace(launch)
    }

    /// It is about to run `call`. Calls of an earlier batch still listed are over.
    pub fn tool_started(
        &mut self,
        tool_use_id: Option<String>,
        call: ToolCall,
        at: Timestamp,
        thresholds: &StallThresholds,
    ) {
        if !self.is_active() {
            return;
        }
        self.running_tools
            .retain(|tool| at.saturating_duration_since(tool.started_at) <= Self::BATCH_WINDOW);
        self.running_tools.push(RunningTool {
            tool_use_id,
            call,
            started_at: at,
            since: at,
        });
        self.tool_count = self.tool_count.saturating_add(1);
        self.heard_at(at, thresholds);
    }

    /// Its tool `tool_use_id` (or, without an id, the oldest `tool_name`) returned.
    pub fn tool_finished(
        &mut self,
        tool_use_id: Option<&str>,
        tool_name: &str,
        at: Timestamp,
        thresholds: &StallThresholds,
    ) {
        if !self.is_active() {
            return;
        }
        let index = match tool_use_id {
            Some(id) => self
                .running_tools
                .iter()
                .position(|tool| tool.tool_use_id.as_deref() == Some(id)),
            None => self
                .running_tools
                .iter()
                .position(|tool| tool.call.name == tool_name),
        };
        if let Some(index) = index {
            self.running_tools.remove(index);
        }
        self.heard_at(at, thresholds);
    }

    /// A request of it waits for the user since `since`: until `has_its_answer`, that is its
    /// status and no time counts against it. Returns whether it was not waiting already.
    pub fn wait_for_user(&mut self, since: Timestamp) -> bool {
        if !self.is_active() || self.is_waiting_for_user() {
            return false;
        }
        self.waiting_since = Some(since);
        self.last_hook_at = self.last_hook_at.max(since);
        self.stand(AgentStatus::Waiting { since });
        true
    }

    /// None of its requests waits for the user any more: its time (its tools' and its silence)
    /// counts from `at`. Returns whether it was waiting.
    pub fn has_its_answer(&mut self, at: Timestamp, thresholds: &StallThresholds) -> bool {
        if !self.is_waiting_for_user() {
            return false;
        }
        self.waiting_since = None;
        for tool in &mut self.running_tools {
            tool.since = tool.since.max(at);
        }
        self.heard_at(at, thresholds);
        true
    }

    /// It works again after it ended: it is running and listed, with nothing of its end left
    /// (when it finished, its last message); the worktree it had stays its own until it works in
    /// another. Returns whether it had ended.
    pub fn work_again(&mut self, at: Timestamp) -> bool {
        if self.is_active() {
            return false;
        }
        self.stand(AgentStatus::Running);
        self.finished_at = None;
        self.last_message = None;
        self.last_hook_at = self.last_hook_at.max(at);
        true
    }

    /// It started again while it looked stuck (its end was never reported): what it was doing
    /// is over. Returns whether it looked stuck.
    pub fn start_again(&mut self, at: Timestamp, thresholds: &StallThresholds) -> bool {
        if !self.is_flagged() {
            return false;
        }
        self.running_tools.clear();
        self.heard_at(at, thresholds);
        true
    }

    /// A hook fired at `order` showed it at work.
    pub fn worked(&mut self, order: HookStamp) {
        self.last_work = order;
    }

    /// Whether a report of its end fired at `order` still holds: it did not work after that.
    pub fn ended_by(&self, order: HookStamp) -> bool {
        !order.is_stale_after(self.last_work)
    }

    /// Whether the end Claude recorded at `at` still holds: one recorded before its last work
    /// is about an earlier round of it.
    pub fn ended_by_record_of(&self, at: Timestamp) -> bool {
        at >= self.last_work.fired_at
    }

    /// Its last message, told after it finished without one. Returns whether it was missing.
    pub fn add_last_message(&mut self, message: Option<String>) -> bool {
        if self.status != AgentStatus::Done || self.last_message.is_some() || message.is_none() {
            return false;
        }
        self.last_message = message;
        true
    }

    /// It finished with `last_message` (`SubagentStop`), or without one known.
    pub fn finish(&mut self, last_message: Option<String>, at: Timestamp) {
        if !self.is_active() {
            return;
        }
        self.end(at);
        self.last_message = last_message;
        self.status = AgentStatus::Done;
    }

    /// It is gone without finishing.
    pub fn fail(&mut self, reason: impl Into<String>, at: Timestamp) {
        if !self.is_active() {
            return;
        }
        self.end(at);
        self.status = AgentStatus::Failed {
            reason: reason.into(),
        };
    }

    /// Its transcript was last written at `at` (as the file system reports it).
    pub fn transcript_written_at(&mut self, at: Timestamp) {
        if self.last_transcript_write_at.is_none_or(|known| at > known) {
            self.last_transcript_write_at = Some(at);
        }
    }

    /// Re-evaluates its status at `now`; `true` when it changed state (`AgentStatus::same_state`).
    pub fn review(&mut self, now: Timestamp, thresholds: &StallThresholds) -> bool {
        if !self.is_active() {
            return false;
        }
        let status = self.status_at(now, thresholds);
        let changed = !status.same_state(&self.status);
        self.stand(status);
        changed
    }

    /// Its status is `status`: one the user cleared because it looked stuck is listed again
    /// once it runs or waits.
    fn stand(&mut self, status: AgentStatus) {
        self.status = status;
        if self.is_active() && !self.is_flagged() {
            self.dismissed_at = None;
        }
    }

    fn status_at(&self, now: Timestamp, thresholds: &StallThresholds) -> AgentStatus {
        if let Some(since) = self.waiting_since {
            return AgentStatus::Waiting { since };
        }
        if let Some(tool) = self.current_tool() {
            if now.saturating_duration_since(tool.since) >= thresholds.tool_after {
                return AgentStatus::Stalled {
                    tool: tool.call.clone(),
                    since: tool.since,
                };
            }
            return AgentStatus::Running;
        }
        let since = self.last_activity_at();
        if now.saturating_duration_since(since) >= thresholds.silent_after {
            AgentStatus::Silent { since }
        } else {
            AgentStatus::Running
        }
    }

    fn heard_at(&mut self, at: Timestamp, thresholds: &StallThresholds) {
        self.last_hook_at = self.last_hook_at.max(at);
        self.review(at, thresholds);
    }

    fn end(&mut self, at: Timestamp) {
        self.finished_at = Some(at);
        self.last_hook_at = self.last_hook_at.max(at);
        self.running_tools.clear();
        self.waiting_since = None;
    }
}

#[cfg(test)]
mod tests;
