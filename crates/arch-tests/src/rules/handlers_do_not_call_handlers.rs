use crate::layout::APPLICATION;
use crate::source_file::SourceFile;
use crate::source_index::SourceIndex;
use crate::violation::Violation;

pub(crate) const NAME: &str = "handlers-do-not-call-handlers";

const HANDLERS: &str = "handlers";

/// A handler file uses nothing from `application/handlers` but itself; shared logic goes in
/// `application/services`. The sublayer's `mod.rs` may re-export its handlers.
pub(crate) fn check(file: &SourceFile, _index: &SourceIndex) -> Vec<Violation> {
    if !file.is_file_of_sublayer(APPLICATION, HANDLERS) {
        return Vec::new();
    }
    let mut violations = Vec::new();
    for path in &file.paths {
        if path.local_touches(&[APPLICATION, HANDLERS]) && !path.local_within(&file.module) {
            let detail = format!(
                "uses `{}`: a handler must not use another handler; move the shared logic to application/services",
                path.written
            );
            violations.push(Violation::new(NAME, &file.display_path, path.line, detail));
        }
    }
    violations
}
