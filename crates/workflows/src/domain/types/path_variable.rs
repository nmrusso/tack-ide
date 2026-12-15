/// A variable an artifact path may use: `{ticket}`, `{branch}`, `{session_name}` or `{feature}`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) enum PathVariable {
    Ticket,
    Branch,
    SessionName,
    Feature,
}

impl PathVariable {
    pub(crate) const ALL: [Self; 4] =
        [Self::Ticket, Self::Branch, Self::SessionName, Self::Feature];

    /// The name written between braces.
    pub(crate) fn name(self) -> &'static str {
        match self {
            Self::Ticket => "ticket",
            Self::Branch => "branch",
            Self::SessionName => "session_name",
            Self::Feature => "feature",
        }
    }

    pub(crate) fn from_name(name: &str) -> Option<Self> {
        Self::ALL
            .into_iter()
            .find(|variable| variable.name() == name)
    }
}
