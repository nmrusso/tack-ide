use std::fmt;

use crate::domain::model::cli_version::CliVersion;
use crate::domain::types::provider_kind::ProviderKind;

/// The CLI releases the app was tested with: one `major.minor.x` series per provider (hook
/// payloads, flags and transcripts are covered by the contract fixtures of that series).
/// Outside it the app still runs, but says the version is untested (TECHNICAL.md §6.1).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TestedVersionRange {
    major: u64,
    minor: u64,
}

impl TestedVersionRange {
    /// Claude Code `2.1.x` (fixtures: `claude-2.1.346`).
    pub const CLAUDE: Self = Self::series(2, 1);
    /// Codex `0.169.x` (fixtures: `codex-0.169.0`).
    pub const CODEX: Self = Self::series(0, 169);

    /// Every `major.minor.*` release.
    pub const fn series(major: u64, minor: u64) -> Self {
        Self { major, minor }
    }

    /// The range tested for `kind`.
    pub fn of(kind: ProviderKind) -> Self {
        match kind {
            ProviderKind::Claude => Self::CLAUDE,
            ProviderKind::Codex => Self::CODEX,
        }
    }

    pub fn contains(self, version: CliVersion) -> bool {
        version.major() == self.major && version.minor() == self.minor
    }
}

impl fmt::Display for TestedVersionRange {
    /// `2.1.x`.
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "{}.{}.x", self.major, self.minor)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn claude_is_tested_on_the_2_1_series() {
        let range = TestedVersionRange::of(ProviderKind::Claude);

        assert!(range.contains(CliVersion::new(2, 1, 0)));
        assert!(range.contains(CliVersion::new(2, 1, 346)));
        assert!(!range.contains(CliVersion::new(2, 2, 0)));
        assert!(!range.contains(CliVersion::new(2, 0, 99)));
        assert!(!range.contains(CliVersion::new(3, 1, 0)));
    }

    #[test]
    fn codex_is_tested_on_the_0_169_series() {
        let range = TestedVersionRange::of(ProviderKind::Codex);

        assert!(range.contains(CliVersion::new(0, 169, 0)));
        assert!(range.contains(CliVersion::new(0, 169, 12)));
        assert!(!range.contains(CliVersion::new(0, 170, 0)));
        assert!(!range.contains(CliVersion::new(0, 168, 3)));
        assert!(!range.contains(CliVersion::new(1, 169, 0)));
    }

    #[test]
    fn displays_as_a_series() {
        assert_eq!(TestedVersionRange::CLAUDE.to_string(), "2.1.x");
        assert_eq!(TestedVersionRange::CODEX.to_string(), "0.169.x");
    }
}
