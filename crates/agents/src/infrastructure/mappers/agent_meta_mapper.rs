//! Claude's `agent-<id>.meta.json` → the subagent's `AgentLaunch` (`toolUseId`, `description`,
//! `agentType`; every other key ignored). Without a `toolUseId` it says nothing about the launch.

use serde_json::Value;

use crate::domain::types::agent_launch::AgentLaunch;

/// `Ok(None)` when it names no launch; `Err` when it is not JSON.
pub(crate) fn launch(text: &str) -> Result<Option<AgentLaunch>, serde_json::Error> {
    let meta: Value = serde_json::from_str(text)?;
    // A blank value names nothing.
    let field = |key: &str| {
        meta.get(key)
            .and_then(Value::as_str)
            .map(str::trim)
            .filter(|text| !text.is_empty())
            .map(str::to_owned)
    };
    Ok(field("toolUseId").map(|tool_use_id| AgentLaunch {
        tool_use_id,
        description: field("description"),
        agent_type: field("agentType"),
    }))
}
