use std::path::{Path, PathBuf};

use serde_json::Value;

/// One installed plugin, as Claude Code records it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct PluginInstall {
    /// `<plugin>@<marketplace>`, the key `enabledPlugins` uses.
    pub(crate) key: String,
    pub(crate) path: PathBuf,
    /// The project it was installed for (`project` / `local` scope); `None`: the user's.
    pub(crate) project: Option<PathBuf>,
}

impl PluginInstall {
    /// The plugin's name: its key before `@`.
    pub(crate) fn name(&self) -> &str {
        self.key.split('@').next().unwrap_or(&self.key)
    }

    /// Available to a session working in `root`: installed for the user, or for that project.
    pub(crate) fn applies_to(&self, root: Option<&Path>) -> bool {
        match &self.project {
            None => true,
            Some(project) => root.is_some_and(|root| shared::is_same_path(root, project)),
        }
    }
}

/// `~/.claude/plugins/installed_plugins.json`, read tolerantly. Version 2 (Claude Code 2.x):
/// `{ "version": 2, "plugins": { "<plugin>@<marketplace>": [ { "scope", "installPath",
/// "projectPath"?, … } ] } }`; version 1 had one object per key instead of a list. Unknown
/// fields are ignored; an entry without an `installPath` is skipped; a relative `installPath`
/// is taken from `plugins_dir`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(crate) struct InstalledPlugins {
    installs: Vec<PluginInstall>,
}

impl InstalledPlugins {
    pub(crate) fn from_json(text: &str, plugins_dir: &Path) -> Self {
        let Ok(document) = serde_json::from_str::<Value>(text) else {
            tracing::warn!("installed_plugins.json is not JSON; no plugins listed");
            return Self::default();
        };
        let Some(plugins) = document.get("plugins").and_then(Value::as_object) else {
            return Self::default();
        };
        let mut installs = Vec::new();
        for (key, entries) in plugins {
            let entries: Vec<&Value> = match entries {
                Value::Array(list) => list.iter().collect(),
                single @ Value::Object(_) => vec![single],
                _ => continue,
            };
            for entry in entries {
                let Some(path) = entry.get("installPath").and_then(Value::as_str) else {
                    continue;
                };
                let scope = entry.get("scope").and_then(Value::as_str).unwrap_or("user");
                let project = match scope {
                    "project" | "local" => match entry.get("projectPath").and_then(Value::as_str) {
                        Some(project) => Some(PathBuf::from(project)),
                        // Installed for a project it does not name: no session can tell.
                        None => continue,
                    },
                    _ => None,
                };
                installs.push(PluginInstall {
                    key: key.clone(),
                    path: plugins_dir.join(path),
                    project,
                });
            }
        }
        Self { installs }
    }

    /// The installs available in `root` (the last one recorded per plugin, the project's over
    /// the user's).
    pub(crate) fn for_root(&self, root: Option<&Path>) -> Vec<&PluginInstall> {
        let mut chosen: Vec<&PluginInstall> = Vec::new();
        for install in self
            .installs
            .iter()
            .filter(|install| install.applies_to(root))
        {
            match chosen.iter_mut().find(|other| other.key == install.key) {
                Some(other) if other.project.is_none() || install.project.is_some() => {
                    *other = install;
                }
                Some(_) => {}
                None => chosen.push(install),
            }
        }
        chosen
    }
}
