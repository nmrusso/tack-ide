/// Whether a detected CLI is one the app was tested with (`TestedVersionRange`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CliCompatibility {
    /// Its version is inside the tested range.
    Tested,
    /// It answered `--version`, but outside the tested range (or with no `major.minor.patch`
    /// to compare): `version` is the one it runs (`2.2.0`; the raw text when it had none).
    Untested { version: String },
    /// No version to compare: not installed, or `--version` did not answer.
    Unknown,
}
