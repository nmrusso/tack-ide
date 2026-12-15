use std::fmt::Write as _;

use regex::Regex;

use crate::domain::model::path_variables::PathVariables;
use crate::domain::types::path_variable::PathVariable;
use crate::domain::types::workflow_error::WorkflowError;

/// An artifact path (or glob) as the profile writes it, with `{ticket}`, `{branch}`,
/// `{session_name}` and `{feature}` variables. Braces that do not hold a bare name (`{a,b}`, a glob alternation)
/// are left as text.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PathTemplate {
    raw: String,
    parts: Vec<Part>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum Part {
    Text(String),
    Variable(PathVariable),
}

impl PathTemplate {
    /// Fails on an unknown `{variable}`, and on a path that is absolute or climbs with `..`.
    pub fn parse(raw: &str) -> Result<Self, WorkflowError> {
        let invalid =
            |reason: &str| WorkflowError::InvalidProfile(format!("artifact path `{raw}` {reason}"));
        if raw.trim().is_empty() {
            return Err(invalid("is empty"));
        }
        if raw.starts_with(['/', '\\']) || raw.contains(':') {
            return Err(invalid("must be relative to the project root"));
        }
        if raw.split('/').any(|component| component == "..") {
            return Err(invalid("must not leave the project with `..`"));
        }
        let mut parts = Vec::new();
        let mut text = String::new();
        let mut rest = raw;
        while let Some(open) = rest.find('{') {
            text.push_str(&rest[..open]);
            let after = &rest[open + 1..];
            let name_len = after
                .find(|c: char| !(c.is_ascii_lowercase() || c == '_'))
                .unwrap_or(after.len());
            if name_len > 0 && after[name_len..].starts_with('}') {
                let name = &after[..name_len];
                let variable = PathVariable::from_name(name).ok_or_else(|| {
                    invalid(&format!(
                        "uses unknown variable `{{{name}}}` (known: {{ticket}}, {{branch}}, {{session_name}}, {{feature}})"
                    ))
                })?;
                if !text.is_empty() {
                    parts.push(Part::Text(std::mem::take(&mut text)));
                }
                parts.push(Part::Variable(variable));
                rest = &after[name_len + 1..];
            } else {
                text.push('{');
                rest = after;
            }
        }
        text.push_str(rest);
        if !text.is_empty() {
            parts.push(Part::Text(text));
        }
        Ok(Self {
            raw: raw.to_owned(),
            parts,
        })
    }

    pub fn as_str(&self) -> &str {
        &self.raw
    }

    /// Whether the template uses `variable`.
    pub(crate) fn uses(&self, variable: PathVariable) -> bool {
        self.parts.contains(&Part::Variable(variable))
    }

    /// The template with every variable replaced by its value (passed through `escape`, so a
    /// value can be made literal inside a glob). Fails with the first variable that has no value.
    pub(crate) fn resolve(
        &self,
        variables: &PathVariables,
        escape: impl Fn(&str) -> String,
    ) -> Result<String, PathVariable> {
        let mut resolved = String::new();
        for part in &self.parts {
            match part {
                Part::Text(text) => resolved.push_str(text),
                Part::Variable(variable) => {
                    let value = variables.get(*variable).ok_or(*variable)?;
                    resolved.push_str(&escape(value));
                }
            }
        }
        Ok(resolved)
    }

    /// The leading folder of the template that holds no variable (`.CHANGELOG` for
    /// `.CHANGELOG/{ticket}/PLAN.md`; empty for `{branch}/PLAN.md`).
    pub(crate) fn fixed_dir(&self) -> String {
        let leading = match self.parts.first() {
            Some(Part::Text(text)) => text.as_str(),
            _ => "",
        };
        leading
            .rsplit_once('/')
            .map_or("", |(dir, _)| dir)
            .to_owned()
    }

    /// How many folders below `fixed_dir` a match can be; `None` when a `{branch}` (which may
    /// hold `/`) makes it unbounded.
    pub(crate) fn depth_below_fixed_dir(&self) -> Option<usize> {
        if self.parts.contains(&Part::Variable(PathVariable::Branch)) {
            return None;
        }
        let fixed = self.fixed_dir();
        let below = if fixed.is_empty() {
            self.raw.as_str()
        } else {
            self.raw[fixed.len()..].trim_start_matches('/')
        };
        Some(
            below
                .split('/')
                .filter(|component| !component.is_empty())
                .count(),
        )
    }

    /// The folder holding one folder per ticket, when `{ticket}` is a whole folder right below
    /// the fixed part (`.CHANGELOG` for `.CHANGELOG/{ticket}/PLAN.md`, empty for
    /// `{ticket}/PLAN.md`); `None` otherwise (`docs/{ticket}.md`, `{branch}/{ticket}/a.md`).
    pub(crate) fn ticket_dir(&self) -> Option<String> {
        let (leading, rest) = match self.parts.as_slice() {
            [Part::Text(text), rest @ ..] => (text.as_str(), rest),
            rest => ("", rest),
        };
        let [Part::Variable(PathVariable::Ticket), Part::Text(after), ..] = rest else {
            return None;
        };
        if !after.starts_with('/') {
            return None;
        }
        if leading.is_empty() {
            return Some(String::new());
        }
        leading.strip_suffix('/').map(str::to_owned)
    }

    /// An anchored regex of the template, each variable a group named after it (`{branch}` may
    /// span folders, the others may not); a variable used twice is captured the first time.
    pub(crate) fn regex(&self) -> Option<Regex> {
        let mut pattern = String::from("^");
        let mut seen = Vec::new();
        for part in &self.parts {
            match part {
                Part::Text(text) => pattern.push_str(&regex::escape(text)),
                Part::Variable(variable) => {
                    let value = match variable {
                        PathVariable::Branch => ".+",
                        _ => "[^/]+",
                    };
                    // Writing to a `String` cannot fail.
                    if seen.contains(variable) {
                        let _ = write!(pattern, "(?:{value})");
                    } else {
                        seen.push(*variable);
                        let _ = write!(pattern, "(?P<{}>{value})", variable.name());
                    }
                }
            }
        }
        pattern.push('$');
        Regex::new(&pattern).ok()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::model::any_value_matcher::AnyValueMatcher;

    fn capture(template: &PathTemplate, path: &str) -> Option<PathVariables> {
        AnyValueMatcher::Template(template.regex()?).capture(path)
    }

    fn vars(ticket: Option<&str>, branch: Option<&str>) -> PathVariables {
        PathVariables {
            ticket: ticket.map(str::to_owned),
            branch: branch.map(str::to_owned),
            session_name: Some("fix login".to_owned()),
            feature: None,
        }
    }

    fn literal(value: &str) -> String {
        value.to_owned()
    }

    #[test]
    fn resolves_every_variable() {
        let template =
            PathTemplate::parse("notes/{branch}/{ticket}-{session_name}.md").expect("valid");
        assert_eq!(
            template.resolve(&vars(Some("ABC-1"), Some("feature/x")), literal),
            Ok("notes/feature/x/ABC-1-fix login.md".to_owned())
        );
    }

    #[test]
    fn a_missing_value_names_its_variable() {
        let template = PathTemplate::parse(".CHANGELOG/{ticket}/PLAN.md").expect("valid");
        assert_eq!(
            template.resolve(&vars(None, Some("main")), literal),
            Err(PathVariable::Ticket)
        );
    }

    #[test]
    fn values_go_through_the_escape() {
        let template = PathTemplate::parse("{session_name}/*.md").expect("valid");
        let resolved = template.resolve(&vars(None, None), |value| value.replace(' ', "_"));
        assert_eq!(resolved, Ok("fix_login/*.md".to_owned()));
    }

    #[test]
    fn rejects_unknown_variables() {
        let error = PathTemplate::parse(".CHANGELOG/{tiket}/PLAN.md").expect_err("unknown");
        assert!(
            matches!(&error, WorkflowError::InvalidProfile(message) if message.contains("tiket")),
            "{error:?}"
        );
    }

    #[test]
    fn keeps_glob_alternations_as_text() {
        let template = PathTemplate::parse("docs/{a,b}/*.md").expect("valid");
        assert_eq!(
            template.resolve(&PathVariables::default(), literal),
            Ok("docs/{a,b}/*.md".to_owned())
        );
    }

    #[test]
    fn rejects_absolute_and_climbing_templates() {
        assert!(PathTemplate::parse("/etc/{ticket}").is_err());
        assert!(PathTemplate::parse("../{ticket}/PLAN.md").is_err());
        assert!(PathTemplate::parse("docs/../../x").is_err());
        assert!(PathTemplate::parse("").is_err());
    }

    #[test]
    fn its_fixed_dir_stops_before_the_first_variable() {
        let fixed = |raw: &str| PathTemplate::parse(raw).expect("valid").fixed_dir();
        assert_eq!(fixed(".CHANGELOG/{ticket}/PLAN.md"), ".CHANGELOG");
        assert_eq!(fixed("a/b/{ticket}.md"), "a/b");
        assert_eq!(fixed("a/pre-{ticket}/x.md"), "a");
        assert_eq!(fixed("{branch}/PLAN.md"), "");
        assert_eq!(fixed("docs/PLAN.md"), "docs");
    }

    #[test]
    fn its_depth_is_unbounded_only_with_a_branch() {
        let depth = |raw: &str| {
            PathTemplate::parse(raw)
                .expect("valid")
                .depth_below_fixed_dir()
        };
        assert_eq!(depth(".CHANGELOG/{ticket}/PLAN.md"), Some(2));
        assert_eq!(depth("PLAN-{ticket}.md"), Some(1));
        assert_eq!(depth(".CHANGELOG/{branch}/PLAN.md"), None);
    }

    #[test]
    fn captures_the_variables_of_a_matching_path() {
        let template = PathTemplate::parse(".CHANGELOG/{ticket}/PLAN.md").expect("valid");
        let captured = capture(&template, ".CHANGELOG/ABC-7/PLAN.md").expect("match");
        assert_eq!(captured.ticket.as_deref(), Some("ABC-7"));
        assert_eq!(capture(&template, ".CHANGELOG/a/b/PLAN.md"), None);
        assert_eq!(capture(&template, ".CHANGELOG/ABC-7/feature.md"), None);
    }

    #[test]
    fn a_branch_capture_may_span_folders() {
        let template = PathTemplate::parse(".CHANGELOG/{branch}/PLAN.md").expect("valid");
        let captured = capture(&template, ".CHANGELOG/feat/x/PLAN.md").expect("match");
        assert_eq!(captured.branch.as_deref(), Some("feat/x"));
    }

    #[test]
    fn resolves_and_captures_the_feature() {
        let template = PathTemplate::parse("specs/{feature}/tasks.md").expect("valid");
        assert!(template.uses(PathVariable::Feature));
        let variables = PathVariables {
            feature: Some("001-photos".to_owned()),
            ..PathVariables::default()
        };
        assert_eq!(
            template.resolve(&variables, literal),
            Ok("specs/001-photos/tasks.md".to_owned())
        );
        let captured = capture(&template, "specs/002-chat/tasks.md").expect("match");
        assert_eq!(captured.feature.as_deref(), Some("002-chat"));
        assert_eq!(template.depth_below_fixed_dir(), Some(2));
    }

    #[test]
    fn literal_regex_characters_match_themselves() {
        let template = PathTemplate::parse("docs/(v1)+{ticket}.md").expect("valid");
        assert!(capture(&template, "docs/(v1)+A.md").is_some());
        assert!(capture(&template, "docs/v1v1A.md").is_none());
    }

    #[test]
    fn its_ticket_dir_is_where_one_folder_per_ticket_lives() {
        let dir = |raw: &str| PathTemplate::parse(raw).expect("valid").ticket_dir();
        assert_eq!(
            dir(".CHANGELOG/{ticket}/PLAN.md").as_deref(),
            Some(".CHANGELOG")
        );
        assert_eq!(
            dir(".CHANGELOG/{ticket}/*.md").as_deref(),
            Some(".CHANGELOG")
        );
        assert_eq!(dir("{ticket}/PLAN.md").as_deref(), Some(""));
        // `{ticket}` is not a whole folder, or not right below a fixed one.
        assert_eq!(dir("docs/{ticket}.md"), None);
        assert_eq!(dir("docs/t-{ticket}/a.md"), None);
        assert_eq!(dir("{branch}/{ticket}/a.md"), None);
        assert_eq!(dir(".CHANGELOG/{branch}/PLAN.md"), None);
    }
}
