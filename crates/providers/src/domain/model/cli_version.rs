use std::fmt;

/// The `major.minor.patch` a CLI reports in its `--version` text (`2.1.346 (Claude Code)`,
/// `codex-cli 0.169.0`): the first such triple in it, pre-release or build suffixes ignored.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct CliVersion {
    major: u64,
    minor: u64,
    patch: u64,
}

impl CliVersion {
    pub fn new(major: u64, minor: u64, patch: u64) -> Self {
        Self {
            major,
            minor,
            patch,
        }
    }

    /// The version in `text`, `None` when it has no `major.minor.patch`.
    pub fn parse(text: &str) -> Option<Self> {
        text.split(|c: char| !(c.is_ascii_digit() || c == '.'))
            .find_map(Self::parse_triple)
    }

    pub fn major(self) -> u64 {
        self.major
    }

    pub fn minor(self) -> u64 {
        self.minor
    }

    /// `1.2.3` (a token of digits and dots; anything past the third number is ignored).
    fn parse_triple(token: &str) -> Option<Self> {
        let mut numbers = token.split('.').map(str::parse::<u64>);
        let major = numbers.next()?.ok()?;
        let minor = numbers.next()?.ok()?;
        let patch = numbers.next()?.ok()?;
        Some(Self::new(major, minor, patch))
    }
}

impl fmt::Display for CliVersion {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "{}.{}.{}", self.major, self.minor, self.patch)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_the_version_claude_reports() {
        assert_eq!(
            CliVersion::parse("2.1.346 (Claude Code)"),
            Some(CliVersion::new(2, 1, 346))
        );
    }

    #[test]
    fn reads_the_version_codex_reports() {
        assert_eq!(
            CliVersion::parse("codex-cli 0.169.0"),
            Some(CliVersion::new(0, 169, 0))
        );
    }

    #[test]
    fn ignores_a_leading_v_and_pre_release_suffixes() {
        assert_eq!(
            CliVersion::parse("v1.2.3-beta.4"),
            Some(CliVersion::new(1, 2, 3))
        );
    }

    #[test]
    fn skips_tokens_that_are_not_a_full_triple() {
        assert_eq!(
            CliVersion::parse("tool 7 build 1.4 release 3.0.2"),
            Some(CliVersion::new(3, 0, 2))
        );
    }

    #[test]
    fn text_without_a_version_has_none() {
        assert_eq!(CliVersion::parse("development build"), None);
        assert_eq!(CliVersion::parse(""), None);
    }

    #[test]
    fn displays_as_major_minor_patch() {
        assert_eq!(CliVersion::new(0, 169, 0).to_string(), "0.169.0");
    }
}
