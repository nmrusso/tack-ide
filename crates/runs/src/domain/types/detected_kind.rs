/// The project file a detected run configuration comes from.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum DetectedKind {
    /// A `scripts` entry of `package.json`.
    PackageScript,
    /// A binary of a Cargo package.
    CargoBin,
    /// A target of the `Makefile`.
    MakeTarget,
    /// A Docker Compose file.
    DockerCompose,
}

impl DetectedKind {
    /// Stable text form (storage, keys).
    pub fn as_str(self) -> &'static str {
        match self {
            Self::PackageScript => "package",
            Self::CargoBin => "cargo",
            Self::MakeTarget => "make",
            Self::DockerCompose => "compose",
        }
    }

    pub fn parse(text: &str) -> Option<Self> {
        match text {
            "package" => Some(Self::PackageScript),
            "cargo" => Some(Self::CargoBin),
            "make" => Some(Self::MakeTarget),
            "compose" => Some(Self::DockerCompose),
            _ => None,
        }
    }
}
