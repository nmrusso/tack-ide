use regex::Regex;

use crate::domain::model::artifact_glob::ArtifactGlob;
use crate::domain::model::path_variables::PathVariables;
use crate::domain::types::path_variable::PathVariable;

/// An artifact location compiled to match paths for any value of its variables: a path
/// template's regex (each variable a named group) or a glob with its variables as `*`.
#[derive(Debug, Clone)]
pub(crate) enum AnyValueMatcher {
    Template(Regex),
    Glob(ArtifactGlob),
}

impl AnyValueMatcher {
    pub(crate) fn is_match(&self, path: &str) -> bool {
        match self {
            Self::Template(regex) => regex.is_match(path),
            Self::Glob(glob) => glob.is_match(path),
        }
    }

    /// The variables' values when `path` matches (a glob captures none); `None` otherwise.
    pub(crate) fn capture(&self, path: &str) -> Option<PathVariables> {
        match self {
            Self::Template(regex) => {
                let captures = regex.captures(path)?;
                let value = |variable: PathVariable| {
                    captures
                        .name(variable.name())
                        .map(|found| found.as_str().to_owned())
                };
                Some(PathVariables {
                    ticket: value(PathVariable::Ticket),
                    branch: value(PathVariable::Branch),
                    session_name: value(PathVariable::SessionName),
                    feature: value(PathVariable::Feature),
                })
            }
            Self::Glob(glob) => glob.is_match(path).then(PathVariables::default),
        }
    }
}
