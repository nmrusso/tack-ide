/// Whether whoever works in a place is still at it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum WorkState {
    /// An open session, or a subagent that has not ended (waiting for the user included).
    Active,
    /// A subagent that ended and is still listed.
    Finished,
}

impl WorkState {
    pub fn is_active(self) -> bool {
        self == Self::Active
    }

    /// The state of a place both work in: active while either is.
    #[must_use]
    pub fn or(self, other: Self) -> Self {
        if self.is_active() { self } else { other }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_place_is_active_while_anyone_in_it_is() {
        assert_eq!(WorkState::Finished.or(WorkState::Active), WorkState::Active);
        assert_eq!(WorkState::Active.or(WorkState::Finished), WorkState::Active);
        assert_eq!(
            WorkState::Finished.or(WorkState::Finished),
            WorkState::Finished
        );
    }
}
