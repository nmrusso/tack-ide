use serde::Serialize;
use serde_json::Value;

/// One of Claude's "always allow …" suggestions (`permission_suggestions`), as given: `kind` is
/// its `type` (`addRules`, `setMode`, `addDirectories`…); the fields that type uses are filled,
/// the others empty. Answer with `allowAlways` and its index.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct PermissionSuggestionView {
    pub kind: String,
    /// `allow`, `deny` or `ask` (rules).
    pub behavior: Option<String>,
    /// Where it is kept: `localSettings` (the project's `.claude/settings.local.json`),
    /// `projectSettings`, `userSettings` or `session`.
    pub destination: Option<String>,
    pub rules: Vec<PermissionRuleView>,
    /// `setMode`: the permission mode.
    pub mode: Option<String>,
    /// `addDirectories`.
    pub directories: Vec<String>,
}

/// A permission rule: a tool and, optionally, what of it (`Bash` + `npm test:*`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct PermissionRuleView {
    pub tool_name: String,
    pub rule_content: Option<String>,
}

impl From<&Value> for PermissionSuggestionView {
    fn from(suggestion: &Value) -> Self {
        let strings = |key: &str| -> Vec<String> {
            suggestion
                .get(key)
                .and_then(Value::as_array)
                .map(|items| {
                    items
                        .iter()
                        .filter_map(|item| item.as_str().map(str::to_owned))
                        .collect()
                })
                .unwrap_or_default()
        };
        Self {
            kind: text(suggestion, "type").unwrap_or_default(),
            behavior: text(suggestion, "behavior"),
            destination: text(suggestion, "destination"),
            rules: suggestion
                .get("rules")
                .and_then(Value::as_array)
                .map(|rules| {
                    rules
                        .iter()
                        .filter_map(|rule| {
                            Some(PermissionRuleView {
                                tool_name: text(rule, "toolName")?,
                                rule_content: text(rule, "ruleContent"),
                            })
                        })
                        .collect()
                })
                .unwrap_or_default(),
            mode: text(suggestion, "mode"),
            directories: strings("directories"),
        }
    }
}

fn text(value: &Value, key: &str) -> Option<String> {
    value.get(key).and_then(Value::as_str).map(str::to_owned)
}
