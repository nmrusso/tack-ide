use serde_json::Value;

/// One line of `claude -p --output-format stream-json --verbose --include-partial-messages`,
/// as far as the assistant cares. Lines of subagents (`parent_tool_use_id` set) and anything
/// else (`system`, `user` tool results, other stream events, lines that are not JSON) are
/// `Other`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum ClaudeStreamLine {
    /// `stream_event` → `content_block_delta` → `text_delta`: more text as it is written.
    TextDelta(String),
    /// A complete `assistant` message: its text blocks and its tool uses (name, target).
    Message {
        texts: Vec<String>,
        tools: Vec<(String, Option<String>)>,
    },
    /// The final `result`: its text (or its errors) and whether it is an error.
    Result {
        is_error: bool,
        text: String,
    },
    Other,
}

impl ClaudeStreamLine {
    pub(crate) fn parse(line: &str) -> Self {
        let Ok(value) = serde_json::from_str::<Value>(line) else {
            return Self::Other;
        };
        if value
            .get("parent_tool_use_id")
            .is_some_and(|parent| !parent.is_null())
        {
            return Self::Other;
        }
        match value.get("type").and_then(Value::as_str) {
            Some("stream_event") => Self::delta(&value),
            Some("assistant") => Self::message(&value),
            Some("result") => Self::result(&value),
            _ => Self::Other,
        }
    }

    fn delta(value: &Value) -> Self {
        let event = &value["event"];
        if event["type"] != "content_block_delta" || event["delta"]["type"] != "text_delta" {
            return Self::Other;
        }
        event["delta"]["text"]
            .as_str()
            .filter(|text| !text.is_empty())
            .map_or(Self::Other, |text| Self::TextDelta(text.to_owned()))
    }

    fn message(value: &Value) -> Self {
        let Some(blocks) = value["message"]["content"].as_array() else {
            return Self::Other;
        };
        let mut texts = Vec::new();
        let mut tools = Vec::new();
        for block in blocks {
            match block["type"].as_str() {
                Some("text") => {
                    if let Some(text) = block["text"].as_str().filter(|text| !text.is_empty()) {
                        texts.push(text.to_owned());
                    }
                }
                Some("tool_use") => {
                    let name = block["name"].as_str().unwrap_or("tool").to_owned();
                    tools.push((name, tool_target(&block["input"])));
                }
                _ => {}
            }
        }
        Self::Message { texts, tools }
    }

    fn result(value: &Value) -> Self {
        let is_error = value["is_error"].as_bool().unwrap_or(false)
            || value["subtype"]
                .as_str()
                .is_some_and(|subtype| subtype != "success");
        let text = value["result"]
            .as_str()
            .map(str::to_owned)
            .or_else(|| {
                value["errors"].as_array().map(|errors| {
                    errors
                        .iter()
                        .filter_map(Value::as_str)
                        .collect::<Vec<_>>()
                        .join("; ")
                })
            })
            .filter(|text| !text.is_empty())
            .or_else(|| value["subtype"].as_str().map(str::to_owned))
            .unwrap_or_default();
        Self::Result { is_error, text }
    }
}

/// What a tool works on: a path, a pattern, a command, a query, when its input says.
fn tool_target(input: &Value) -> Option<String> {
    [
        "file_path",
        "pattern",
        "path",
        "command",
        "query",
        "url",
        "skill",
    ]
    .iter()
    .find_map(|key| input[key].as_str())
    .filter(|target| !target.is_empty())
    .map(str::to_owned)
}
