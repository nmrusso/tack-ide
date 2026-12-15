use std::collections::HashMap;

use serde_json::Value;

/// Which plugins are on: the `enabledPlugins` map (`"<plugin>@<marketplace>": true | false`)
/// of the user's `settings.json`, overridden by the project's `.claude/settings.json` and then
/// its `.claude/settings.local.json` (as Claude Code layers its settings). Tolerant: a file
/// that is not JSON, or a value that is not a boolean, changes nothing.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(crate) struct EnabledPlugins {
    enabled: HashMap<String, bool>,
}

impl EnabledPlugins {
    /// Applies one settings file over what is known so far.
    pub(crate) fn apply(&mut self, settings_json: &str) {
        let Ok(document) = serde_json::from_str::<Value>(settings_json) else {
            tracing::warn!("a Claude settings file is not JSON; its enabled plugins are ignored");
            return;
        };
        let Some(plugins) = document.get("enabledPlugins").and_then(Value::as_object) else {
            return;
        };
        for (key, value) in plugins {
            if let Some(on) = value.as_bool() {
                self.enabled.insert(key.clone(), on);
            }
        }
    }

    pub(crate) fn is_enabled(&self, key: &str) -> bool {
        self.enabled.get(key).copied().unwrap_or(false)
    }
}
