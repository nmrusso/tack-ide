use serde::Serialize;

use crate::domain::types::detected_kind::DetectedKind;
use crate::domain::types::run_origin::RunOrigin;

/// Where a run configuration comes from, for the UI.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub enum RunOriginView {
    /// Written by the user.
    UserDefined,
    /// A `package.json` script.
    PackageScript,
    /// A Cargo binary.
    CargoBin,
    /// A Makefile target.
    MakeTarget,
    /// A Docker Compose file.
    DockerCompose,
}

impl From<RunOrigin> for RunOriginView {
    fn from(origin: RunOrigin) -> Self {
        match origin {
            RunOrigin::UserDefined => Self::UserDefined,
            RunOrigin::Detected(DetectedKind::PackageScript) => Self::PackageScript,
            RunOrigin::Detected(DetectedKind::CargoBin) => Self::CargoBin,
            RunOrigin::Detected(DetectedKind::MakeTarget) => Self::MakeTarget,
            RunOrigin::Detected(DetectedKind::DockerCompose) => Self::DockerCompose,
        }
    }
}
