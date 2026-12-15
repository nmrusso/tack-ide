use std::path::Path;

use agents::AgentId;
use changes::RepoPath;
use projects::ProjectId;
use sessions::SessionId;
use shared::{Id, Timestamp};

use crate::domain::model::comment_body::CommentBody;
use crate::domain::model::line_range::LineRange;
use crate::domain::types::diff_side::DiffSide;
use crate::domain::types::new_review_comment::NewReviewComment;
use crate::domain::types::review_comment_snapshot::ReviewCommentSnapshot;
use crate::domain::types::review_comment_state::ReviewCommentState;
use crate::domain::types::review_error::ReviewError;

pub type ReviewCommentId = Id<ReviewComment>;

/// A comment on lines of a diff, for the agent that made the change.
///
/// Rules:
/// - Its snippet is the commented lines as they were, one per line of its range.
/// - Until it is sent it can be edited; once sent it is what the agent got and stays as it is.
/// - While unsent, a comment on the new side follows its lines when the file changes
///   (`reanchor`): the same range when the lines are still there, else the nearest place the
///   snippet appears whole; when it appears nowhere (or the file is gone) it is outdated, keeps
///   its original snippet and can still be sent. Old-side lines are the base the diff is
///   against, which the agent's edits do not move.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReviewComment {
    id: ReviewCommentId,
    project_id: ProjectId,
    session_id: SessionId,
    subagent_id: Option<AgentId>,
    worktree: std::path::PathBuf,
    file: RepoPath,
    side: DiffSide,
    lines: LineRange,
    snippet: String,
    body: CommentBody,
    state: ReviewCommentState,
    created_at: Timestamp,
}

impl ReviewComment {
    /// A new draft. `SnippetMismatch` when the snippet does not have one line per line of the
    /// range.
    pub fn write(comment: NewReviewComment, at: Timestamp) -> Result<Self, ReviewError> {
        let got = snippet_lines(&comment.snippet).len();
        let expected = comment.lines.len();
        if u32::try_from(got).ok() != Some(expected) {
            return Err(ReviewError::SnippetMismatch {
                expected,
                got: u32::try_from(got).unwrap_or(u32::MAX),
            });
        }
        Ok(Self {
            id: ReviewCommentId::new(),
            project_id: comment.project_id,
            session_id: comment.session_id,
            subagent_id: comment.subagent_id,
            worktree: comment.worktree,
            file: comment.file,
            side: comment.side,
            lines: comment.lines,
            snippet: comment.snippet,
            body: comment.body,
            state: ReviewCommentState::Draft,
            created_at: at,
        })
    }

    /// One read back as it was saved.
    pub fn from_snapshot(snapshot: ReviewCommentSnapshot) -> Self {
        Self {
            id: snapshot.id,
            project_id: snapshot.project_id,
            session_id: snapshot.session_id,
            subagent_id: snapshot.subagent_id,
            worktree: snapshot.worktree,
            file: snapshot.file,
            side: snapshot.side,
            lines: snapshot.lines,
            snippet: snapshot.snippet,
            body: snapshot.body,
            state: snapshot.state,
            created_at: snapshot.created_at,
        }
    }

    pub fn snapshot(&self) -> ReviewCommentSnapshot {
        ReviewCommentSnapshot {
            id: self.id,
            project_id: self.project_id,
            session_id: self.session_id,
            subagent_id: self.subagent_id.clone(),
            worktree: self.worktree.clone(),
            file: self.file.clone(),
            side: self.side,
            lines: self.lines,
            snippet: self.snippet.clone(),
            body: self.body.clone(),
            state: self.state,
            created_at: self.created_at,
        }
    }

    pub fn id(&self) -> ReviewCommentId {
        self.id
    }

    pub fn project_id(&self) -> ProjectId {
        self.project_id
    }

    pub fn session_id(&self) -> SessionId {
        self.session_id
    }

    pub fn subagent_id(&self) -> Option<&AgentId> {
        self.subagent_id.as_ref()
    }

    pub fn worktree(&self) -> &Path {
        &self.worktree
    }

    pub fn file(&self) -> &RepoPath {
        &self.file
    }

    pub fn side(&self) -> DiffSide {
        self.side
    }

    pub fn lines(&self) -> LineRange {
        self.lines
    }

    pub fn snippet(&self) -> &str {
        &self.snippet
    }

    pub fn body(&self) -> &CommentBody {
        &self.body
    }

    pub fn state(&self) -> ReviewCommentState {
        self.state
    }

    pub fn created_at(&self) -> Timestamp {
        self.created_at
    }

    pub fn sent_at(&self) -> Option<Timestamp> {
        self.state.sent_at()
    }

    pub fn is_draft(&self) -> bool {
        matches!(self.state, ReviewCommentState::Draft)
    }

    /// Its lines are no longer in the file (it quotes them as they were).
    pub fn is_outdated(&self) -> bool {
        matches!(self.state, ReviewCommentState::Outdated)
    }

    pub fn is_sent(&self) -> bool {
        matches!(self.state, ReviewCommentState::Sent { .. })
    }

    /// Not sent yet: draft or outdated.
    pub fn is_unsent(&self) -> bool {
        !self.is_sent()
    }

    /// Whether it is about session `session_id`'s work in the worktree at `worktree`.
    pub fn is_in(&self, session_id: SessionId, worktree: &Path) -> bool {
        self.session_id == session_id && self.worktree == worktree
    }

    /// Says `body` now; `false` when it already did. `AlreadySent` once sent.
    pub fn edit(&mut self, body: CommentBody) -> Result<bool, ReviewError> {
        if self.is_sent() {
            return Err(ReviewError::AlreadySent(self.id.to_string()));
        }
        if self.body == body {
            return Ok(false);
        }
        self.body = body;
        Ok(true)
    }

    /// It was sent to its session at `at`; `false` when it already was.
    pub fn mark_sent(&mut self, at: Timestamp) -> bool {
        if self.is_sent() {
            return false;
        }
        self.state = ReviewCommentState::Sent { at };
        true
    }

    /// Follows its lines in the file's `current` text (`None`: the file is gone or cannot be
    /// shown as text). Returns whether its lines or its state changed. Sent and old-side comments
    /// do not move.
    pub fn reanchor(&mut self, current: Option<&str>) -> bool {
        if self.is_sent() || self.side == DiffSide::Old {
            return false;
        }
        let before = (self.lines, self.state);
        let found = current.and_then(|text| self.find_snippet_in(text));
        match found {
            Some(start) => {
                self.lines = self.lines.moved_to(start);
                self.state = ReviewCommentState::Draft;
            }
            None => self.state = ReviewCommentState::Outdated,
        }
        (self.lines, self.state) != before
    }

    /// The 1-based line its snippet starts at in `text`: where it was if it is still there,
    /// else the nearest place it appears whole.
    fn find_snippet_in(&self, text: &str) -> Option<u32> {
        let lines = file_lines(text);
        let snippet = snippet_lines(&self.snippet);
        let original = usize::try_from(self.lines.start() - 1).ok()?;
        let at = |index: usize| {
            lines
                .get(index..index + snippet.len())
                .is_some_and(|window| window == snippet.as_slice())
        };
        let index = if at(original) {
            original
        } else {
            (0..lines.len())
                .filter(|index| at(*index))
                .min_by_key(|index| index.abs_diff(original))?
        };
        u32::try_from(index + 1).ok()
    }
}

/// The lines of a snippet (a trailing empty line is a line: the range ended on a blank one).
fn snippet_lines(snippet: &str) -> Vec<&str> {
    snippet
        .split('\n')
        .map(|line| line.strip_suffix('\r').unwrap_or(line))
        .collect()
}

/// The lines of a file (its final line break ends the last line, it does not start one).
fn file_lines(text: &str) -> Vec<&str> {
    let text = text.strip_suffix('\n').unwrap_or(text);
    snippet_lines(text)
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use super::*;

    const AT: Timestamp = Timestamp::from_millis(1_000);

    fn new_comment(side: DiffSide, start: u32, end: u32, snippet: &str) -> NewReviewComment {
        NewReviewComment {
            project_id: ProjectId::new(),
            session_id: SessionId::new(),
            subagent_id: None,
            worktree: PathBuf::from("/work/app"),
            file: RepoPath::new("src/lib.rs").expect("valid"),
            side,
            lines: LineRange::new(start, end).expect("valid"),
            snippet: snippet.to_owned(),
            body: CommentBody::new("use a guard").expect("valid"),
        }
    }

    fn comment(start: u32, end: u32, snippet: &str) -> ReviewComment {
        ReviewComment::write(new_comment(DiffSide::New, start, end, snippet), AT).expect("valid")
    }

    #[test]
    fn a_new_comment_is_a_draft_quoting_one_line_per_line_of_its_range() {
        let draft = comment(2, 3, "b\nc");
        assert!(draft.is_draft() && draft.is_unsent());
        assert_eq!(draft.created_at(), AT);

        let mismatch = ReviewComment::write(new_comment(DiffSide::New, 2, 4, "b\nc"), AT);
        assert_eq!(
            mismatch,
            Err(ReviewError::SnippetMismatch {
                expected: 3,
                got: 2
            })
        );
        let ends_on_a_blank_line =
            ReviewComment::write(new_comment(DiffSide::New, 2, 3, "b\n"), AT);
        assert!(ends_on_a_blank_line.is_ok());
    }

    #[test]
    fn a_sent_comment_keeps_its_time_and_cannot_be_edited() {
        let mut sent = comment(1, 1, "a");
        assert!(
            sent.edit(CommentBody::new("better").expect("valid"))
                .expect("draft")
        );
        assert!(
            !sent
                .edit(CommentBody::new("better").expect("valid"))
                .expect("same")
        );

        assert!(sent.mark_sent(Timestamp::from_millis(2_000)));
        assert!(!sent.mark_sent(Timestamp::from_millis(3_000)));

        assert_eq!(sent.sent_at(), Some(Timestamp::from_millis(2_000)));
        assert_eq!(
            sent.edit(CommentBody::new("again").expect("valid")),
            Err(ReviewError::AlreadySent(sent.id().to_string()))
        );
    }

    #[test]
    fn lines_still_in_place_keep_their_anchor() {
        let mut anchored = comment(2, 3, "b\nc");

        assert!(!anchored.reanchor(Some("a\nb\nc\nd\n")));
        assert_eq!(anchored.lines(), LineRange::new(2, 3).expect("valid"));
        assert!(anchored.is_draft());
    }

    #[test]
    fn moved_lines_are_followed_to_the_nearest_place_they_appear() {
        let mut moved = comment(5, 5, "x");

        assert!(moved.reanchor(Some("x\n1\n2\n3\n4\n5\nx\n")));

        assert_eq!(moved.lines(), LineRange::new(7, 7).expect("valid"));
        assert!(moved.is_draft());
    }

    #[test]
    fn lines_gone_or_a_file_gone_make_it_outdated_with_its_original_snippet() {
        let mut gone = comment(2, 3, "b\nc");
        let mut deleted = comment(1, 1, "a");

        assert!(gone.reanchor(Some("a\nb\nC\n")));
        assert!(deleted.reanchor(None));

        assert!(gone.is_outdated() && gone.is_unsent());
        assert_eq!(gone.snippet(), "b\nc");
        assert_eq!(gone.lines(), LineRange::new(2, 3).expect("valid"));
        assert!(deleted.is_outdated());
    }

    #[test]
    fn an_outdated_comment_whose_lines_come_back_is_a_draft_again() {
        let mut outdated = comment(1, 1, "a");
        outdated.reanchor(Some("z\n"));

        assert!(outdated.reanchor(Some("z\na\n")));

        assert!(outdated.is_draft());
        assert_eq!(outdated.lines(), LineRange::new(2, 2).expect("valid"));
    }

    #[test]
    fn sent_and_old_side_comments_do_not_move() {
        let mut sent = comment(1, 1, "a");
        sent.mark_sent(AT);
        let mut old =
            ReviewComment::write(new_comment(DiffSide::Old, 1, 1, "a"), AT).expect("valid");

        assert!(!sent.reanchor(None));
        assert!(!old.reanchor(None));
        assert!(sent.is_sent());
        assert!(old.is_draft());
    }

    #[test]
    fn windows_line_endings_match_their_lines() {
        let mut anchored = comment(2, 2, "b");

        assert!(!anchored.reanchor(Some("a\r\nb\r\n")));
        assert!(anchored.is_draft());
    }
}
