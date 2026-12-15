use std::path::{Path, PathBuf};

use crate::domain::model::cli_version::CliVersion;
use crate::domain::model::tested_version_range::TestedVersionRange;
use crate::domain::types::cli_compatibility::CliCompatibility;
use crate::domain::types::provider_kind::ProviderKind;

/// An agent CLI as detected on this machine.
///
/// Available only when its binary is on `PATH` **and** answered `--version`: a binary that hangs
/// or fails there would not run a session either.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Provider {
    kind: ProviderKind,
    binary_path: Option<PathBuf>,
    version: Option<String>,
}

impl Provider {
    /// Found at `binary_path`, reporting `version`.
    pub fn detected(kind: ProviderKind, binary_path: PathBuf, version: String) -> Self {
        Self {
            kind,
            binary_path: Some(binary_path),
            version: Some(version),
        }
    }

    /// Not on `PATH`.
    pub fn not_installed(kind: ProviderKind) -> Self {
        Self {
            kind,
            binary_path: None,
            version: None,
        }
    }

    /// On `PATH` at `binary_path`, but `--version` failed or did not answer in time.
    pub fn unresponsive(kind: ProviderKind, binary_path: PathBuf) -> Self {
        Self {
            kind,
            binary_path: Some(binary_path),
            version: None,
        }
    }

    pub fn kind(&self) -> ProviderKind {
        self.kind
    }

    pub fn binary_path(&self) -> Option<&Path> {
        self.binary_path.as_deref()
    }

    pub fn version(&self) -> Option<&str> {
        self.version.as_deref()
    }

    pub fn is_available(&self) -> bool {
        self.binary_path.is_some() && self.version.is_some()
    }

    /// The CLI releases the app was tested with for this provider.
    pub fn tested_versions(&self) -> TestedVersionRange {
        TestedVersionRange::of(self.kind)
    }

    /// Whether the version it reports is inside the tested range; a version text without a
    /// `major.minor.patch` cannot be vouched for, so it is untested too.
    pub fn cli_compatibility(&self) -> CliCompatibility {
        let Some(text) = self.version.as_deref() else {
            return CliCompatibility::Unknown;
        };
        match CliVersion::parse(text) {
            Some(version) if self.tested_versions().contains(version) => CliCompatibility::Tested,
            Some(version) => CliCompatibility::Untested {
                version: version.to_string(),
            },
            None => CliCompatibility::Untested {
                version: text.trim().to_owned(),
            },
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_detected_provider_is_available() {
        let provider = Provider::detected(
            ProviderKind::Claude,
            PathBuf::from("/usr/bin/claude"),
            "2.1.346 (Claude Code)".to_owned(),
        );

        assert!(provider.is_available());
        assert_eq!(provider.kind(), ProviderKind::Claude);
        assert_eq!(provider.binary_path(), Some(Path::new("/usr/bin/claude")));
        assert_eq!(provider.version(), Some("2.1.346 (Claude Code)"));
    }

    #[test]
    fn a_missing_provider_is_unavailable() {
        let provider = Provider::not_installed(ProviderKind::Codex);

        assert!(!provider.is_available());
        assert_eq!(provider.binary_path(), None);
        assert_eq!(provider.version(), None);
    }

    fn claude(version: &str) -> Provider {
        Provider::detected(
            ProviderKind::Claude,
            PathBuf::from("/usr/bin/claude"),
            version.to_owned(),
        )
    }

    #[test]
    fn a_version_inside_the_tested_range_is_tested() {
        assert_eq!(
            claude("2.1.346 (Claude Code)").cli_compatibility(),
            CliCompatibility::Tested
        );
        let codex = Provider::detected(
            ProviderKind::Codex,
            PathBuf::from("/usr/bin/codex"),
            "codex-cli 0.169.3".to_owned(),
        );
        assert_eq!(codex.cli_compatibility(), CliCompatibility::Tested);
    }

    #[test]
    fn a_version_outside_the_tested_range_is_untested() {
        assert_eq!(
            claude("2.2.0 (Claude Code)").cli_compatibility(),
            CliCompatibility::Untested {
                version: "2.2.0".to_owned()
            }
        );
        let codex = Provider::detected(
            ProviderKind::Codex,
            PathBuf::from("/usr/bin/codex"),
            "codex-cli 0.170.1".to_owned(),
        );
        assert_eq!(
            codex.cli_compatibility(),
            CliCompatibility::Untested {
                version: "0.170.1".to_owned()
            }
        );
    }

    #[test]
    fn a_version_text_without_a_number_is_untested_as_reported() {
        assert_eq!(
            claude(" nightly (Claude Code)\n").cli_compatibility(),
            CliCompatibility::Untested {
                version: "nightly (Claude Code)".to_owned()
            }
        );
    }

    #[test]
    fn without_a_version_compatibility_is_unknown() {
        assert_eq!(
            Provider::not_installed(ProviderKind::Claude).cli_compatibility(),
            CliCompatibility::Unknown
        );
        assert_eq!(
            Provider::unresponsive(ProviderKind::Codex, PathBuf::from("/usr/bin/codex"))
                .cli_compatibility(),
            CliCompatibility::Unknown
        );
    }

    #[test]
    fn a_binary_without_a_version_is_unavailable() {
        let provider = Provider::unresponsive(ProviderKind::Codex, PathBuf::from("/usr/bin/codex"));

        assert!(!provider.is_available());
        assert_eq!(provider.binary_path(), Some(Path::new("/usr/bin/codex")));
        assert_eq!(provider.version(), None);
    }
}
