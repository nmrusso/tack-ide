/// Why a session has a document. In order: a stronger reason replaces a weaker one.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum DocumentOrigin {
    /// Its path was printed in the session's terminal and the user clicked it.
    Printed,
    /// An answer of its agent, or of one of its subagents, names it.
    Named,
    /// Its agent, or one of its subagents, wrote it.
    Written,
}

impl DocumentOrigin {
    /// Its agents gave it, not the user pointing at it.
    pub fn is_from_an_agent(self) -> bool {
        self != Self::Printed
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Self::Printed => "printed",
            Self::Named => "named",
            Self::Written => "written",
        }
    }

    pub fn parse(text: &str) -> Option<Self> {
        [Self::Printed, Self::Named, Self::Written]
            .into_iter()
            .find(|origin| origin.as_str() == text)
    }
}
