use crate::domain::model::any_value_matcher::AnyValueMatcher;
use crate::domain::model::artifact_glob::ArtifactGlob;
use crate::domain::model::path_template::PathTemplate;
use crate::domain::model::path_variables::PathVariables;

/// Where an artifact lives: one path, or a glob for "everything else" (both with variables).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ArtifactLocation {
    Path(PathTemplate),
    Glob(PathTemplate),
}

impl ArtifactLocation {
    pub fn template(&self) -> &PathTemplate {
        match self {
            Self::Path(template) | Self::Glob(template) => template,
        }
    }

    /// Where to look for this artifact for *any* value of its variables (the plans index): the
    /// folder to search and how deep, `None` meaning unbounded.
    pub(crate) fn search_area(&self) -> (String, Option<usize>) {
        match self {
            Self::Path(template) => (template.fixed_dir(), template.depth_below_fixed_dir()),
            Self::Glob(_) => match self.any_value_glob() {
                Some(glob) => (glob.base_dir(), glob.depth_below_base()),
                None => (String::new(), Some(0)),
            },
        }
    }

    /// What tells whether a path is this artifact for some value of its variables, with the
    /// values it captures (a glob captures none). Built once, then used for every path found.
    pub(crate) fn any_value_matcher(&self) -> Option<AnyValueMatcher> {
        match self {
            Self::Path(template) => template.regex().map(AnyValueMatcher::Template),
            Self::Glob(_) => self.any_value_glob().map(AnyValueMatcher::Glob),
        }
    }

    /// The glob with each variable as `*`.
    fn any_value_glob(&self) -> Option<ArtifactGlob> {
        let any = Some("*".to_owned());
        let variables = PathVariables {
            ticket: any.clone(),
            branch: any.clone(),
            session_name: any.clone(),
            feature: any,
        };
        let pattern = self.template().resolve(&variables, str::to_owned).ok()?;
        ArtifactGlob::new(&pattern).ok()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn path(raw: &str) -> ArtifactLocation {
        ArtifactLocation::Path(PathTemplate::parse(raw).expect("valid"))
    }

    fn glob(raw: &str) -> ArtifactLocation {
        ArtifactLocation::Glob(PathTemplate::parse(raw).expect("valid"))
    }

    #[test]
    fn a_path_is_searched_below_its_fixed_dir() {
        assert_eq!(
            path(".CHANGELOG/{ticket}/PLAN.md").search_area(),
            (".CHANGELOG".to_owned(), Some(2))
        );
    }

    #[test]
    fn a_path_matches_any_value_and_captures_it() {
        let matcher = path(".CHANGELOG/{ticket}/PLAN.md")
            .any_value_matcher()
            .expect("matcher");
        let captured = matcher.capture(".CHANGELOG/m0/PLAN.md").expect("match");
        assert_eq!(captured.ticket.as_deref(), Some("m0"));
        let captured = matcher.capture(".CHANGELOG/ABC-2/PLAN.md").expect("match");
        assert_eq!(captured.ticket.as_deref(), Some("ABC-2"));
        assert!(matcher.capture(".CHANGELOG/m0/tests.md").is_none());
        assert!(matcher.capture(".CHANGELOG/a/b/PLAN.md").is_none());
    }

    #[test]
    fn a_glob_matches_with_its_variables_as_stars() {
        let location = glob(".CHANGELOG/{ticket}/*.plan.md");
        assert_eq!(location.search_area(), (".CHANGELOG".to_owned(), Some(2)));
        let matcher = location.any_value_matcher().expect("matcher");
        assert_eq!(
            matcher.capture(".CHANGELOG/A/x.plan.md"),
            Some(PathVariables::default())
        );
        assert!(matcher.capture(".CHANGELOG/A/x.md").is_none());
    }
}
