use agents::ToolCall;
use serde::Serialize;

use crate::application::mappers::pending_request_kind_view::PendingRequestKindView;
use crate::application::mappers::permission_suggestion_view::PermissionSuggestionView;
use crate::application::mappers::request_detail_view::RequestDetailView;
use crate::domain::model::pending_request::PendingRequest;

/// A request waiting for the user, as the inbox shows it. Answer it with
/// `answerPendingRequest(sessionId, id, …)`; open its session (and subagent) to answer in the
/// terminal instead. An `openSession` one with a tool (a subagent's whose hook waited in full) is
/// answered in the terminal only. Times are ms since the Unix epoch.
#[derive(Debug, Clone, PartialEq, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct PendingRequestView {
    pub id: String,
    pub session_id: String,
    pub kind: PendingRequestKindView,
    /// The subagent asking (Claude's `agent_id`); `null`: the session's main agent.
    pub agent_id: Option<String>,
    /// `general-purpose`, `Explore`…, when a subagent asks.
    pub agent_type: Option<String>,
    /// What the subagent was asked to do, when known.
    pub agent_description: Option<String>,
    /// `Bash`, `Edit`, `AskUserQuestion`…; `null` for a session that only says it waits.
    pub tool_name: Option<String>,
    /// One line: the command, the file, the URL… (empty when there is nothing to say).
    pub summary: String,
    pub detail: RequestDetailView,
    /// The fields of the tool input that `detail` does not show, by path (`timeout`,
    /// `questions[0].options[1].preview`): an allow approves them too, so say so and offer
    /// `toolInputJson`. Read from the input itself, so a newer CLI's fields are in it.
    pub unshown_fields: Vec<String>,
    /// The tool input as Claude sent it, pretty-printed JSON (`null` for `openSession`).
    pub tool_input_json: String,
    /// Claude's "always allow …" suggestions (`allowAlways` takes the index).
    pub suggestions: Vec<PermissionSuggestionView>,
    /// The folder the session worked in when it asked.
    pub cwd: Option<String>,
    pub received_at: f64,
}

impl From<&PendingRequest> for PendingRequestView {
    fn from(request: &PendingRequest) -> Self {
        let agent = request.agent();
        let (detail, unshown_fields) = RequestDetailView::of(request);
        Self {
            id: request.id().to_string(),
            session_id: request.session_id().to_string(),
            kind: request.kind().into(),
            agent_id: agent.map(|agent| agent.agent_id.clone()),
            agent_type: agent.and_then(|agent| agent.agent_type.clone()),
            agent_description: agent.and_then(|agent| agent.description.clone()),
            tool_name: request.tool_name().map(str::to_owned),
            summary: request
                .tool_name()
                .map(|tool| ToolCall::new(tool, request.tool_input()).summary)
                .unwrap_or_default(),
            detail,
            unshown_fields,
            tool_input_json: serde_json::to_string_pretty(request.tool_input()).unwrap_or_default(),
            suggestions: request
                .suggestions()
                .iter()
                .map(PermissionSuggestionView::from)
                .collect(),
            cwd: request.cwd().map(|cwd| cwd.display().to_string()),
            received_at: request.received_at().as_ui_millis(),
        }
    }
}
