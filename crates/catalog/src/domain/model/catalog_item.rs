use std::path::{Path, PathBuf};

use crate::domain::model::frontmatter::Frontmatter;
use crate::domain::types::catalog_file::CatalogFile;
use crate::domain::types::catalog_item_kind::CatalogItemKind;
use crate::domain::types::catalog_source::CatalogSource;
use crate::domain::types::shadowing::Shadowing;

/// The longest description kept (in characters); the file has the rest.
const MAX_DESCRIPTION: usize = 300;

/// A skill, slash command, agent definition, Codex prompt or `AGENTS.md` a session can use.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CatalogItem {
    kind: CatalogItemKind,
    name: String,
    qualified_name: String,
    description: String,
    source: CatalogSource,
    path: PathBuf,
    frontmatter: Frontmatter,
    shadowed_by: Option<Shadowing>,
}

impl CatalogItem {
    /// The item `file` defines, from its text.
    ///
    /// - Name: a skill's or an agent's frontmatter `name` when it is a usable name (no spaces,
    ///   `:` or `/`), else the location's (folder or file stem); commands and prompts are named
    ///   by their file.
    /// - Qualified name: `<plugin>:<name>` for a plugin's item, `prompts:<name>` for a Codex
    ///   prompt, else the name.
    /// - Description: the frontmatter's `description`, else the body's first line of text.
    pub fn from_file(file: CatalogFile, text: &str) -> Self {
        let (frontmatter, body) = Frontmatter::split(text);
        let name = match file.kind {
            CatalogItemKind::Skill | CatalogItemKind::Agent => frontmatter
                .get("name")
                .map(str::trim)
                .filter(|name| is_usable_name(name))
                .map_or_else(|| file.default_name.clone(), str::to_owned),
            _ => file.default_name.clone(),
        };
        let qualified_name = match (&file.source, file.kind) {
            (CatalogSource::Plugin(plugin), _) => format!("{plugin}:{name}"),
            (CatalogSource::Codex, CatalogItemKind::Prompt) => format!("prompts:{name}"),
            _ => name.clone(),
        };
        let description = frontmatter
            .get("description")
            .map(str::trim)
            .filter(|description| !description.is_empty())
            .map_or_else(|| first_line(body), str::to_owned);
        Self {
            kind: file.kind,
            name,
            qualified_name,
            description: shorten(&description),
            source: file.source,
            path: file.path,
            frontmatter,
            shadowed_by: None,
        }
    }

    pub fn kind(&self) -> CatalogItemKind {
        self.kind
    }

    pub fn name(&self) -> &str {
        &self.name
    }

    pub fn qualified_name(&self) -> &str {
        &self.qualified_name
    }

    pub fn description(&self) -> &str {
        &self.description
    }

    pub fn source(&self) -> &CatalogSource {
        &self.source
    }

    pub fn path(&self) -> &Path {
        &self.path
    }

    pub fn frontmatter(&self) -> &Frontmatter {
        &self.frontmatter
    }

    pub fn shadowed_by(&self) -> Option<&Shadowing> {
        self.shadowed_by.as_ref()
    }

    pub fn is_shadowed(&self) -> bool {
        self.shadowed_by.is_some()
    }

    /// What typing it into a session's prompt looks like, ready for the user's arguments
    /// (never submitted): `/<qualified name> ` for Claude skills and commands and Codex prompts,
    /// `$<name> ` for Codex skills. `None` for what is not invoked by name: agents (asked for in
    /// a prompt), `AGENTS.md`, and skills marked `user-invocable: false`.
    pub fn invocation(&self) -> Option<String> {
        match self.kind {
            CatalogItemKind::Skill if self.is_hidden_from_users() => None,
            CatalogItemKind::Skill if self.source.is_codex() => Some(format!("${} ", self.name)),
            CatalogItemKind::Skill | CatalogItemKind::Command | CatalogItemKind::Prompt => {
                Some(format!("/{} ", self.qualified_name))
            }
            CatalogItemKind::Agent | CatalogItemKind::Instructions => None,
        }
    }

    /// Skills, commands and agents share names with others in their namespace; the key of that
    /// namespace (`None`: `AGENTS.md`, which never competes).
    pub(crate) fn namespace_key(&self) -> Option<(bool, u8, &str)> {
        (self.kind != CatalogItemKind::Instructions).then_some((
            self.source.is_codex(),
            self.kind.namespace(),
            self.qualified_name.as_str(),
        ))
    }

    /// Which of two same-named definitions wins: the lowest. A skill before a command; then by
    /// source, per kind: skills — the user's before the project's (Claude Code: managed >
    /// personal > project); commands and agents — the project's before the user's (agents:
    /// CLI-defined > project > user > plugin; commands: unverified, Claude reports the clash);
    /// plugins and Codex last (they never share a name with these).
    pub(crate) fn precedence(&self) -> (u8, u8, &Path) {
        #[expect(
            clippy::match_same_arms,
            reason = "one arm per (kind, source) reads as the precedence table; order matters"
        )]
        let source = match (self.kind, &self.source) {
            (CatalogItemKind::Skill, CatalogSource::User) => 0,
            (CatalogItemKind::Skill, CatalogSource::Project) => 1,
            (_, CatalogSource::Project) => 0,
            (_, CatalogSource::User) => 1,
            (_, CatalogSource::Plugin(_)) => 2,
            (_, CatalogSource::Codex) => 3,
        };
        (self.kind.rank(), source, &self.path)
    }

    pub(crate) fn shadow(&mut self, by: Shadowing) {
        self.shadowed_by = Some(by);
    }

    pub(crate) fn as_shadowing(&self) -> Shadowing {
        Shadowing {
            source: self.source.clone(),
            kind: self.kind,
            path: self.path.clone(),
        }
    }

    /// How much of a definition's text its listing (`from_file`) needs: the frontmatter, and
    /// the body up to its first line of text. `text` is the start of the file; `None` while
    /// that part is not all in it (the rest of the file is never needed: reading stops there).
    pub fn listing_header_len(text: &str) -> Option<usize> {
        let (_, body) = Frontmatter::split(text);
        let body_start = text.len() - body.len();
        if Frontmatter::opens(text) && body.len() == Frontmatter::without_bom(text).len() {
            // Not closed yet.
            return None;
        }
        let mut end = body_start;
        for line in body.split_inclusive('\n') {
            if !line.ends_with('\n') {
                return None;
            }
            end += line.len();
            if !line_text(line).is_empty() {
                return Some(end);
            }
        }
        None
    }

    fn is_hidden_from_users(&self) -> bool {
        self.frontmatter
            .get("user-invocable")
            .is_some_and(|value| value.trim().eq_ignore_ascii_case("false"))
    }
}

fn is_usable_name(name: &str) -> bool {
    !name.is_empty()
        && !name
            .contains(|character: char| character.is_whitespace() || matches!(character, ':' | '/'))
}

/// The body's first line of text, without a heading's `#`s.
fn first_line(body: &str) -> String {
    body.lines()
        .map(line_text)
        .find(|line| !line.is_empty())
        .unwrap_or_default()
        .to_owned()
}

/// What a line of the body says, without a heading's `#`s (empty: nothing).
fn line_text(line: &str) -> &str {
    line.trim().trim_start_matches('#').trim()
}

fn shorten(description: &str) -> String {
    match description.char_indices().nth(MAX_DESCRIPTION) {
        Some((cut, _)) => format!("{}…", description[..cut].trim_end()),
        None => description.to_owned(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn file(kind: CatalogItemKind, source: CatalogSource, default_name: &str) -> CatalogFile {
        CatalogFile {
            kind,
            source,
            path: PathBuf::from(format!("/defs/{default_name}.md")),
            default_name: default_name.to_owned(),
        }
    }

    #[test]
    fn the_listing_header_ends_after_the_first_line_of_text_of_the_body() {
        let skill = "---\nname: a\ndescription: b\n---\n\n# Title\nmore\n";
        assert_eq!(
            CatalogItem::listing_header_len(skill),
            Some("---\nname: a\ndescription: b\n---\n\n# Title\n".len())
        );
        let command = "\n#\n## Fix it\nSteps\n";
        assert_eq!(
            CatalogItem::listing_header_len(command),
            Some("\n#\n## Fix it\n".len())
        );
        let with_bom = "\u{feff}---\nname: a\n---\nText\n";
        assert_eq!(
            CatalogItem::listing_header_len(with_bom),
            Some(with_bom.len())
        );
    }

    #[test]
    fn the_listing_header_is_not_complete_before_that_line_ends() {
        for start in [
            "",
            "---",
            "---\nname: a\n",
            "---\nname: a\n---\n\n",
            "---\nname: a\n---\nText",
            "# Fix",
            "\u{feff}---\nname: a\n",
        ] {
            assert_eq!(CatalogItem::listing_header_len(start), None, "{start:?}");
        }
    }

    #[test]
    fn an_item_from_its_listing_header_is_the_item_from_its_whole_text() {
        let text = "---\nname: review\nargument-hint: [pr]\n---\nReviews a PR\n\nA long body…\n";
        let header = &text[..CatalogItem::listing_header_len(text).expect("complete")];
        let item = |text: &str| {
            CatalogItem::from_file(
                file(CatalogItemKind::Skill, CatalogSource::User, "folder"),
                text,
            )
        };
        assert_eq!(item(header), item(text));
    }

    #[test]
    fn a_skill_takes_its_frontmatter_name_and_description() {
        let item = CatalogItem::from_file(
            file(CatalogItemKind::Skill, CatalogSource::User, "folder"),
            "---\nname: arch-check\ndescription: Runs the gate\nmodel: opus\n---\n# Arch\n",
        );
        assert_eq!(item.name(), "arch-check");
        assert_eq!(item.qualified_name(), "arch-check");
        assert_eq!(item.description(), "Runs the gate");
        assert_eq!(item.frontmatter().get("model"), Some("opus"));
        assert_eq!(item.invocation().as_deref(), Some("/arch-check "));
        assert!(!item.is_shadowed());
    }

    #[test]
    fn an_unusable_frontmatter_name_falls_back_to_the_location() {
        let item = CatalogItem::from_file(
            file(CatalogItemKind::Skill, CatalogSource::Project, "deploy"),
            "---\nname: Deploy the app\n---\nShips it.\n",
        );
        assert_eq!(item.name(), "deploy");
        assert_eq!(item.description(), "Ships it.");
    }

    #[test]
    fn a_command_is_named_by_its_file_and_described_by_its_first_line() {
        let item = CatalogItem::from_file(
            file(
                CatalogItemKind::Command,
                CatalogSource::Project,
                "fix-issue",
            ),
            "\n# Fix an issue\n\nSteps…\n",
        );
        assert_eq!(item.name(), "fix-issue");
        assert_eq!(item.description(), "Fix an issue");
        assert_eq!(item.invocation().as_deref(), Some("/fix-issue "));
    }

    #[test]
    fn a_plugin_item_is_namespaced_by_its_plugin() {
        let item = CatalogItem::from_file(
            file(
                CatalogItemKind::Command,
                CatalogSource::Plugin("slack".to_owned()),
                "standup",
            ),
            "---\ndescription: Standup\n---\n",
        );
        assert_eq!(item.name(), "standup");
        assert_eq!(item.qualified_name(), "slack:standup");
        assert_eq!(item.invocation().as_deref(), Some("/slack:standup "));
    }

    #[test]
    fn codex_prompts_and_skills_are_invoked_codex_style() {
        let prompt = CatalogItem::from_file(
            file(CatalogItemKind::Prompt, CatalogSource::Codex, "draftpr"),
            "Draft a PR\n",
        );
        assert_eq!(prompt.qualified_name(), "prompts:draftpr");
        assert_eq!(prompt.invocation().as_deref(), Some("/prompts:draftpr "));
        let skill = CatalogItem::from_file(
            file(CatalogItemKind::Skill, CatalogSource::Codex, "imagegen"),
            "---\nname: imagegen\n---\n",
        );
        assert_eq!(skill.invocation().as_deref(), Some("$imagegen "));
    }

    #[test]
    fn agents_and_instructions_are_not_invoked_by_name() {
        let agent = CatalogItem::from_file(
            file(CatalogItemKind::Agent, CatalogSource::User, "file-stem"),
            "---\nname: code-reviewer\ndescription: Reviews\ntools: Read, Grep\n---\nYou review.\n",
        );
        assert_eq!(agent.name(), "code-reviewer");
        assert_eq!(agent.invocation(), None);
        let instructions = CatalogItem::from_file(
            file(
                CatalogItemKind::Instructions,
                CatalogSource::Codex,
                "AGENTS.md",
            ),
            "# Repo rules\n",
        );
        assert_eq!(instructions.invocation(), None);
    }

    #[test]
    fn a_skill_hidden_from_users_has_no_invocation() {
        let item = CatalogItem::from_file(
            file(CatalogItemKind::Skill, CatalogSource::User, "internal"),
            "---\nuser-invocable: false\n---\n",
        );
        assert_eq!(item.invocation(), None);
    }

    #[test]
    fn a_long_description_is_shortened() {
        let long = "word ".repeat(100);
        let item = CatalogItem::from_file(
            file(CatalogItemKind::Command, CatalogSource::User, "long"),
            &format!("---\ndescription: {long}\n---\n"),
        );
        assert!(item.description().ends_with('…'));
        assert!(item.description().chars().count() <= MAX_DESCRIPTION + 1);
    }
}
