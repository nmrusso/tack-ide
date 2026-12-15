use crate::layout::{INFRASTRUCTURE, PRESENTATION};
use crate::source_file::SourceFile;
use crate::source_index::SourceIndex;
use crate::violation::Violation;

pub(crate) const NAME: &str = "presentation-not-to-infra";

/// Entry points get ready handlers from `wiring`; only `wiring` knows implementations.
pub(crate) fn check(file: &SourceFile, _index: &SourceIndex) -> Vec<Violation> {
    if file.layer() != Some(PRESENTATION) {
        return Vec::new();
    }
    super::forbid_local(NAME, file, &[&[INFRASTRUCTURE]], |layer| {
        format!(
            "presentation must not depend on the `{layer}` layer; only wiring.rs names implementations"
        )
    })
}
