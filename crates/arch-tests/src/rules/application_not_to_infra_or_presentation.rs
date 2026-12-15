use crate::layout::{APPLICATION, INFRASTRUCTURE, PRESENTATION};
use crate::source_file::SourceFile;
use crate::source_index::SourceIndex;
use crate::violation::Violation;

pub(crate) const NAME: &str = "application-not-to-infra-or-presentation";

/// `application` depends on the domain and its own ports, never on adapters or entry points.
pub(crate) fn check(file: &SourceFile, _index: &SourceIndex) -> Vec<Violation> {
    if file.layer() != Some(APPLICATION) {
        return Vec::new();
    }
    super::forbid_local(NAME, file, &[&[INFRASTRUCTURE], &[PRESENTATION]], |layer| {
        format!("application must not depend on the `{layer}` layer; use a port")
    })
}
