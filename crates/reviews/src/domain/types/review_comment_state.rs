use shared::Timestamp;

/// Where a review comment is in its life. Branch on `ReviewComment`'s predicates, not on this
/// enum.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ReviewCommentState {
    /// Written, not sent yet; anchored to the lines it quotes.
    Draft,
    /// Not sent yet, and the lines it quotes are no longer in the file: it keeps its original
    /// snippet and can still be sent.
    Outdated,
    /// Sent to its session at `at`.
    Sent { at: Timestamp },
}

impl ReviewCommentState {
    /// Its stored form (`sent_at` is stored apart).
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Draft => "draft",
            Self::Outdated => "outdated",
            Self::Sent { .. } => "sent",
        }
    }

    /// From its stored form; `None` for anything else, or `sent` without `sent_at`.
    pub fn parse(text: &str, sent_at: Option<Timestamp>) -> Option<Self> {
        match (text, sent_at) {
            ("draft", _) => Some(Self::Draft),
            ("outdated", _) => Some(Self::Outdated),
            ("sent", Some(at)) => Some(Self::Sent { at }),
            _ => None,
        }
    }

    pub fn sent_at(self) -> Option<Timestamp> {
        match self {
            Self::Sent { at } => Some(at),
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_back_what_it_stores() {
        let at = Timestamp::from_millis(5);
        for state in [
            ReviewCommentState::Draft,
            ReviewCommentState::Outdated,
            ReviewCommentState::Sent { at },
        ] {
            assert_eq!(
                ReviewCommentState::parse(state.as_str(), state.sent_at()),
                Some(state)
            );
        }
        assert_eq!(ReviewCommentState::parse("sent", None), None);
        assert_eq!(ReviewCommentState::parse("archived", None), None);
    }
}
