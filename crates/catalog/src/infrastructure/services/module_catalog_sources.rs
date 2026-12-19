use std::path::{Path, PathBuf};
use std::sync::Arc;

use files::{FileSystem, FilesError};

use crate::application::ports::catalog_sources::CatalogSources;
use crate::domain::model::catalog_item::CatalogItem;
use crate::domain::types::catalog_error::CatalogError;
use crate::domain::types::catalog_file::CatalogFile;
use crate::domain::types::catalog_item_kind::CatalogItemKind;
use crate::domain::types::catalog_scope::CatalogScope;
use crate::domain::types::catalog_source::CatalogSource;
use crate::domain::types::watch_target::WatchTarget;
use crate::infrastructure::mappers::enabled_plugins::EnabledPlugins;
use crate::infrastructure::mappers::installed_plugins::InstalledPlugins;
use crate::infrastructure::services::source_definitions::SourceDefinitions;

/// How deep commands are looked for under `commands/` (Claude Code allows subfolders).
const COMMAND_DEPTH: usize = 4;
/// How deep agents are looked for under `agents/`.
const AGENT_DEPTH: usize = 3;
/// Larger definition files are not read.
const MAX_FILE_BYTES: u64 = 1024 * 1024;
/// Larger plugin metadata or settings files are not read.
const MAX_JSON_BYTES: u64 = 8 * 1024 * 1024;
/// A definition's header is read this much first, four times more each time it is not all
/// there…
const HEADER_CHUNK: u64 = 4 * 1024;
/// …up to this much.
const MAX_HEADER_BYTES: u64 = 64 * 1024;

/// `CatalogSources` over the Files module's contract (its `FileSystem` port), the layouts of Claude Code and Codex (as found on disk,
/// 2026-12-14):
///
/// - Claude (`<home>` is `~/.claude` for the user, `<root>/.claude` for the project, a
///   plugin's install folder for a plugin): `skills/<name>/SKILL.md`, `commands/**/<name>.md`,
///   `agents/**/<name>.md`. Folders starting with `.` are skipped.
/// - Plugins: `~/.claude/plugins/installed_plugins.json` says where each is installed; those
///   `enabledPlugins` turns on (user settings, then the project's) are listed.
/// - Codex (`~/.codex`): `prompts/<name>.md`, `skills/<name>/SKILL.md` and the bundled
///   `skills/.system/<name>/SKILL.md`; and the project's `AGENTS.md`.
///
/// Symlinked folders and files are followed (users link skills from elsewhere), each real file
/// listed once per source (`SourceDefinitions`). A listing reads only each definition's header.
pub(crate) struct ModuleCatalogSources {
    files: Arc<dyn FileSystem>,
    claude_home: PathBuf,
    codex_home: PathBuf,
}

impl ModuleCatalogSources {
    pub(crate) fn new(
        files: Arc<dyn FileSystem>,
        claude_home: PathBuf,
        codex_home: PathBuf,
    ) -> Self {
        Self {
            files,
            claude_home,
            codex_home,
        }
    }

    fn plugins_dir(&self) -> PathBuf {
        self.claude_home.join("plugins")
    }

    /// The enabled plugins available in `root`: `(name, install folder)`.
    fn enabled_plugins(&self, root: Option<&Path>) -> Vec<(String, PathBuf)> {
        let Some(installed) = self.read_small(&self.plugins_dir().join("installed_plugins.json"))
        else {
            return Vec::new();
        };
        let installed = InstalledPlugins::from_json(&installed, &self.plugins_dir());
        let mut enabled = EnabledPlugins::default();
        let mut settings = vec![self.claude_home.join("settings.json")];
        if let Some(root) = root {
            settings.push(root.join(".claude/settings.json"));
            settings.push(root.join(".claude/settings.local.json"));
        }
        for file in settings {
            if let Some(text) = self.read_small(&file) {
                enabled.apply(&text);
            }
        }
        installed
            .for_root(root)
            .into_iter()
            .filter(|install| enabled.is_enabled(&install.key))
            .map(|install| (install.name().to_owned(), install.path.clone()))
            .collect()
    }

    /// The skills, commands and agents of a Claude folder.
    fn claude_folder(&self, home: &Path, source: CatalogSource) -> Vec<CatalogFile> {
        let mut definitions = SourceDefinitions::new(self.files.as_ref(), source, home);
        definitions.skills("skills");
        definitions.markdown_files(CatalogItemKind::Command, "commands", COMMAND_DEPTH);
        definitions.markdown_files(CatalogItemKind::Agent, "agents", AGENT_DEPTH);
        definitions.into_files()
    }

    /// The prompts and skills of the Codex folder.
    fn codex_folder(&self) -> Vec<CatalogFile> {
        let mut definitions =
            SourceDefinitions::new(self.files.as_ref(), CatalogSource::Codex, &self.codex_home);
        definitions.markdown_files(CatalogItemKind::Prompt, "prompts", 1);
        definitions.skills("skills");
        definitions.skills("skills/.system");
        definitions.into_files()
    }

    /// The instructions Codex reads in a project.
    fn codex_instructions(&self, root: &Path) -> Vec<CatalogFile> {
        let mut definitions =
            SourceDefinitions::new(self.files.as_ref(), CatalogSource::Codex, root);
        definitions.file(
            CatalogItemKind::Instructions,
            root.join("AGENTS.md"),
            "AGENTS.md".to_owned(),
        );
        definitions.into_files()
    }

    /// A small JSON file's text; `None` when it is missing, too large or unreadable.
    fn read_small(&self, path: &Path) -> Option<String> {
        match self.read_limited(path, MAX_JSON_BYTES) {
            Ok(text) => Some(text),
            Err(CatalogError::NotFound(_)) => None,
            Err(error) => {
                tracing::warn!(%error, "Claude metadata not readable");
                None
            }
        }
    }

    fn read_limited(&self, path: &Path, limit: u64) -> Result<String, CatalogError> {
        let bytes = self
            .files
            .read_text_capped(anywhere(path), path, limit)
            .map_err(|error| catalog_error(path, error))?;
        Ok(String::from_utf8_lossy(&bytes).into_owned())
    }
}

impl CatalogSources for ModuleCatalogSources {
    fn locate(&self, root: Option<&Path>) -> Vec<CatalogFile> {
        let mut found = Vec::new();
        if let Some(root) = root {
            found.extend(self.claude_folder(&root.join(".claude"), CatalogSource::Project));
        }
        found.extend(self.claude_folder(&self.claude_home, CatalogSource::User));
        for (plugin, folder) in self.enabled_plugins(root) {
            found.extend(self.claude_folder(&folder, CatalogSource::Plugin(plugin)));
        }
        found.extend(self.codex_folder());
        if let Some(root) = root {
            found.extend(self.codex_instructions(root));
        }
        found
    }

    fn read(&self, path: &Path) -> Result<String, CatalogError> {
        self.read_limited(path, MAX_FILE_BYTES)
    }

    fn read_header(&self, path: &Path) -> Result<String, CatalogError> {
        let mut max = HEADER_CHUNK;
        loop {
            let head = self
                .files
                .read_head(anywhere(path), path, max)
                .map_err(|error| catalog_error(path, error))?;
            let whole_file = (head.len() as u64) < max;
            let text = String::from_utf8_lossy(&head).into_owned();
            if whole_file
                || max >= MAX_HEADER_BYTES
                || CatalogItem::listing_header_len(&text).is_some()
            {
                return Ok(text);
            }
            max = max.saturating_mul(4).min(MAX_HEADER_BYTES);
        }
    }

    fn watch_targets(&self, scope: &CatalogScope) -> Vec<WatchTarget> {
        match scope {
            CatalogScope::User => vec![
                WatchTarget::new(
                    &self.claude_home,
                    &["skills", "commands", "agents", "settings.json"],
                ),
                WatchTarget::new(self.plugins_dir(), &["installed_plugins.json"]),
                WatchTarget::new(&self.codex_home, &["prompts", "skills"]),
            ],
            CatalogScope::Project(root) => vec![
                WatchTarget::new(root, &["AGENTS.md"]),
                WatchTarget::new(
                    root.join(".claude"),
                    &[
                        "skills",
                        "commands",
                        "agents",
                        "settings.json",
                        "settings.local.json",
                    ],
                ),
            ],
        }
    }
}

/// The root `path` is read in: definitions are wherever their folders lead (symlinks followed),
/// so any path is inside the root of its own file system (`/`; on Windows its drive, `C:\\`).
fn anywhere(path: &Path) -> &Path {
    path.ancestors().last().unwrap_or(path)
}

/// What reading `path` through the Files module failed with: missing or not a file is
/// `NotFound`, over the cap `TooLarge`, anything else `Io` with the failure as its cause.
fn catalog_error(path: &Path, error: FilesError) -> CatalogError {
    match error {
        FilesError::NotFound(_) | FilesError::NotAFile(_) | FilesError::NotADirectory(_) => {
            CatalogError::NotFound(path.display().to_string())
        }
        FilesError::TooLarge { size, .. } => CatalogError::TooLarge {
            path: path.display().to_string(),
            bytes: size,
        },
        other => CatalogError::io(path, other),
    }
}
