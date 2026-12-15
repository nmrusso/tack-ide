use crate::domain::types::detected_kind::DetectedKind;

/// Where a run configuration comes from.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RunOrigin {
    /// Written by the user (Project settings → Run).
    UserDefined,
    /// Found in the project's files; when saved, the user's change of it.
    Detected(DetectedKind),
}
