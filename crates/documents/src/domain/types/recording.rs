/// What recording a document changed in its session.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Recording {
    /// The session did not have it.
    New,
    /// It had it: it is its most recent one again.
    Again,
    /// Nothing changed.
    Unchanged,
}

impl Recording {
    pub fn is_new(self) -> bool {
        self == Self::New
    }

    pub fn changed_something(self) -> bool {
        self != Self::Unchanged
    }
}
