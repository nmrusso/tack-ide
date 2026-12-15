use std::fmt;

/// The id of a run's terminal (the Terminal module's), as text.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct TerminalRef(String);

impl TerminalRef {
    pub fn new(id: impl Into<String>) -> Self {
        Self(id.into())
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for TerminalRef {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.0)
    }
}
