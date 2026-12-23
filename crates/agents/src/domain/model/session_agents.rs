use std::path::Path;

use providers::HookStamp;
use shared::{SessionId, Timestamp};

use crate::domain::events::agent_event::AgentEvent;
use crate::domain::model::agent_id::AgentId;
use crate::domain::model::agent_run::AgentRun;
use crate::domain::types::agent_error::AgentError;
use crate::domain::types::agent_launch::AgentLaunch;
use crate::domain::types::agent_parent::AgentParent;
use crate::domain::types::agent_ref::AgentRef;
use crate::domain::types::agent_signal::AgentSignal;
use crate::domain::types::pending_launch::PendingLaunch;
use crate::domain::types::stall_thresholds::StallThresholds;
use crate::domain::types::transcript_record::TranscriptRecord;
use crate::domain::types::waiting_agent::WaitingAgent;

/// The subagents of one session, and the `Agent` calls whose subagent has not started yet.
///
/// Correlation: `SubagentStart` does not say which `Agent` call launched it; Claude records it
/// next to the subagent's transcript (`agent-<id>.meta.json`), and a signal that brings that
/// record (`AgentRef::launch`) takes exactly that launch. Without it, a starting subagent takes
/// the oldest pending launch of its type (a launch without a type is the default
/// `general-purpose`), then the oldest untyped one, a guess the record corrects later. Pending launches end when their `Agent` call
/// returns, when the main agent ends its turn (for the ones it requested) or with the session.
///
/// Ends: a subagent ends with its `SubagentStop`, with the answer of its `Agent` call when that
/// says it completed (and names it, or its launch is the recorded one: never by a guess), or with
/// what Claude recorded on the disk (`review`); whichever comes first, it is reported once. Each is told only once, so one that arrives late (stale) still counts
/// (`record_late`), unless the subagent worked after it.
///
/// An ended subagent that starts again or starts a tool works again (the CLI resumed it with the
/// same id), even if the user had cleared it. Late reports of its past never do that: they are
/// stale (`takes_report`), and a tool that only finished is no new work.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SessionAgents {
    session_id: SessionId,
    runs: Vec<AgentRun>,
    pending: Vec<PendingLaunch>,
    /// The subagents whose requests wait for the user now, also one not heard of yet (its request
    /// can be known before its first hook is applied here).
    waiting: Vec<WaitingAgent>,
    /// Where the last report applied falls in time (when its hook fired); one slightly earlier
    /// is stale.
    last_report: Option<HookStamp>,
}

impl SessionAgents {
    /// Why a subagent still running when its session ended is `Failed`.
    pub const SESSION_ENDED: &'static str = "session ended";
    /// Why a subagent whose `Agent` call the user interrupted is `Failed`.
    pub const INTERRUPTED: &'static str = "interrupted";
    /// Why a subagent whose `Agent` call failed without saying why is `Failed`.
    pub const LAUNCH_FAILED: &'static str = "failed";

    pub fn new(session_id: SessionId) -> Self {
        Self {
            session_id,
            runs: Vec::new(),
            pending: Vec::new(),
            waiting: Vec::new(),
            last_report: None,
        }
    }

    /// Whether a report fired at `order` comes after the last one applied (then it is the last
    /// one); `false` for a stale report, which must change nothing but an end (`record_late`). One fired long before the
    /// last (the clock stepped back, `HookStamp::is_stale_after`) is taken as the newest.
    pub fn takes_report(&mut self, order: HookStamp) -> bool {
        if self
            .last_report
            .is_some_and(|last| order.is_stale_after(last))
        {
            return false;
        }
        self.last_report = Some(order);
        true
    }

    pub fn session_id(&self) -> SessionId {
        self.session_id
    }

    /// Its subagents, in the order they started.
    pub fn runs(&self) -> &[AgentRun] {
        &self.runs
    }

    pub fn run(&self, id: &AgentId) -> Option<&AgentRun> {
        self.runs.iter().find(|run| run.id() == id)
    }

    /// Launches requested whose subagent has not started.
    pub fn pending_launches(&self) -> &[PendingLaunch] {
        &self.pending
    }

    pub fn has_active_runs(&self) -> bool {
        self.runs.iter().any(AgentRun::is_active)
    }

    /// Applies a stale report (`takes_report`), fired at `order`: only the end of a subagent that
    /// did not work after it. Anything else in it is old news.
    pub fn record_late(
        &mut self,
        signal: AgentSignal,
        order: HookStamp,
        at: Timestamp,
        thresholds: &StallThresholds,
    ) -> Vec<AgentEvent> {
        let ended = match &signal {
            AgentSignal::Stopped { agent, .. } => self.run(&agent.id),
            AgentSignal::LaunchEnded {
                tool_use_id,
                agent_id,
                completed: true,
            } => self.launched_run(tool_use_id, agent_id.as_ref()),
            AgentSignal::LaunchFailed {
                tool_use_id,
                interrupted,
                ..
            } => self.failed_run(tool_use_id, *interrupted),
            _ => None,
        };
        if ended.is_some_and(|run| run.ended_by(order)) {
            self.record(signal, at, thresholds)
        } else {
            Vec::new()
        }
    }

    /// The subagent `Agent` call `tool_use_id` launched: the one its answer names (`agent_id`),
    /// else the one Claude recorded that launch for. A guess is not enough to end one: of two
    /// launched together, it could be the one still at work.
    fn launched_run(&self, tool_use_id: &str, agent_id: Option<&AgentId>) -> Option<&AgentRun> {
        self.runs.iter().find(|run| match agent_id {
            Some(id) => run.id() == id,
            None => run.knows_its_launch() && run.launched_by() == Some(tool_use_id),
        })
    }

    /// The subagent `Agent` call `tool_use_id`, which failed, had launched. No answer names it and
    /// nothing else may tell its end, so a guess counts when it cannot be another's, or when the
    /// user interrupted: that ends every call of the turn (one that goes on after all works
    /// again with its next tool).
    fn failed_run(&self, tool_use_id: &str, interrupted: bool) -> Option<&AgentRun> {
        self.runs
            .iter()
            .find(|run| run.launched_by() == Some(tool_use_id))
            .filter(|run| {
                interrupted || run.knows_its_launch() || !self.is_confusable(run, tool_use_id)
            })
    }

    /// The launch `tool_use_id` that `guessed` has could be of another subagent at work, or
    /// `guessed` be the subagent of another launch.
    fn is_confusable(&self, guessed: &AgentRun, tool_use_id: &str) -> bool {
        let alike = |agent_type: Option<&str>| {
            agent_type.is_none()
                || guessed.agent_type().is_none()
                || agent_type == guessed.agent_type()
        };
        self.runs.iter().any(|run| {
            run.id() != guessed.id()
                && run.is_active()
                && !run.knows_its_launch()
                && alike(run.agent_type())
        }) || self.pending.iter().any(|launch| {
            launch.tool_use_id.as_deref() != Some(tool_use_id)
                && alike(launch.agent_type.as_deref())
        })
    }

    /// `Agent` call `tool_use_id` returned: it launches nothing more.
    fn drop_launch(&mut self, tool_use_id: &str) {
        self.pending
            .retain(|launch| launch.tool_use_id.as_deref() != Some(tool_use_id));
    }

    /// The subagent `Agent` call `tool_use_id` launched (`launched_run`) finished.
    fn end_launched(
        &mut self,
        tool_use_id: &str,
        agent_id: Option<&AgentId>,
        at: Timestamp,
        events: &mut Vec<AgentEvent>,
    ) {
        let launched = self
            .launched_run(tool_use_id, agent_id)
            .filter(|run| run.is_active())
            .map(|run| run.id().clone());
        for run in &mut self.runs {
            if Some(run.id()) == launched.as_ref() {
                run.finish(None, at);
                events.push(AgentEvent::finished(run));
            }
        }
    }

    /// The subagent `Agent` call `tool_use_id` launched (`failed_run`) is gone, because of
    /// `reason`.
    fn fail_launched(
        &mut self,
        tool_use_id: &str,
        interrupted: bool,
        reason: &str,
        at: Timestamp,
        events: &mut Vec<AgentEvent>,
    ) {
        let failed = self
            .failed_run(tool_use_id, interrupted)
            .filter(|run| run.is_active())
            .map(|run| run.id().clone());
        for run in &mut self.runs {
            if Some(run.id()) == failed.as_ref() {
                run.fail(reason, at);
                events.push(AgentEvent::finished(run));
            }
        }
    }

    /// Applies what the CLI reported at `at`; returns the events of what changed, in order.
    pub fn record(
        &mut self,
        signal: AgentSignal,
        at: Timestamp,
        thresholds: &StallThresholds,
    ) -> Vec<AgentEvent> {
        let mut events = Vec::new();
        match signal {
            AgentSignal::LaunchRequested {
                tool_use_id,
                description,
                agent_type,
                by,
            } => self.pending.push(PendingLaunch {
                tool_use_id,
                description,
                agent_type,
                parent: by.map_or(AgentParent::Session, AgentParent::Agent),
                requested_at: at,
            }),
            AgentSignal::LaunchEnded {
                tool_use_id,
                agent_id,
                completed,
            } => {
                self.drop_launch(&tool_use_id);
                if completed {
                    self.end_launched(&tool_use_id, agent_id.as_ref(), at, &mut events);
                }
            }
            AgentSignal::LaunchFailed {
                tool_use_id,
                error,
                interrupted,
            } => {
                self.drop_launch(&tool_use_id);
                let reason = match (interrupted, error) {
                    (true, _) => Self::INTERRUPTED.to_owned(),
                    (false, Some(error)) => error,
                    (false, None) => Self::LAUNCH_FAILED.to_owned(),
                };
                self.fail_launched(&tool_use_id, interrupted, &reason, at, &mut events);
            }
            AgentSignal::Started(agent) => {
                let index = self.working_run_of(&agent, at, &mut events);
                let run = &mut self.runs[index];
                if run.start_again(at, thresholds) {
                    events.push(AgentEvent::updated(run));
                }
            }
            AgentSignal::ToolStarted {
                agent,
                tool_use_id,
                call,
                worktree,
            } => {
                let index = self.working_run_of(&agent, at, &mut events);
                let run = &mut self.runs[index];
                run.tool_started(tool_use_id, call, at, thresholds);
                if let Some(worktree) = worktree {
                    run.work_in(worktree);
                }
                events.push(AgentEvent::updated(run));
            }
            AgentSignal::ToolFinished {
                agent,
                tool_use_id,
                tool_name,
            } => {
                let index = self.run_of(&agent, at, &mut events);
                let run = &mut self.runs[index];
                if run.is_active() {
                    run.tool_finished(tool_use_id.as_deref(), &tool_name, at, thresholds);
                    events.push(AgentEvent::updated(run));
                }
            }
            AgentSignal::Stopped {
                agent,
                last_message,
            } => {
                if self.is_internal(&agent) {
                    return events;
                }
                let index = self.run_of(&agent, at, &mut events);
                let run = &mut self.runs[index];
                if run.is_active() {
                    run.finish(last_message, at);
                    events.push(AgentEvent::finished(run));
                } else if run.add_last_message(last_message) {
                    events.push(AgentEvent::updated(run));
                }
            }
            AgentSignal::TurnEnded => self
                .pending
                .retain(|launch| launch.parent != AgentParent::Session),
            AgentSignal::SessionEnded => {
                self.pending.clear();
                for run in self.runs.iter_mut().filter(|run| run.is_active()) {
                    run.fail(Self::SESSION_ENDED, at);
                    events.push(AgentEvent::finished(run));
                }
            }
        }
        // A cleared subagent is no longer reported.
        events.retain(|event| !event.run().is_dismissed());
        events
    }

    /// The subagents whose requests wait for the user now are `waiting` (all of them, each once),
    /// as of `at`: those are `AgentWaiting`, the ones that waited and no longer do run again.
    /// Returns the events of what changed.
    pub fn wait_for_user(
        &mut self,
        waiting: Vec<WaitingAgent>,
        at: Timestamp,
        thresholds: &StallThresholds,
    ) -> Vec<AgentEvent> {
        self.waiting = waiting;
        let mut events = Vec::new();
        for index in 0..self.runs.len() {
            if self.is_awaited(self.runs[index].id()) {
                self.hold_if_waiting(index, &mut events);
            } else if self.runs[index].has_its_answer(at, thresholds) {
                events.push(AgentEvent::updated(&self.runs[index]));
            }
        }
        events
    }

    /// Nothing to remember: no subagent, launch, waiting request nor report.
    pub fn is_empty(&self) -> bool {
        self.runs.is_empty()
            && self.pending.is_empty()
            && self.waiting.is_empty()
            && self.last_report.is_none()
    }

    fn is_awaited(&self, id: &AgentId) -> bool {
        self.waiting.iter().any(|waiting| &waiting.agent_id == id)
    }

    /// Run `index` waits for the user if one of its requests does (`AgentWaiting`, once).
    fn hold_if_waiting(&mut self, index: usize, events: &mut Vec<AgentEvent>) {
        let run = &mut self.runs[index];
        let since = self
            .waiting
            .iter()
            .find(|waiting| &waiting.agent_id == run.id())
            .map(|waiting| waiting.since);
        if since.is_some_and(|since| run.wait_for_user(since)) {
            events.push(AgentEvent::waiting(run));
        }
    }

    /// Its subagents the user did not clear, in the order they started.
    pub fn listed_runs(&self) -> impl Iterator<Item = &AgentRun> {
        self.runs.iter().filter(|run| !run.is_dismissed())
    }

    /// The user clears subagent `id` from the lists at `at` (`AgentDismissed`; nothing when it
    /// was cleared already): an ended one, or one stalled or silent, which is listed again if it
    /// works again. One that runs or waits for the user cannot be (`AgentStillRunning`).
    pub fn dismiss(&mut self, id: &AgentId, at: Timestamp) -> Result<Vec<AgentEvent>, AgentError> {
        let session_id = self.session_id;
        let run = self
            .runs
            .iter_mut()
            .find(|run| run.id() == id)
            .ok_or_else(|| AgentError::AgentNotFound {
                session: session_id,
                agent: id.clone(),
            })?;
        Ok(if run.dismiss(at)? {
            vec![AgentEvent::dismissed(run)]
        } else {
            Vec::new()
        })
    }

    /// The user clears every ended subagent not cleared yet (`AgentDismissed` each); the ones
    /// that did not end stay, stalled and silent ones too.
    pub fn dismiss_finished(&mut self, at: Timestamp) -> Vec<AgentEvent> {
        self.runs
            .iter_mut()
            .filter(|run| run.has_ended() && !run.is_dismissed())
            .filter_map(|run| {
                run.dismiss(at)
                    .ok()
                    .filter(|&cleared| cleared)
                    .map(|_| AgentEvent::dismissed(run))
            })
            .collect()
    }

    /// Claude's own runs (a conversation compaction): a `SubagentStop` for a subagent never heard
    /// of that names no type and has no launch recorded (`agent-<id>.meta.json`). Every
    /// subagent launched with `Agent` has that record, and its `SubagentStart` names its type.
    fn is_internal(&self, agent: &AgentRef) -> bool {
        agent.agent_type.is_none() && agent.launch.is_none() && self.run(&agent.id).is_none()
    }

    /// Re-evaluates every active subagent at `now`, with what the disk says of each (`record_of`,
    /// by its transcript); returns the events of the ones that changed state. One stalled or
    /// silent that Claude recorded as finished ended without telling: it is done since the last
    /// write of its transcript.
    pub fn review(
        &mut self,
        now: Timestamp,
        thresholds: &StallThresholds,
        record_of: impl Fn(&Path) -> TranscriptRecord,
    ) -> Vec<AgentEvent> {
        let mut events = Vec::new();
        for run in self.runs.iter_mut().filter(|run| run.is_active()) {
            let record = run.transcript().map(&record_of).unwrap_or_default();
            if let Some(written) = record.last_write {
                run.transcript_written_at(written);
            }
            let changed = run.review(now, thresholds);
            if let Some(finished) = record
                .finished_at
                .filter(|&finished| run.is_flagged() && run.ended_by_record_of(finished))
            {
                run.finish(None, record.last_write.unwrap_or(finished));
                events.push(AgentEvent::finished(run));
            } else if changed {
                events.push(if run.is_flagged() {
                    AgentEvent::stalled(run)
                } else {
                    AgentEvent::updated(run)
                });
            }
        }
        // A cleared subagent is no longer reported.
        events.retain(|event| !event.run().is_dismissed());
        events
    }

    /// Whether the launch of subagent `id` is the one Claude recorded (`false` for a subagent
    /// not heard of yet): until then, signals should bring it (`AgentRef::launch`).
    pub fn knows_launch_of(&self, id: &AgentId) -> bool {
        self.run(id).is_some_and(AgentRun::knows_its_launch)
    }

    /// `run_of`, for a signal that only a working subagent gives: one that had ended works again
    /// (`AgentStarted`).
    fn working_run_of(
        &mut self,
        agent: &AgentRef,
        at: Timestamp,
        events: &mut Vec<AgentEvent>,
    ) -> usize {
        let index = self.run_of(agent, at, events);
        if self.runs[index].work_again(at) {
            events.push(AgentEvent::started(&self.runs[index]));
            self.hold_if_waiting(index, events);
        }
        let order = self.report_order(at);
        self.runs[index].worked(order);
        index
    }

    /// When the report being applied fired (`takes_report`); one never ordered, when it arrived.
    fn report_order(&self, at: Timestamp) -> HookStamp {
        self.last_report.unwrap_or(HookStamp {
            fired_at: at,
            seq: 0,
        })
    }

    /// The index of `agent`'s run; a subagent heard of for the first time starts now
    /// (`AgentStarted`), with the launch that matches it: the one Claude recorded when the
    /// signal brings it, else the oldest pending one of its type (a guess, corrected when the
    /// recorded one arrives with a later signal: `AgentUpdated`).
    fn run_of(&mut self, agent: &AgentRef, at: Timestamp, events: &mut Vec<AgentEvent>) -> usize {
        if let Some(index) = self.runs.iter().position(|run| run.id() == &agent.id) {
            self.runs[index].learn(agent);
            if let Some(recorded) = agent
                .launch
                .as_ref()
                .filter(|_| !self.runs[index].knows_its_launch())
            {
                let launch = self.recorded_launch(recorded, at);
                let run = &mut self.runs[index];
                let before = (run.description().map(str::to_owned), run.parent().clone());
                if let Some(guess) = run.confirm_launch(launch) {
                    self.pending.push(guess);
                    self.pending.sort_by_key(|launch| launch.requested_at);
                }
                let run = &self.runs[index];
                if before != (run.description().map(str::to_owned), run.parent().clone()) {
                    events.push(AgentEvent::updated(run));
                }
            }
            return index;
        }
        let launch = match &agent.launch {
            Some(recorded) => Some(self.recorded_launch(recorded, at)),
            None => self.take_launch(agent.agent_type.as_deref()),
        };
        let mut run = AgentRun::start(self.session_id, agent.clone(), launch, at);
        run.worked(self.report_order(at));
        events.push(AgentEvent::started(&run));
        self.runs.push(run);
        let index = self.runs.len() - 1;
        self.hold_if_waiting(index, events);
        index
    }

    /// The pending launch Claude recorded for a subagent (taken from the pending ones), or one
    /// made from the record when its `Agent` call was not heard of (from the session).
    fn recorded_launch(&mut self, recorded: &AgentLaunch, at: Timestamp) -> PendingLaunch {
        let pending = self
            .pending
            .iter()
            .position(|launch| launch.tool_use_id.as_deref() == Some(&recorded.tool_use_id));
        match pending {
            Some(index) => self.pending.remove(index),
            None => PendingLaunch {
                tool_use_id: Some(recorded.tool_use_id.clone()),
                description: recorded.description.clone(),
                agent_type: recorded.agent_type.clone(),
                parent: AgentParent::Session,
                requested_at: at,
            },
        }
    }

    /// The guess: the oldest pending launch of its type, else the oldest untyped one.
    fn take_launch(&mut self, agent_type: Option<&str>) -> Option<PendingLaunch> {
        let same_type = agent_type.and_then(|wanted| {
            self.pending
                .iter()
                .position(|launch| launch.agent_type.as_deref() == Some(wanted))
        });
        let index = same_type
            .or_else(|| {
                self.pending
                    .iter()
                    .position(|launch| launch.agent_type.is_none())
            })
            .or_else(|| (agent_type.is_none() && !self.pending.is_empty()).then_some(0))?;
        Some(self.pending.remove(index))
    }
}

#[cfg(test)]
mod tests;
