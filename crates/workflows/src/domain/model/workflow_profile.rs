use std::collections::BTreeSet;

use crate::domain::model::artifact_kind::ArtifactKind;
use crate::domain::model::artifact_location::ArtifactLocation;
use crate::domain::model::artifact_spec::ArtifactSpec;
use crate::domain::model::artifact_target::ArtifactTarget;
use crate::domain::model::feature_rule::FeatureRule;
use crate::domain::model::path_template::PathTemplate;
use crate::domain::model::path_variables::PathVariables;
use crate::domain::model::task_syntax::TaskSyntax;
use crate::domain::model::ticket_ref::TicketRef;
use crate::domain::model::ticket_rule::TicketRule;
use crate::domain::model::watch_scope::WatchScope;
use crate::domain::types::artifact_limits::{MAX_ARTIFACTS, MAX_NAME_CHARS, MAX_PATTERN_CHARS};
use crate::domain::types::feature_source::FeatureSource;
use crate::domain::types::path_variable::PathVariable;
use crate::domain::types::profile_document::{
    ArtifactSection, FeatureSection, ProfileDocument, TasksSection,
};
use crate::domain::types::profile_file::SUPPORTED_PROFILE_VERSION;
use crate::domain::types::workflow_error::WorkflowError;

/// A project's workflow profile (TECHNICAL.md §3.5 Workflows): where the artifacts of its skills
/// are and how to read them. Parsed from TOML, versioned; the app only reads it.
#[derive(Debug, Clone)]
pub struct WorkflowProfile {
    name: String,
    version: u32,
    ticket: Option<TicketRule>,
    feature: Option<FeatureRule>,
    artifacts: Vec<ArtifactSpec>,
}

impl WorkflowProfile {
    /// Reads a profile from its TOML text. The version is checked first, so a profile written
    /// for a newer app says so instead of failing on keys this app does not know.
    pub fn parse(text: &str) -> Result<Self, WorkflowError> {
        Self::from_document(Self::document_of(text)?)
    }

    /// `parse`, also giving the document the profile was built from (the TOML is read once).
    pub(crate) fn parse_with_document(
        text: &str,
    ) -> Result<(Self, ProfileDocument), WorkflowError> {
        let document = Self::document_of(text)?;
        let profile = Self::from_document(document.clone())?;
        Ok((profile, document))
    }

    /// The TOML text as a document (version checked first), before its rules are checked. The
    /// text is read once; only when it is not a document is it read again, as a plain table, so
    /// a profile written for a newer app says so instead of failing on keys this one does not
    /// know.
    pub(crate) fn document_of(text: &str) -> Result<ProfileDocument, WorkflowError> {
        let invalid = |error: toml::de::Error| WorkflowError::InvalidProfile(error.to_string());
        match toml::from_str::<ProfileDocument>(text) {
            Ok(document) => {
                check_version(Some(&document.version))?;
                Ok(document)
            }
            Err(error) => {
                let table: toml::Table = toml::from_str(text).map_err(invalid)?;
                check_version(table.get("version"))?;
                Err(invalid(error))
            }
        }
    }

    /// A document as TOML text (what the app stores or exports).
    pub(crate) fn text_of(document: &ProfileDocument) -> Result<String, WorkflowError> {
        toml::to_string(document).map_err(|error| WorkflowError::InvalidProfile(error.to_string()))
    }

    /// Checks a document's rules: the profile it describes.
    pub(crate) fn from_document(document: ProfileDocument) -> Result<Self, WorkflowError> {
        let version = check_version(Some(&document.version))?;
        let name = document.workflow.name.trim();
        if name.is_empty() {
            return Err(WorkflowError::InvalidProfile(
                "`[workflow] name` must not be empty".to_owned(),
            ));
        }
        let ticket = document
            .ticket
            .map(|ticket| TicketRule::new(&ticket.from_branch, ticket.url))
            .transpose()?;
        let feature = document.feature.map(feature_rule_from).transpose()?;
        if document.artifacts.len() > MAX_ARTIFACTS {
            return Err(WorkflowError::InvalidProfile(format!(
                "the profile declares {} artifacts; at most {} are allowed",
                document.artifacts.len(),
                MAX_ARTIFACTS
            )));
        }
        let mut artifacts: Vec<ArtifactSpec> = Vec::with_capacity(document.artifacts.len());
        for section in document.artifacts {
            let artifact = artifact_from(section)?;
            if artifacts.iter().any(|known| known.id() == artifact.id()) {
                return Err(WorkflowError::InvalidProfile(format!(
                    "artifact id `{}` is used twice",
                    artifact.id()
                )));
            }
            if feature.is_none() && artifact.location().template().uses(PathVariable::Feature) {
                return Err(WorkflowError::InvalidProfile(format!(
                    "artifact `{}` uses `{{feature}}`: the profile needs a `[feature]` section saying where the feature folders are",
                    artifact.id()
                )));
            }
            artifacts.push(artifact);
        }
        Ok(Self {
            name: name.to_owned(),
            version,
            ticket,
            feature,
            artifacts,
        })
    }

    /// Paths claimed by `path` artifacts for these variables: a `glob` artifact ("everything
    /// else") leaves them out.
    pub fn claimed_paths(&self, variables: &PathVariables) -> BTreeSet<String> {
        self.artifacts
            .iter()
            .filter_map(|artifact| match artifact.target(variables) {
                Ok(ArtifactTarget::File(path)) => Some(path.as_str().to_owned()),
                _ => None,
            })
            .collect()
    }

    /// What to watch so every artifact (and the profile itself) is followed.
    pub fn watch_scope(&self, variables: &PathVariables) -> WatchScope {
        let mut scope = WatchScope::profile_only();
        if let Some(feature) = &self.feature {
            scope.include(
                feature
                    .dir()
                    .split('/')
                    .next()
                    .unwrap_or_else(|| feature.dir()),
            );
        }
        for artifact in &self.artifacts {
            let base = match artifact.target(variables) {
                Ok(ArtifactTarget::File(path)) => path.as_str().to_owned(),
                Ok(ArtifactTarget::Files(glob)) => glob.base_dir(),
                // Unresolved here: its fixed folder is still worth following.
                Err(_) => artifact.location().template().fixed_dir(),
            };
            match base.split('/').next() {
                Some(first) if !first.is_empty() => scope.include(first),
                _ if matches!(artifact.location(), ArtifactLocation::Glob(_)) => {
                    scope.include_any_root_entry();
                }
                _ => {}
            }
        }
        scope
    }

    pub fn name(&self) -> &str {
        &self.name
    }

    pub fn version(&self) -> u32 {
        self.version
    }

    pub fn artifacts(&self) -> &[ArtifactSpec] {
        &self.artifacts
    }

    pub fn artifact(&self, id: &str) -> Option<&ArtifactSpec> {
        self.artifacts.iter().find(|artifact| artifact.id() == id)
    }

    /// The ticket of `branch` by the profile's rule; none without a rule or a match.
    pub fn ticket_for(&self, branch: Option<&str>) -> Option<TicketRef> {
        self.ticket.as_ref()?.ticket_for(branch?)
    }

    /// Ticket `id` found some other way (its folder), with the profile's link when it has one.
    pub fn ticket(&self, id: &str) -> TicketRef {
        match &self.ticket {
            Some(rule) => rule.reference(id.to_owned()),
            None => TicketRef {
                id: id.to_owned(),
                url: None,
            },
        }
    }

    /// The folders holding one folder per ticket (`.CHANGELOG` for
    /// `.CHANGELOG/{ticket}/PLAN.md`), sorted, no repeats; empty when no artifact has `{ticket}`
    /// as a whole folder.
    pub fn ticket_dirs(&self) -> Vec<String> {
        self.artifacts
            .iter()
            .filter_map(|artifact| artifact.location().template().ticket_dir())
            .collect::<BTreeSet<String>>()
            .into_iter()
            .collect()
    }

    /// Where the feature folders are and how one is picked; `None` when the profile has no
    /// `{feature}`.
    pub fn feature_rule(&self) -> Option<&FeatureRule> {
        self.feature.as_ref()
    }

    /// The path variables for a branch, session and feature.
    pub fn variables(
        &self,
        branch: Option<&str>,
        session_name: Option<&str>,
        feature: Option<&str>,
    ) -> PathVariables {
        PathVariables {
            ticket: self.ticket_for(branch).map(|ticket| ticket.id),
            branch: branch.map(str::to_owned),
            session_name: session_name.map(str::to_owned),
            feature: feature.map(str::to_owned),
        }
    }
}

/// The `version` key: required, an integer, at least 1 and at most what this app supports.
fn check_version(value: Option<&toml::Value>) -> Result<u32, WorkflowError> {
    let missing = || {
        WorkflowError::InvalidProfile(format!(
            "the profile needs `version = {SUPPORTED_PROFILE_VERSION}` at the top"
        ))
    };
    let found = value
        .and_then(toml::Value::as_integer)
        .ok_or_else(missing)?;
    if found > i64::from(SUPPORTED_PROFILE_VERSION) {
        return Err(WorkflowError::UnsupportedVersion {
            found,
            supported: SUPPORTED_PROFILE_VERSION,
        });
    }
    u32::try_from(found)
        .ok()
        .filter(|version| *version >= 1)
        .ok_or_else(missing)
}

fn feature_rule_from(section: FeatureSection) -> Result<FeatureRule, WorkflowError> {
    let source = match section.from.as_deref() {
        None => FeatureSource::default(),
        Some(name) => FeatureSource::from_name(name).ok_or_else(|| {
            WorkflowError::InvalidProfile(format!(
                "the feature `from` is `{name}`; use `branch` or `latest`"
            ))
        })?,
    };
    FeatureRule::new(&section.dir, source)
}

fn artifact_from(section: ArtifactSection) -> Result<ArtifactSpec, WorkflowError> {
    let id = section.id.trim().to_owned();
    if id.is_empty() {
        return Err(WorkflowError::InvalidProfile(
            "every artifact needs a non-empty `id`".to_owned(),
        ));
    }
    if id.chars().count() > MAX_NAME_CHARS {
        return Err(WorkflowError::InvalidProfile(format!(
            "an artifact `id` is {} characters long; at most {} are allowed",
            id.chars().count(),
            MAX_NAME_CHARS
        )));
    }
    let invalid = |reason: &str| WorkflowError::InvalidProfile(format!("artifact `{id}` {reason}"));
    let check_length = |key: &str, text: Option<&str>, max: usize| {
        let length = text.map_or(0, |text| text.chars().count());
        if length > max {
            return Err(invalid(&format!(
                "has a `{key}` of {length} characters; at most {max} are allowed"
            )));
        }
        Ok(())
    };
    check_length("path", section.path.as_deref(), MAX_PATTERN_CHARS)?;
    check_length("glob", section.glob.as_deref(), MAX_PATTERN_CHARS)?;
    check_length("label", section.label.as_deref(), MAX_NAME_CHARS)?;
    let location = match (section.path, section.glob) {
        (Some(path), None) => ArtifactLocation::Path(PathTemplate::parse(&path)?),
        (None, Some(glob)) => ArtifactLocation::Glob(PathTemplate::parse(&glob)?),
        _ => return Err(invalid("needs exactly one of `path` and `glob`")),
    };
    let kind = match (section.kind.as_str(), section.tasks) {
        ("doc", None) => ArtifactKind::Doc,
        ("doc", Some(_)) => {
            return Err(invalid(
                "is a `doc`: `tasks` markers need `kind = \"tasks\"`",
            ));
        }
        ("tasks", tasks) => ArtifactKind::Tasks(task_syntax_from(tasks)?),
        (other, _) => {
            return Err(invalid(&format!(
                "has kind `{other}`; use `doc` or `tasks`"
            )));
        }
    };
    let label = section
        .label
        .map(|label| label.trim().to_owned())
        .filter(|label| !label.is_empty())
        .unwrap_or_else(|| id.clone());
    Ok(ArtifactSpec::new(id, label, location, kind))
}

fn task_syntax_from(tasks: Option<TasksSection>) -> Result<TaskSyntax, WorkflowError> {
    let Some(tasks) = tasks else {
        return Ok(TaskSyntax::default());
    };
    TaskSyntax::new(
        tasks
            .pending
            .as_deref()
            .unwrap_or(TaskSyntax::DEFAULT_PENDING),
        tasks
            .in_progress
            .as_deref()
            .unwrap_or(TaskSyntax::DEFAULT_IN_PROGRESS),
        tasks.done.as_deref().unwrap_or(TaskSyntax::DEFAULT_DONE),
        tasks
            .blocked
            .as_deref()
            .unwrap_or(TaskSyntax::DEFAULT_BLOCKED),
        tasks.section,
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::model::artifact_kind::ArtifactKind;
    use crate::domain::model::artifact_target::ArtifactTarget;
    use crate::domain::model::task_syntax::TaskSyntax;
    use crate::domain::types::sdd_template::SDD_PROFILE_TEMPLATE;
    use crate::domain::types::workflow_preset::WorkflowPreset;

    const MINIMAL: &str = "version = 1\n[workflow]\nname = \"Mine\"\n";

    fn parse_err(text: &str) -> WorkflowError {
        WorkflowProfile::parse(text).expect_err("rejected")
    }

    fn invalid_mentions(text: &str, needle: &str) {
        match parse_err(text) {
            WorkflowError::InvalidProfile(message) => {
                assert!(message.contains(needle), "`{needle}` not in: {message}");
            }
            other => panic!("expected InvalidProfile, got {other:?}"),
        }
    }

    fn with_artifact(artifact: &str) -> String {
        format!("{MINIMAL}[[artifacts]]\n{artifact}\n")
    }

    fn sdd() -> WorkflowProfile {
        WorkflowProfile::parse(SDD_PROFILE_TEMPLATE).expect("the bundled template parses")
    }

    #[test]
    fn the_bundled_sdd_template_parses() {
        let profile = sdd();
        assert_eq!(profile.name(), "SDD");
        assert_eq!(profile.version(), 1);
        let ids: Vec<_> = profile.artifacts().iter().map(ArtifactSpec::id).collect();
        assert_eq!(ids, vec!["plan", "feature", "tests", "other"]);
        assert!(profile.artifact("plan").expect("plan").is_task_list());
        assert_eq!(
            profile.artifact("plan").and_then(ArtifactSpec::task_syntax),
            Some(&TaskSyntax::default())
        );
        assert_eq!(
            profile.artifact("feature").map(ArtifactSpec::kind),
            Some(&ArtifactKind::Doc)
        );
    }

    #[test]
    fn every_preset_parses() {
        for preset in WorkflowPreset::ALL {
            let profile = WorkflowProfile::parse(preset.profile_text())
                .unwrap_or_else(|error| panic!("{preset:?}: {error}"));
            assert!(
                profile.artifacts().iter().any(ArtifactSpec::is_task_list),
                "{preset:?} has a task list"
            );
        }
    }

    #[test]
    fn a_profile_declares_a_limited_number_of_artifacts() {
        let with = |count: usize| {
            (0..count).fold(MINIMAL.to_owned(), |text, n| {
                text + &format!("[[artifacts]]\nid = \"a{n}\"\nglob = \"d/**\"\nkind = \"doc\"\n")
            })
        };
        let most = WorkflowProfile::parse(&with(MAX_ARTIFACTS)).expect("valid");
        assert_eq!(most.artifacts().len(), MAX_ARTIFACTS);
        invalid_mentions(&with(200), "declares 200 artifacts; at most 64 are allowed");
    }

    #[test]
    fn patterns_ids_and_labels_have_a_maximum_length() {
        let long = "x".repeat(MAX_PATTERN_CHARS + 1);
        for key in ["path", "glob"] {
            let artifact = |pattern: &str| {
                with_artifact(&format!(
                    "id = \"a\"\n{key} = \"{pattern}\"\nkind = \"doc\""
                ))
            };
            WorkflowProfile::parse(&artifact(&long[1..])).expect("the longest pattern");
            let reason =
                format!("artifact `a` has a `{key}` of 1025 characters; at most 1024 are allowed");
            invalid_mentions(&artifact(&long), &reason);
        }
        let name = "n".repeat(MAX_NAME_CHARS + 1);
        invalid_mentions(
            &with_artifact(&format!("id = \"{name}\"\npath = \"a.md\"\nkind = \"doc\"")),
            "`id` is 201 characters long; at most 200 are allowed",
        );
        invalid_mentions(
            &with_artifact(&format!(
                "id = \"a\"\nlabel = \"{name}\"\npath = \"a.md\"\nkind = \"doc\""
            )),
            "artifact `a` has a `label` of 201 characters; at most 200 are allowed",
        );
    }

    #[test]
    fn the_spec_kit_preset_reads_its_feature_folder() {
        let profile =
            WorkflowProfile::parse(WorkflowPreset::SpecKit.profile_text()).expect("valid");
        assert_eq!(profile.name(), "Spec Kit");
        let rule = profile.feature_rule().expect("feature rule");
        assert_eq!(rule.dir(), "specs");
        assert_eq!(rule.source(), FeatureSource::Branch);
        let variables = profile.variables(Some("001-photos"), None, Some("001-photos"));
        let tasks = profile.artifact("tasks").expect("tasks");
        match tasks.target(&variables) {
            Ok(ArtifactTarget::File(path)) => {
                assert_eq!(path.as_str(), "specs/001-photos/tasks.md");
            }
            other => panic!("unexpected {other:?}"),
        }
        let list = crate::domain::model::task_list::TaskList::parse(
            "## Phase 3.1\n- [X] T001 Setup\n- [ ] T002 [P] Models\n",
            tasks.task_syntax().expect("tasks"),
        );
        assert_eq!((list.done(), list.total()), (1, 2));
    }

    #[test]
    fn the_kiro_preset_reads_in_progress_and_optional_tasks() {
        let profile = WorkflowProfile::parse(WorkflowPreset::Kiro.profile_text()).expect("valid");
        assert_eq!(
            profile.feature_rule().map(FeatureRule::dir),
            Some(".kiro/specs")
        );
        let tasks = profile.artifact("tasks").expect("tasks");
        let list = crate::domain::model::task_list::TaskList::parse(
            "# Implementation Plan\n\n- [x] 1. Set up\n- [-] 2. Build\n  - [ ]* 2.1 Tests\n  - _Requirements: 1.1_\n",
            tasks.task_syntax().expect("tasks"),
        );
        assert_eq!((list.done(), list.total()), (1, 3));
        assert_eq!(
            list.current().map(crate::domain::model::task::Task::text),
            Some("2. Build")
        );
    }

    #[test]
    fn a_feature_artifact_needs_a_feature_section() {
        invalid_mentions(
            &with_artifact("id = \"a\"\npath = \"specs/{feature}/a.md\"\nkind = \"doc\""),
            "[feature]",
        );
    }

    #[test]
    fn the_feature_source_is_branch_or_latest() {
        let text = format!("{MINIMAL}[feature]\ndir = \"specs\"\nfrom = \"newest\"\n");
        invalid_mentions(&text, "newest");
        let text = format!("{MINIMAL}[feature]\ndir = \"specs\"\nfrom = \"latest\"\n");
        let profile = WorkflowProfile::parse(&text).expect("valid");
        assert_eq!(
            profile.feature_rule().map(FeatureRule::source),
            Some(FeatureSource::Latest)
        );
    }

    #[test]
    fn the_sdd_tickets_live_in_changelog_folders() {
        let profile = sdd();
        assert_eq!(profile.ticket_dirs(), vec![".CHANGELOG".to_owned()]);
        let ticket = profile.ticket("ABC-123");
        assert_eq!((ticket.id.as_str(), ticket.url), ("ABC-123", None));
        let feature_based =
            WorkflowProfile::parse(WorkflowPreset::SpecKit.profile_text()).expect("valid");
        assert!(feature_based.ticket_dirs().is_empty());
    }

    #[test]
    fn a_document_round_trips_through_its_text() {
        for preset in WorkflowPreset::ALL {
            let document = WorkflowProfile::document_of(preset.profile_text()).expect("document");
            let text = WorkflowProfile::text_of(&document).expect("text");
            assert_eq!(
                WorkflowProfile::document_of(&text).expect("again"),
                document,
                "{preset:?}:\n{text}"
            );
        }
    }

    #[test]
    fn parsing_gives_the_document_the_profile_was_built_from() {
        for preset in WorkflowPreset::ALL {
            let (profile, document) =
                WorkflowProfile::parse_with_document(preset.profile_text()).expect("valid");
            assert_eq!(profile.name(), document.workflow.name, "{preset:?}");
            assert_eq!(profile.artifacts().len(), document.artifacts.len());
            assert_eq!(
                document,
                WorkflowProfile::document_of(preset.profile_text()).expect("document"),
                "{preset:?}"
            );
        }
    }

    #[test]
    fn parsing_with_the_document_checks_the_rules() {
        assert!(matches!(
            WorkflowProfile::parse_with_document("version = 1\n[workflow]\nname = \" \"\n"),
            Err(WorkflowError::InvalidProfile(_))
        ));
        assert!(matches!(
            WorkflowProfile::parse_with_document("version = 3\n[something_new]\nx = 1\n"),
            Err(WorkflowError::UnsupportedVersion { found: 3, .. })
        ));
    }

    #[test]
    fn a_newer_document_is_reported_as_newer_even_with_unknown_keys() {
        assert!(matches!(
            WorkflowProfile::document_of("version = 3\n[something_new]\nx = 1\n"),
            Err(WorkflowError::UnsupportedVersion { found: 3, .. })
        ));
        assert!(matches!(
            WorkflowProfile::document_of("version = 3\n[workflow]\nname = \"x\"\n"),
            Err(WorkflowError::UnsupportedVersion { found: 3, .. })
        ));
    }

    #[test]
    fn the_watch_scope_follows_the_feature_folder() {
        let profile = WorkflowProfile::parse(WorkflowPreset::Kiro.profile_text()).expect("valid");
        let scope = profile.watch_scope(&profile.variables(None, None, None));
        assert!(scope.covers(".kiro/specs/x/tasks.md"));
    }

    #[test]
    fn a_minimal_profile_has_no_ticket_and_no_artifacts() {
        let profile = WorkflowProfile::parse(MINIMAL).expect("valid");
        assert!(profile.artifacts().is_empty());
        assert_eq!(profile.ticket_for(Some("ABC-1")), None);
    }

    #[test]
    fn the_version_is_required() {
        invalid_mentions("[workflow]\nname = \"x\"\n", "version");
        invalid_mentions("version = \"1\"\n[workflow]\nname = \"x\"\n", "version");
        invalid_mentions("version = 0\n[workflow]\nname = \"x\"\n", "version");
    }

    #[test]
    fn a_newer_version_is_unsupported_whatever_else_it_says() {
        assert!(matches!(
            parse_err("version = 3\n[something_new]\nx = 1\n"),
            WorkflowError::UnsupportedVersion {
                found: 3,
                supported: 2
            }
        ));
    }

    #[test]
    fn a_toml_syntax_error_is_an_invalid_profile() {
        invalid_mentions("version = 1\n[workflow\n", "");
    }

    #[test]
    fn unknown_keys_are_rejected() {
        invalid_mentions(&format!("{MINIMAL}colour = \"red\"\n"), "colour");
        invalid_mentions(
            &with_artifact("id = \"a\"\npath = \"a.md\"\nkind = \"doc\"\nlable = \"A\""),
            "lable",
        );
    }

    #[test]
    fn the_workflow_needs_a_name() {
        invalid_mentions("version = 1\n[workflow]\nname = \" \"\n", "name");
    }

    #[test]
    fn an_artifact_has_exactly_one_of_path_and_glob() {
        invalid_mentions(&with_artifact("id = \"a\"\nkind = \"doc\""), "path");
        invalid_mentions(
            &with_artifact("id = \"a\"\npath = \"a.md\"\nglob = \"*.md\"\nkind = \"doc\""),
            "path",
        );
    }

    #[test]
    fn artifact_ids_are_unique_and_non_empty() {
        let twice = format!(
            "{MINIMAL}[[artifacts]]\nid = \"a\"\npath = \"a.md\"\nkind = \"doc\"\n\
             [[artifacts]]\nid = \"a\"\npath = \"b.md\"\nkind = \"doc\"\n"
        );
        invalid_mentions(&twice, "`a`");
        invalid_mentions(
            &with_artifact("id = \"\"\npath = \"a.md\"\nkind = \"doc\""),
            "id",
        );
    }

    #[test]
    fn the_kind_is_doc_or_tasks() {
        invalid_mentions(
            &with_artifact("id = \"a\"\npath = \"a.md\"\nkind = \"pdf\""),
            "pdf",
        );
    }

    #[test]
    fn only_a_tasks_artifact_takes_task_markers() {
        invalid_mentions(
            &with_artifact(
                "id = \"a\"\npath = \"a.md\"\nkind = \"doc\"\ntasks = { done = \"[x]\" }",
            ),
            "tasks",
        );
    }

    #[test]
    fn task_markers_not_given_take_the_defaults() {
        let profile = WorkflowProfile::parse(&with_artifact(
            "id = \"p\"\npath = \"P.md\"\nkind = \"tasks\"\ntasks = { done = \"[v]\", section = \"Tasks\" }",
        ))
        .expect("valid");
        let expected =
            TaskSyntax::new("[ ]", "[>]", "[v]", "[!]", Some("Tasks".to_owned())).expect("valid");
        assert_eq!(
            profile.artifact("p").and_then(ArtifactSpec::task_syntax),
            Some(&expected)
        );
    }

    #[test]
    fn the_label_defaults_to_the_id() {
        let profile = WorkflowProfile::parse(&with_artifact(
            "id = \"notes\"\npath = \"n.md\"\nkind = \"doc\"",
        ))
        .expect("valid");
        assert_eq!(
            profile.artifact("notes").map(ArtifactSpec::label),
            Some("notes")
        );
    }

    #[test]
    fn bad_paths_and_regexes_are_invalid() {
        invalid_mentions(
            &with_artifact("id = \"a\"\npath = \"../{ticket}.md\"\nkind = \"doc\""),
            "..",
        );
        invalid_mentions(
            &with_artifact("id = \"a\"\npath = \"{tiket}.md\"\nkind = \"doc\""),
            "tiket",
        );
        invalid_mentions(
            &format!("{MINIMAL}[ticket]\nfrom_branch = \"(\"\n"),
            "from_branch",
        );
    }

    #[test]
    fn variables_take_the_ticket_from_the_branch() {
        let variables = sdd().variables(Some("ABC-12"), Some("login"), None);
        assert_eq!(variables.ticket.as_deref(), Some("ABC-12"));
        assert_eq!(variables.branch.as_deref(), Some("ABC-12"));
        assert_eq!(variables.session_name.as_deref(), Some("login"));
        assert_eq!(sdd().variables(Some("main"), None, None).ticket, None);
        assert_eq!(sdd().variables(None, None, None).ticket, None);
    }

    #[test]
    fn a_path_artifact_resolves_to_its_file() {
        let profile = sdd();
        let plan = profile.artifact("plan").expect("plan");
        match plan.target(&profile.variables(Some("ABC-12"), None, None)) {
            Ok(ArtifactTarget::File(path)) => {
                assert_eq!(path.as_str(), ".CHANGELOG/ABC-12/PLAN.md");
            }
            other => panic!("unexpected {other:?}"),
        }
    }

    #[test]
    fn without_a_ticket_the_artifact_is_unresolved() {
        let profile = sdd();
        let plan = profile.artifact("plan").expect("plan");
        let error = plan
            .target(&profile.variables(Some("main"), None, None))
            .expect_err("no ticket");
        assert!(matches!(
            error,
            WorkflowError::UnresolvedVariable { artifact, variable }
                if artifact == "plan" && variable == "ticket"
        ));
    }

    #[test]
    fn a_glob_artifact_resolves_to_a_glob() {
        let profile = sdd();
        let other = profile.artifact("other").expect("other");
        match other.target(&profile.variables(Some("ABC-12"), None, None)) {
            Ok(ArtifactTarget::Files(glob)) => {
                assert!(glob.is_match(".CHANGELOG/ABC-12/notes.md"));
                assert!(!glob.is_match(".CHANGELOG/ABC-13/notes.md"));
            }
            other => panic!("unexpected {other:?}"),
        }
    }

    #[test]
    fn a_value_that_climbs_out_is_rejected() {
        let profile = WorkflowProfile::parse(&with_artifact(
            "id = \"n\"\npath = \"notes/{session_name}/n.md\"\nkind = \"doc\"",
        ))
        .expect("valid");
        let variables = profile.variables(None, Some("../../etc"), None);
        assert!(matches!(
            profile.artifact("n").expect("n").target(&variables),
            Err(WorkflowError::PathOutsideRoot(_))
        ));
    }

    #[test]
    fn path_artifacts_claim_their_files() {
        let profile = sdd();
        let claimed = profile.claimed_paths(&profile.variables(Some("ABC-1"), None, None));
        let claimed: Vec<_> = claimed.iter().map(String::as_str).collect();
        assert_eq!(
            claimed,
            vec![
                ".CHANGELOG/ABC-1/PLAN.md",
                ".CHANGELOG/ABC-1/feature.md",
                ".CHANGELOG/ABC-1/tests.md"
            ]
        );
    }

    #[test]
    fn the_watch_scope_holds_the_profile_and_the_artifact_folders() {
        let profile = sdd();
        let scope = profile.watch_scope(&profile.variables(Some("ABC-1"), None, None));
        assert_eq!(
            scope.entries().collect::<Vec<_>>(),
            vec![".CHANGELOG", ".aiside", ".tack"]
        );
        // Without a ticket the fixed folder is still followed.
        let scope = profile.watch_scope(&profile.variables(Some("main"), None, None));
        assert_eq!(
            scope.entries().collect::<Vec<_>>(),
            vec![".CHANGELOG", ".aiside", ".tack"]
        );
    }

    #[test]
    fn a_root_glob_watches_every_root_entry() {
        let profile = WorkflowProfile::parse(&with_artifact(
            "id = \"a\"\nglob = \"*.md\"\nkind = \"doc\"",
        ))
        .expect("valid");
        let scope = profile.watch_scope(&PathVariables::default());
        assert!(scope.covers("README.md"));
    }
}
