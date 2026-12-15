use crate::domain::model::relative_artifact_path::RelativeArtifactPath;
use crate::domain::types::feature_folder::FeatureFolder;
use crate::domain::types::feature_source::FeatureSource;
use crate::domain::types::workflow_error::WorkflowError;

/// Where a profile's features live (one folder per feature under `dir`) and how the current one
/// is picked: the value of `{feature}`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FeatureRule {
    dir: RelativeArtifactPath,
    source: FeatureSource,
}

impl FeatureRule {
    pub fn new(dir: &str, source: FeatureSource) -> Result<Self, WorkflowError> {
        if dir.contains(['{', '}', '*', '?', '[']) {
            return Err(WorkflowError::InvalidProfile(format!(
                "the feature `dir` `{dir}` must be a plain folder (no variables, no glob)"
            )));
        }
        let dir = RelativeArtifactPath::new(dir).map_err(|_| {
            WorkflowError::InvalidProfile(format!(
                "the feature `dir` `{dir}` must be a folder inside the project"
            ))
        })?;
        Ok(Self { dir, source })
    }

    /// The folder holding the feature folders, relative to the root.
    pub fn dir(&self) -> &str {
        self.dir.as_str()
    }

    pub fn source(&self) -> FeatureSource {
        self.source
    }

    /// The current feature among `folders`: the one the user `picked` (when it exists); else,
    /// for `FeatureSource::Branch`, the folder named like the branch or its last `/` segment;
    /// else the most recently modified folder (ties: the greater name). `None` without folders.
    pub fn pick(
        &self,
        folders: &[FeatureFolder],
        branch: Option<&str>,
        picked: Option<&str>,
    ) -> Option<String> {
        let named = |name: &str| {
            folders
                .iter()
                .find(|folder| folder.name == name)
                .map(|folder| folder.name.clone())
        };
        if let Some(found) = picked.and_then(named) {
            return Some(found);
        }
        if self.source == FeatureSource::Branch
            && let Some(found) = Self::branch_folder(folders, branch)
        {
            return Some(found);
        }
        folders
            .iter()
            .max_by(|a, b| {
                a.modified_ms
                    .cmp(&b.modified_ms)
                    .then_with(|| a.name.cmp(&b.name))
            })
            .map(|folder| folder.name.clone())
    }

    /// The folder named like `branch` (or its last `/` segment), if there is one.
    pub fn branch_folder(folders: &[FeatureFolder], branch: Option<&str>) -> Option<String> {
        let branch = branch?;
        let last = branch.rsplit('/').next().unwrap_or(branch);
        [branch, last].into_iter().find_map(|name| {
            folders
                .iter()
                .find(|folder| folder.name == name)
                .map(|folder| folder.name.clone())
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn folder(name: &str, modified_ms: u64) -> FeatureFolder {
        FeatureFolder {
            name: name.to_owned(),
            modified_ms,
        }
    }

    fn folders() -> Vec<FeatureFolder> {
        vec![
            folder("001-photos", 300),
            folder("002-chat", 100),
            folder("003-search", 200),
        ]
    }

    fn rule(source: FeatureSource) -> FeatureRule {
        FeatureRule::new("specs", source).expect("valid")
    }

    #[test]
    fn the_branch_folder_wins() {
        let rule = rule(FeatureSource::Branch);
        assert_eq!(
            rule.pick(&folders(), Some("002-chat"), None).as_deref(),
            Some("002-chat")
        );
        assert_eq!(
            rule.pick(&folders(), Some("feat/003-search"), None)
                .as_deref(),
            Some("003-search")
        );
    }

    #[test]
    fn without_a_branch_folder_the_most_recent_one() {
        let rule = rule(FeatureSource::Branch);
        assert_eq!(
            rule.pick(&folders(), Some("main"), None).as_deref(),
            Some("001-photos")
        );
        assert_eq!(
            rule.pick(&folders(), None, None).as_deref(),
            Some("001-photos")
        );
    }

    #[test]
    fn latest_ignores_the_branch() {
        let rule = rule(FeatureSource::Latest);
        assert_eq!(
            rule.pick(&folders(), Some("002-chat"), None).as_deref(),
            Some("001-photos")
        );
    }

    #[test]
    fn a_picked_folder_wins_when_it_exists() {
        let rule = rule(FeatureSource::Branch);
        assert_eq!(
            rule.pick(&folders(), Some("002-chat"), Some("003-search"))
                .as_deref(),
            Some("003-search")
        );
        assert_eq!(
            rule.pick(&folders(), Some("002-chat"), Some("gone"))
                .as_deref(),
            Some("002-chat")
        );
    }

    #[test]
    fn no_folders_no_feature() {
        assert_eq!(rule(FeatureSource::Branch).pick(&[], Some("x"), None), None);
    }

    #[test]
    fn ties_go_to_the_greater_name() {
        let folders = vec![folder("a", 5), folder("b", 5)];
        assert_eq!(
            rule(FeatureSource::Latest)
                .pick(&folders, None, None)
                .as_deref(),
            Some("b")
        );
    }

    #[test]
    fn the_dir_is_a_plain_folder_inside_the_project() {
        assert!(FeatureRule::new("../specs", FeatureSource::Branch).is_err());
        assert!(FeatureRule::new("/specs", FeatureSource::Branch).is_err());
        assert!(FeatureRule::new("specs/{feature}", FeatureSource::Branch).is_err());
        assert!(FeatureRule::new("specs/*", FeatureSource::Branch).is_err());
        assert_eq!(
            FeatureRule::new("./.kiro//specs", FeatureSource::Branch)
                .expect("valid")
                .dir(),
            ".kiro/specs"
        );
    }
}
