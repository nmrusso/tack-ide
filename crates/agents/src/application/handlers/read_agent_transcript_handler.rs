use std::sync::Arc;

use crate::application::mappers::transcript_page_view::TranscriptPageView;
use crate::application::ports::agent_transcript_reader::AgentTranscriptReader;
use crate::application::queries::read_agent_transcript_query::ReadAgentTranscriptQuery;
use crate::application::services::agent_runs::AgentRuns;
use crate::application::validations::ids::{agent_id, session_id};
use crate::domain::types::agent_error::AgentError;
use crate::domain::types::transcript_start::TranscriptStart;

/// A page of a subagent's transcript (`PAGE_LINES` lines), as readable entries.
#[derive(Clone)]
pub struct ReadAgentTranscriptHandler {
    runs: AgentRuns,
    transcripts: Arc<dyn AgentTranscriptReader>,
}

impl ReadAgentTranscriptHandler {
    /// Lines per page.
    pub const PAGE_LINES: u32 = 200;

    pub(crate) fn new(runs: AgentRuns, transcripts: Arc<dyn AgentTranscriptReader>) -> Self {
        Self { runs, transcripts }
    }

    pub fn handle(
        &self,
        query: ReadAgentTranscriptQuery,
    ) -> Result<TranscriptPageView, AgentError> {
        let session_id = session_id(&query.session_id)?;
        let agent_id = agent_id(&query.agent_id)?;
        let run = self.runs.find(session_id, &agent_id)?;
        let path = run
            .transcript()
            .ok_or_else(|| AgentError::NoTranscript(agent_id.clone()))?;
        let start = query
            .from_line
            .map_or(TranscriptStart::Tail, TranscriptStart::Line);
        let page = self.transcripts.read(path, start, Self::PAGE_LINES)?;
        Ok(TranscriptPageView::from(&page))
    }
}
