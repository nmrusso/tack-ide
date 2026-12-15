use crate::layout::{APPLICATION, PRESENTATION};
use crate::source_file::SourceFile;
use crate::source_index::SourceIndex;
use crate::violation::Violation;

pub(crate) const NAME: &str = "process-only-in-infrastructure";

const FORBIDDEN_CRATE: &[&str] = &["process"];

/// Child processes (the `process` kernel) are started only from `infrastructure` (the CLI
/// adapters) and `wiring.rs`. `application` and `presentation` go through ports. `domain` is
/// covered by `domain-is-pure`, so it is not reported twice.
pub(crate) fn check(file: &SourceFile, _index: &SourceIndex) -> Vec<Violation> {
    let layer = file.layer();
    if layer != Some(APPLICATION) && layer != Some(PRESENTATION) {
        return Vec::new();
    }
    let who = layer.unwrap_or_default();
    file.paths
        .iter()
        .filter(|path| path.external_touches(FORBIDDEN_CRATE))
        .map(|path| {
            let detail = format!(
                "uses `{}`: {who} must not use the `process` kernel; only infrastructure and wiring.rs start processes (use a port)",
                path.written
            );
            Violation::new(NAME, &file.display_path, path.line, detail)
        })
        .collect()
}
