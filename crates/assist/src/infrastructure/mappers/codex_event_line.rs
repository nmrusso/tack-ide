use serde_json::Value;

/// One line of `codex exec --json` (JSON Lines: `thread.started`, `turn.started`,
/// `item.started` / `item.updated` / `item.completed`, `turn.completed`, `turn.failed`,
/// `error`), as far as the assistant cares. Anything else (reasoning, usage, lines that are not
/// JSON) is `Other`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum CodexEventLine {
    /// A completed agent message (the last one is the answer).
    AgentMessage(String),
    /// A tool started: a shell command, an MCP tool, a web search, a file change.
    Tool {
        tool: String,
        target: Option<String>,
    },
    TurnCompleted,
    /// The turn failed, with its message.
    TurnFailed(String),
    /// An error event (may be transient: the turn can still complete).
    Error(String),
    Other,
}

impl CodexEventLine {
    pub(crate) fn parse(line: &str) -> Self {
        let Ok(value) = serde_json::from_str::<Value>(line) else {
            return Self::Other;
        };
        match value["type"].as_str() {
            Some("item.started") => Self::started(&value["item"]),
            Some("item.completed") => Self::completed(&value["item"]),
            Some("turn.completed") => Self::TurnCompleted,
            Some("turn.failed") => Self::TurnFailed(
                value["error"]["message"]
                    .as_str()
                    .unwrap_or("the turn failed")
                    .to_owned(),
            ),
            Some("error") => Self::Error(value["message"].as_str().unwrap_or("error").to_owned()),
            _ => Self::Other,
        }
    }

    fn started(item: &Value) -> Self {
        let text = |key: &str| item[key].as_str().map(str::to_owned);
        match item_type(item) {
            Some("command_execution") => Self::Tool {
                tool: "shell".to_owned(),
                target: text("command"),
            },
            Some("mcp_tool_call") => Self::Tool {
                tool: text("tool").unwrap_or_else(|| "mcp".to_owned()),
                target: text("server"),
            },
            Some("web_search") => Self::Tool {
                tool: "web_search".to_owned(),
                target: text("query"),
            },
            Some("file_change") => Self::Tool {
                tool: "file_change".to_owned(),
                target: item["changes"][0]["path"].as_str().map(str::to_owned),
            },
            _ => Self::Other,
        }
    }

    fn completed(item: &Value) -> Self {
        match item_type(item) {
            Some("agent_message" | "assistant_message") => item["text"]
                .as_str()
                .map_or(Self::Other, |text| Self::AgentMessage(text.to_owned())),
            _ => Self::Other,
        }
    }
}

/// The item's kind (`type`; older Codex releases said `item_type`).
fn item_type(item: &Value) -> Option<&str> {
    item["type"].as_str().or_else(|| item["item_type"].as_str())
}
