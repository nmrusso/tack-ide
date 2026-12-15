use std::path::PathBuf;

/// The parts of an annotation as the UI sends them.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct AnnotationParts {
    pub image: Option<PathBuf>,
    pub url: Option<String>,
    pub selector: Option<String>,
    pub size: Option<(u32, u32)>,
    pub source: Option<String>,
    pub note: Option<String>,
}
