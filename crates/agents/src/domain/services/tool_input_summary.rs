//! One line that says what a tool call does, from the tool's raw input: the command of `Bash`,
//! the file of `Read`/`Edit`/`Write`, the pattern of `Grep`/`Glob`, the URL of `WebFetch`… At
//! most `MAX_CHARS` characters, whitespace collapsed; an unknown tool shows its first text input.

use providers::ClaudeTool;
use serde_json::{Map, Value};

pub const MAX_CHARS: usize = 120;

/// Inputs tried, in order, for tools without a rule of their own (MCP tools, newer tools).
const FALLBACK_KEYS: [&str; 10] = [
    "description",
    "command",
    "file_path",
    "path",
    "pattern",
    "query",
    "url",
    "skill",
    "prompt",
    "name",
];

pub fn of(tool_name: &str, input: &Value) -> String {
    let Some(input) = input.as_object() else {
        return String::new();
    };
    let text = |key: &str| input.get(key).and_then(Value::as_str);
    let summary = ClaudeTool::from_name(tool_name).and_then(|tool| match tool {
        ClaudeTool::Bash => text("command").map(str::to_owned),
        ClaudeTool::Read | ClaudeTool::Edit | ClaudeTool::Write | ClaudeTool::MultiEdit => {
            text("file_path").map(str::to_owned)
        }
        ClaudeTool::NotebookEdit | ClaudeTool::NotebookRead => {
            text("notebook_path").map(str::to_owned)
        }
        ClaudeTool::Grep => text("pattern").map(|pattern| match text("path") {
            Some(path) => format!("{pattern} in {path}"),
            None => pattern.to_owned(),
        }),
        ClaudeTool::Glob => text("pattern").map(str::to_owned),
        ClaudeTool::WebFetch => text("url").map(str::to_owned),
        ClaudeTool::WebSearch => text("query").map(str::to_owned),
        ClaudeTool::Agent | ClaudeTool::Task => text("description").map(str::to_owned),
        ClaudeTool::Skill => text("skill").map(str::to_owned),
        ClaudeTool::TodoWrite => input
            .get("todos")
            .and_then(Value::as_array)
            .map(|todos| format!("{} todos", todos.len())),
        ClaudeTool::AskUserQuestion | ClaudeTool::ExitPlanMode => None,
    });
    let summary = summary.or_else(|| fallback(input)).unwrap_or_default();
    one_line(&summary)
}

fn fallback(input: &Map<String, Value>) -> Option<String> {
    FALLBACK_KEYS
        .iter()
        .find_map(|key| input.get(*key).and_then(Value::as_str))
        .or_else(|| input.values().find_map(Value::as_str))
        .map(str::to_owned)
}

/// Whitespace (newlines included) collapsed to single spaces; cut with `…`.
fn one_line(text: &str) -> String {
    let collapsed = text.split_whitespace().collect::<Vec<_>>().join(" ");
    if collapsed.chars().count() <= MAX_CHARS {
        return collapsed;
    }
    let mut cut: String = collapsed.chars().take(MAX_CHARS - 1).collect();
    cut.push('…');
    cut
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn bash_shows_its_command_on_one_line() {
        let input = json!({ "command": "cd app &&\n  pnpm test", "description": "Run tests" });
        assert_eq!(of("Bash", &input), "cd app && pnpm test");
    }

    #[test]
    fn a_long_command_is_cut() {
        let input = json!({ "command": "x".repeat(500) });
        let summary = of("Bash", &input);
        assert_eq!(summary.chars().count(), MAX_CHARS);
        assert!(summary.ends_with('…'));
    }

    #[test]
    fn cutting_never_splits_a_character() {
        let input = json!({ "command": "ñ".repeat(300) });
        let summary = of("Bash", &input);
        assert_eq!(summary.chars().count(), MAX_CHARS);
    }

    #[test]
    fn file_tools_show_their_path() {
        let input =
            json!({ "file_path": "/repo/src/main.rs", "old_string": "a", "new_string": "b" });
        assert_eq!(of("Read", &input), "/repo/src/main.rs");
        assert_eq!(of("Edit", &input), "/repo/src/main.rs");
        assert_eq!(of("Write", &input), "/repo/src/main.rs");
        let notebook = json!({ "notebook_path": "/repo/a.ipynb" });
        assert_eq!(of("NotebookEdit", &notebook), "/repo/a.ipynb");
    }

    #[test]
    fn search_tools_show_their_pattern() {
        assert_eq!(
            of("Grep", &json!({ "pattern": "fn main", "path": "src" })),
            "fn main in src"
        );
        assert_eq!(of("Grep", &json!({ "pattern": "TODO" })), "TODO");
        assert_eq!(of("Glob", &json!({ "pattern": "**/*.rs" })), "**/*.rs");
    }

    #[test]
    fn web_agent_skill_and_todo_tools() {
        assert_eq!(
            of(
                "WebFetch",
                &json!({ "url": "https://example.com", "prompt": "x" })
            ),
            "https://example.com"
        );
        assert_eq!(of("WebSearch", &json!({ "query": "tauri" })), "tauri");
        assert_eq!(
            of(
                "Agent",
                &json!({ "description": "Count files", "prompt": "…" })
            ),
            "Count files"
        );
        assert_eq!(of("Skill", &json!({ "skill": "arch-check" })), "arch-check");
        assert_eq!(of("TodoWrite", &json!({ "todos": [{}, {}] })), "2 todos");
    }

    #[test]
    fn an_unknown_tool_shows_its_first_known_text_input() {
        let input = json!({ "limit": 3, "query": "open issues" });
        assert_eq!(of("mcp__tracker__search", &input), "open issues");
        let other = json!({ "limit": 3, "anything": "value" });
        assert_eq!(of("NewTool", &other), "value");
    }

    #[test]
    fn no_object_input_gives_an_empty_summary() {
        assert_eq!(of("Bash", &Value::Null), "");
        assert_eq!(of("Bash", &json!({ "command": 3 })), "");
    }
}
