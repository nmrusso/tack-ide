use std::fmt;

/// Which side of a diff a comment is on: the lines before the change (removed or unchanged) or
/// after it (added or unchanged).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum DiffSide {
    Old,
    New,
}

impl DiffSide {
    /// Its stored form.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Old => "old",
            Self::New => "new",
        }
    }

    /// From its stored form; `None` for anything else.
    pub fn parse(text: &str) -> Option<Self> {
        match text {
            "old" => Some(Self::Old),
            "new" => Some(Self::New),
            _ => None,
        }
    }
}

impl fmt::Display for DiffSide {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(self.as_str())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_back_what_it_stores() {
        for side in [DiffSide::Old, DiffSide::New] {
            assert_eq!(DiffSide::parse(side.as_str()), Some(side));
        }
        assert_eq!(DiffSide::parse("left"), None);
    }
}
