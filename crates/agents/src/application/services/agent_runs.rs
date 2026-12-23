use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

use providers::HookStamp;
use shared::{Clock, EventBus, MutexExt, SessionId, Timestamp};

use crate::application::ports::agent_transcript_reader::AgentTranscriptReader;
use crate::application::ports::stall_thresholds_source::StallThresholdsSource;
use crate::domain::events::agent_event::AgentEvent;
use crate::domain::model::agent_id::AgentId;
use crate::domain::model::agent_run::AgentRun;
use crate::domain::model::session_agents::SessionAgents;
use crate::domain::repositories::session_agents_repository::SessionAgentsRepository;
use crate::domain::types::agent_error::AgentError;
use crate::domain::types::agent_launch::AgentLaunch;
use crate::domain::types::agent_signal::AgentSignal;
use crate::domain::types::stall_thresholds::StallThresholds;
use crate::domain::types::transcript_record::TranscriptRecord;
use crate::domain::types::waiting_agent::WaitingAgent;

/// What every handler that reads or changes subagents shares: the repository, the clock, the
/// thresholds, the event bus and one lock, held while a session's subagents are loaded, changed,
/// saved and their events published, so hooks and the stall job never overwrite each other and
/// events leave in order. Transcripts (their recorded launch and end, their last write) are read before
/// the lock is taken: a slow disk never holds up another session's hooks.
#[derive(Clone)]
pub(crate) struct AgentRuns {
    repository: Arc<dyn SessionAgentsRepository>,
    clock: Arc<dyn Clock>,
    events: Arc<dyn EventBus<AgentEvent>>,
    /// Where the thresholds are read, on every use.
    thresholds: Arc<dyn StallThresholdsSource>,
    lock: Arc<Mutex<()>>,
}

impl AgentRuns {
    pub(crate) fn new(
        repository: Arc<dyn SessionAgentsRepository>,
        clock: Arc<dyn Clock>,
        events: Arc<dyn EventBus<AgentEvent>>,
        thresholds: Arc<dyn StallThresholdsSource>,
    ) -> Self {
        Self {
            repository,
            clock,
            events,
            thresholds,
            lock: Arc::new(Mutex::new(())),
        }
    }

    /// The thresholds in effect now.
    fn thresholds(&self) -> StallThresholds {
        self.thresholds.current()
    }

    /// Applies `signals`, reported at `at`, to the subagents of `session_id`. A subagent whose
    /// recorded launch is not known yet gets it from `launch_of` (by its transcript). A stale
    /// report only counts for the end it may tell (`SessionAgents::record_late`).
    pub(crate) fn record(
        &self,
        session_id: SessionId,
        signals: Vec<AgentSignal>,
        reported: (Timestamp, HookStamp),
        launch_of: impl Fn(&Path) -> Option<AgentLaunch>,
    ) {
        let (at, order) = reported;
        let thresholds = self.thresholds();
        let launches = self.launches_to_learn(session_id, &signals, launch_of);
        let _changing = self.lock.lock_unpoisoned();
        let known = self.repository.get(session_id);
        let is_new = known.is_none();
        let mut agents = known.unwrap_or_else(|| SessionAgents::new(session_id));
        let is_late = !agents.takes_report(order);
        let mut events = Vec::new();
        for mut signal in signals {
            if let Some(agent) = signal.agent_mut()
                && !agents.knows_launch_of(&agent.id)
            {
                agent.launch = agent
                    .transcript
                    .as_ref()
                    .and_then(|transcript| launches.get(transcript).cloned())
                    .flatten();
            }
            events.extend(if is_late {
                agents.record_late(signal, order, at, &thresholds)
            } else {
                agents.record(signal, at, &thresholds)
            });
        }
        if is_late {
            tracing::debug!(%session_id, applied = events.len(), "stale subagent report");
            if events.is_empty() {
                return;
            }
        }
        if is_new && agents.runs().is_empty() && agents.pending_launches().is_empty() {
            // Nothing to remember (e.g. the main agent ended a turn without subagents).
            return;
        }
        self.repository.save(agents);
        self.publish(events);
    }

    /// Re-evaluates every running subagent now, with what `transcripts` tells of each, read
    /// before the lock (a subagent that starts meanwhile is judged by its hooks alone until
    /// the next review). Returns how many changed state.
    pub(crate) fn review(&self, transcripts: &dyn AgentTranscriptReader) -> usize {
        let thresholds = self.thresholds();
        let now = self.clock.now();
        let records = self.transcript_records(now, &thresholds, transcripts);
        let _changing = self.lock.lock_unpoisoned();
        let mut changed = 0;
        for mut agents in self.repository.all() {
            if !agents.has_active_runs() {
                continue;
            }
            let events = agents.review(now, &thresholds, |transcript| {
                records.get(transcript).copied().unwrap_or_default()
            });
            for event in &events {
                if matches!(event, AgentEvent::Finished(_)) {
                    // Its `SubagentStop` never came, or was lost: worth knowing.
                    tracing::info!(
                        agent_id = %event.run().id(),
                        session_id = %event.run().session_id(),
                        "subagent ended without its stop hook"
                    );
                }
            }
            changed += events.len();
            self.repository.save(agents);
            self.publish(events);
        }
        changed
    }

    /// Ends the running subagents of `session_id` now (its CLI is gone): they fail with
    /// `session ended`, and hooks fired before now are stale. Returns how many it ended.
    pub(crate) fn end_session(&self, session_id: SessionId) -> usize {
        let thresholds = self.thresholds();
        let _changing = self.lock.lock_unpoisoned();
        let Some(mut agents) = self.repository.get(session_id) else {
            return 0;
        };
        let now = self.clock.now();
        let events = agents.record(AgentSignal::SessionEnded, now, &thresholds);
        agents.takes_report(HookStamp {
            fired_at: now,
            seq: 0,
        });
        let ended = events.len();
        self.repository.save(agents);
        self.publish(events);
        ended
    }

    /// The subagents of `session_id` whose requests wait for the user now are `waiting` (all of
    /// them): they wait from then on, and the ones that waited and no longer do run again now.
    pub(crate) fn set_waiting(&self, session_id: SessionId, waiting: Vec<WaitingAgent>) {
        let thresholds = self.thresholds();
        let _changing = self.lock.lock_unpoisoned();
        let mut agents = self
            .repository
            .get(session_id)
            .unwrap_or_else(|| SessionAgents::new(session_id));
        let events = agents.wait_for_user(waiting, self.clock.now(), &thresholds);
        if agents.is_empty() {
            self.repository.remove(session_id);
        } else {
            self.repository.save(agents);
        }
        self.publish(events);
    }

    /// Drops the subagents of `session_id`.
    pub(crate) fn forget(&self, session_id: SessionId) {
        let _changing = self.lock.lock_unpoisoned();
        self.repository.remove(session_id);
    }

    /// Clears subagent `agent_id` of `session_id`, ended or stuck, from the lists now.
    pub(crate) fn dismiss(
        &self,
        session_id: SessionId,
        agent_id: &AgentId,
    ) -> Result<(), AgentError> {
        let _changing = self.lock.lock_unpoisoned();
        let mut agents =
            self.repository
                .get(session_id)
                .ok_or_else(|| AgentError::AgentNotFound {
                    session: session_id,
                    agent: agent_id.clone(),
                })?;
        let events = agents.dismiss(agent_id, self.clock.now())?;
        self.repository.save(agents);
        self.publish(events);
        Ok(())
    }

    /// Clears every ended subagent of `session_id` from the lists now; returns the ones it
    /// cleared.
    pub(crate) fn dismiss_finished(&self, session_id: SessionId) -> Vec<AgentId> {
        let _changing = self.lock.lock_unpoisoned();
        let Some(mut agents) = self.repository.get(session_id) else {
            return Vec::new();
        };
        let events = agents.dismiss_finished(self.clock.now());
        let cleared = events
            .iter()
            .map(|event| event.run().id().clone())
            .collect();
        self.repository.save(agents);
        self.publish(events);
        cleared
    }

    /// The subagents of `session_id` the user did not clear, in the order they started.
    pub(crate) fn runs_of(&self, session_id: SessionId) -> Vec<AgentRun> {
        self.repository
            .get(session_id)
            .map(|agents| agents.listed_runs().cloned().collect())
            .unwrap_or_default()
    }

    pub(crate) fn find(
        &self,
        session_id: SessionId,
        agent_id: &AgentId,
    ) -> Result<AgentRun, AgentError> {
        self.repository
            .get(session_id)
            .and_then(|agents| agents.run(agent_id).cloned())
            .ok_or_else(|| AgentError::AgentNotFound {
                session: session_id,
                agent: agent_id.clone(),
            })
    }

    /// The launches of the subagents `signals` name whose launch `session_id` does not know yet,
    /// by transcript, read with `launch_of` (outside the lock: it reads the disk). `None`: not
    /// recorded yet.
    fn launches_to_learn(
        &self,
        session_id: SessionId,
        signals: &[AgentSignal],
        launch_of: impl Fn(&Path) -> Option<AgentLaunch>,
    ) -> HashMap<PathBuf, Option<AgentLaunch>> {
        let mut agents = signals.iter().filter_map(AgentSignal::agent).peekable();
        if agents.peek().is_none() {
            return HashMap::new();
        }
        let known = self.repository.get(session_id);
        agents
            .filter(|agent| {
                known
                    .as_ref()
                    .is_none_or(|known| !known.knows_launch_of(&agent.id))
            })
            .filter_map(|agent| agent.transcript.clone())
            .map(|transcript| {
                let launch = launch_of(&transcript);
                (transcript, launch)
            })
            .collect()
    }

    /// What the disk says of every running subagent, by its transcript (outside the lock). Only
    /// for one stalled or silent at `now` is it asked whether it finished: a running one tells by
    /// itself.
    fn transcript_records(
        &self,
        now: Timestamp,
        thresholds: &StallThresholds,
        transcripts: &dyn AgentTranscriptReader,
    ) -> HashMap<PathBuf, TranscriptRecord> {
        self.repository
            .all()
            .iter()
            .flat_map(SessionAgents::runs)
            .filter(|run| run.is_active())
            .filter_map(|run| {
                let transcript = run.transcript()?;
                let last_write = transcripts.last_write(transcript);
                let finished_at = run
                    .is_flagged_at(now, thresholds, last_write)
                    .then(|| transcripts.finished_at(transcript))
                    .flatten();
                let record = TranscriptRecord {
                    last_write,
                    finished_at,
                };
                Some((transcript.to_path_buf(), record))
            })
            .collect()
    }

    fn publish(&self, events: Vec<AgentEvent>) {
        for event in events {
            tracing::debug!(
                kind = event.kind(),
                agent_id = %event.run().id(),
                session_id = %event.run().session_id(),
                "subagent changed"
            );
            self.events.publish(event);
        }
    }
}
