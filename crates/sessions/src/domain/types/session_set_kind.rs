/// What a session set is (TECHNICAL.md §3.5 Session sets). Said when it is saved, not told from how
/// many sessions it holds: a project with one open session can be put away as a group too.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SessionSetKind {
    /// A project's sessions put away together under a name, with their panes.
    Group,
    /// One session saved for later, under its own name.
    Single,
}

impl SessionSetKind {
    const ALL: [Self; 2] = [Self::Group, Self::Single];

    /// How it is saved.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Group => "group",
            Self::Single => "single",
        }
    }

    /// The one saved as `saved`; `None` when this app knows none (a newer one wrote it).
    pub fn from_saved(saved: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|kind| kind.as_str() == saved)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_kind_reads_back_as_it_was_saved_and_an_unknown_one_is_none() {
        for kind in SessionSetKind::ALL {
            assert_eq!(SessionSetKind::from_saved(kind.as_str()), Some(kind));
        }
        assert_eq!(SessionSetKind::from_saved("workspace"), None);
    }
}
