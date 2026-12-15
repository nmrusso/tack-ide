use crate::domain::model::worktree_name::WorktreeName;
use crate::domain::types::project_error::ProjectError;

/// How the worktree of a new session is named (TECHNICAL.md §3.5 Project,
/// `worktree_name_template`): literal text plus placeholders filled with the session's values
/// turned into a slug (lowercase letters, digits and `-`):
///
/// - `{session}`: the session's name (`Claude 1` → `claude-1`);
/// - `{provider}`: `claude` or `codex`.
///
/// The literal text follows the `WorktreeName` alphabet; any other placeholder is refused.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct WorktreeNameTemplate(String);

impl WorktreeNameTemplate {
    pub const DEFAULT: &'static str = "{session}";
    const PLACEHOLDERS: [&'static str; 2] = ["session", "provider"];
    const MAX_LEN: usize = 64;

    /// Checks `template` against the rules above.
    ///
    /// # Errors
    ///
    /// `InvalidNameTemplate` when the template is blank, too long, has an unknown or unclosed
    /// placeholder, or literal text outside the `WorktreeName` alphabet.
    pub fn new(template: impl Into<String>) -> Result<Self, ProjectError> {
        let template = template.into();
        let invalid = || ProjectError::InvalidNameTemplate(template.clone());
        let trimmed = template.trim();
        if trimmed.is_empty() || trimmed.len() > Self::MAX_LEN {
            return Err(invalid());
        }
        let mut rest = trimmed;
        while !rest.is_empty() {
            match rest.find('{') {
                Some(start) => {
                    Self::check_literal(&rest[..start]).map_err(|()| invalid())?;
                    let after = &rest[start + 1..];
                    let end = after.find('}').ok_or_else(invalid)?;
                    if !Self::PLACEHOLDERS.contains(&&after[..end]) {
                        return Err(invalid());
                    }
                    rest = &after[end + 1..];
                }
                None => {
                    Self::check_literal(rest).map_err(|()| invalid())?;
                    rest = "";
                }
            }
        }
        Ok(Self(trimmed.to_owned()))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }

    /// The name for a session named `session` of `provider` (`claude`, `codex`).
    ///
    /// # Errors
    ///
    /// `InvalidWorktreeName` when what it gives is not a valid name (e.g. empty).
    pub fn render(&self, session: &str, provider: &str) -> Result<WorktreeName, ProjectError> {
        let name = self
            .0
            .replace("{session}", &slug(session))
            .replace("{provider}", &slug(provider));
        let name: String = name.chars().take(WorktreeName::MAX_LEN).collect();
        let name = name.trim_start_matches(['-', '_', '.']);
        WorktreeName::new(name.trim_end_matches(['-', '_', '.']))
    }

    fn check_literal(text: &str) -> Result<(), ()> {
        let valid = text
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.'));
        if valid { Ok(()) } else { Err(()) }
    }
}

impl Default for WorktreeNameTemplate {
    fn default() -> Self {
        Self(Self::DEFAULT.to_owned())
    }
}

/// Lowercase ASCII letters and digits, every other run of characters one `-`, none at the ends.
fn slug(text: &str) -> String {
    let mut slug = String::new();
    for c in text.chars() {
        if c.is_ascii_alphanumeric() {
            slug.push(c.to_ascii_lowercase());
        } else if !slug.ends_with('-') && !slug.is_empty() {
            slug.push('-');
        }
    }
    slug.trim_end_matches('-').to_owned()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn template(text: &str) -> WorktreeNameTemplate {
        WorktreeNameTemplate::new(text).expect("valid template")
    }

    #[test]
    fn the_default_names_it_after_the_session() {
        let name = WorktreeNameTemplate::default()
            .render("Claude 1", "claude")
            .expect("valid");
        assert_eq!(name.as_str(), "claude-1");
    }

    #[test]
    fn placeholders_are_filled_with_slugs() {
        let name = template("wt-{provider}-{session}")
            .render("  Fix the Login bug! ", "codex")
            .expect("valid");
        assert_eq!(name.as_str(), "wt-codex-fix-the-login-bug");
        assert_eq!(
            template("fixed")
                .render("x", "claude")
                .expect("valid")
                .as_str(),
            "fixed"
        );
    }

    #[test]
    fn unknown_placeholders_and_unsafe_text_are_refused() {
        for text in [
            "",
            "  ",
            "{ticket}",
            "a/{session}",
            "{session",
            "a b{session}",
        ] {
            assert_eq!(
                WorktreeNameTemplate::new(text),
                Err(ProjectError::InvalidNameTemplate(text.to_owned())),
                "{text:?}"
            );
        }
    }

    #[test]
    fn a_session_name_without_letters_or_digits_gives_no_valid_name() {
        assert!(template("{session}").render("¡¿?!", "claude").is_err());
    }
}
