use crate::domain::types::task_state::TaskState;
use crate::domain::types::workflow_error::WorkflowError;

/// How a `tasks` artifact marks its tasks: one checkbox marker per state and, optionally, the
/// heading whose list holds the tasks.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TaskSyntax {
    /// Markers with their state, longest first so a marker never shadows a longer one.
    markers: Vec<(String, TaskState)>,
    section: Option<String>,
}

impl TaskSyntax {
    pub const DEFAULT_PENDING: &'static str = "[ ]";
    pub const DEFAULT_IN_PROGRESS: &'static str = "[>]";
    pub const DEFAULT_DONE: &'static str = "[x]";
    pub const DEFAULT_BLOCKED: &'static str = "[!]";

    /// Markers must be non-empty, without surrounding whitespace, and different from each other.
    pub fn new(
        pending: &str,
        in_progress: &str,
        done: &str,
        blocked: &str,
        section: Option<String>,
    ) -> Result<Self, WorkflowError> {
        let mut markers = Vec::with_capacity(4);
        for (marker, state) in [
            (pending, TaskState::Pending),
            (in_progress, TaskState::InProgress),
            (done, TaskState::Done),
            (blocked, TaskState::Blocked),
        ] {
            if marker.is_empty() || marker.trim() != marker {
                return Err(WorkflowError::InvalidProfile(format!(
                    "task marker `{marker}` must be non-empty and have no surrounding spaces"
                )));
            }
            if markers.iter().any(|(known, _)| known == marker) {
                return Err(WorkflowError::InvalidProfile(format!(
                    "task marker `{marker}` is used for two states"
                )));
            }
            markers.push((marker.to_owned(), state));
        }
        markers.sort_by_key(|(marker, _)| std::cmp::Reverse(marker.len()));
        let section = match section {
            Some(heading) if heading.trim().is_empty() => {
                return Err(WorkflowError::InvalidProfile(
                    "the tasks `section` must name a heading".to_owned(),
                ));
            }
            Some(heading) => Some(heading.trim().to_owned()),
            None => None,
        };
        Ok(Self { markers, section })
    }

    /// The marker of `rest` (the text after a list bullet) and the text after it: the marker
    /// must be followed by whitespace or the end of the line. Tolerant: a marker written in
    /// another letter case (`[X]` for `[x]`, as Spec Kit writes done tasks) counts when no marker
    /// matches exactly, and a `*` right after the marker (Kiro's optional tasks, `- [ ]*`) is
    /// left out of the text.
    pub(crate) fn split_marker<'a>(&self, rest: &'a str) -> Option<(TaskState, &'a str)> {
        let followed = |after: &'a str, state: TaskState| {
            let after = after
                .strip_prefix('*')
                .filter(|optional| optional.is_empty() || optional.starts_with(char::is_whitespace))
                .unwrap_or(after);
            (after.is_empty() || after.starts_with(char::is_whitespace))
                .then(|| (state, after.trim()))
        };
        self.markers
            .iter()
            .find_map(|(marker, state)| followed(rest.strip_prefix(marker.as_str())?, *state))
            .or_else(|| {
                self.markers.iter().find_map(|(marker, state)| {
                    let head = rest.get(..marker.len())?;
                    if head.eq_ignore_ascii_case(marker) {
                        followed(&rest[marker.len()..], *state)
                    } else {
                        None
                    }
                })
            })
    }

    /// The heading the tasks live under, if the profile limits them to one.
    pub(crate) fn section(&self) -> Option<&str> {
        self.section.as_deref()
    }
}

impl Default for TaskSyntax {
    /// `[ ]` pending, `[>]` in progress, `[x]` done, `[!]` blocked, the whole document.
    fn default() -> Self {
        Self::new(
            Self::DEFAULT_PENDING,
            Self::DEFAULT_IN_PROGRESS,
            Self::DEFAULT_DONE,
            Self::DEFAULT_BLOCKED,
            None,
        )
        .unwrap_or_else(|_| unreachable!("the default markers are valid"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_empty_or_padded_markers() {
        assert!(TaskSyntax::new("", "[>]", "[x]", "[!]", None).is_err());
        assert!(TaskSyntax::new(" [ ]", "[>]", "[x]", "[!]", None).is_err());
    }

    #[test]
    fn rejects_repeated_markers() {
        let error = TaskSyntax::new("[ ]", "[x]", "[x]", "[!]", None).expect_err("repeated");
        assert!(
            matches!(error, WorkflowError::InvalidProfile(_)),
            "{error:?}"
        );
    }

    #[test]
    fn rejects_a_blank_section() {
        assert!(TaskSyntax::new("[ ]", "[>]", "[x]", "[!]", Some("  ".to_owned())).is_err());
    }

    #[test]
    fn splits_a_marker_followed_by_space_or_end() {
        let syntax = TaskSyntax::default();
        assert_eq!(
            syntax.split_marker("[x] done it"),
            Some((TaskState::Done, "done it"))
        );
        assert_eq!(syntax.split_marker("[ ]"), Some((TaskState::Pending, "")));
        assert_eq!(syntax.split_marker("[x]done"), None);
        assert_eq!(syntax.split_marker("[-] other"), None);
    }

    #[test]
    fn a_marker_in_another_letter_case_still_counts() {
        let syntax = TaskSyntax::default();
        assert_eq!(
            syntax.split_marker("[X] T001 done"),
            Some((TaskState::Done, "T001 done"))
        );
        assert_eq!(syntax.split_marker("[X]done"), None);
    }

    #[test]
    fn an_optional_task_star_is_not_part_of_the_text() {
        let syntax = TaskSyntax::default();
        assert_eq!(
            syntax.split_marker("[ ]* 2.1 Write unit tests"),
            Some((TaskState::Pending, "2.1 Write unit tests"))
        );
        assert_eq!(syntax.split_marker("[ ]*bold"), None);
    }

    #[test]
    fn an_exact_marker_wins_over_a_case_insensitive_one() {
        let syntax = TaskSyntax::new("[ ]", "[x]", "[X]", "[!]", None).expect("valid");
        assert_eq!(
            syntax.split_marker("[X] upper"),
            Some((TaskState::Done, "upper"))
        );
        assert_eq!(
            syntax.split_marker("[x] lower"),
            Some((TaskState::InProgress, "lower"))
        );
    }

    #[test]
    fn a_longer_marker_wins_over_its_prefix() {
        let syntax = TaskSyntax::new("[", "[[>", "[x]", "[!]", None).expect("valid");
        assert_eq!(
            syntax.split_marker("[[> going"),
            Some((TaskState::InProgress, "going"))
        );
    }
}
