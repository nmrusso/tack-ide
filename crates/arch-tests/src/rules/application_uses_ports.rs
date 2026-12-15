use crate::layout::APPLICATION;
use crate::source_file::SourceFile;
use crate::source_index::SourceIndex;
use crate::violation::Violation;

pub(crate) const NAME: &str = "application-uses-ports";

/// `application` reaches the operating system (files, environment, sockets, watchers, the trash,
/// child processes) only through ports implemented in infrastructure. The `process` kernel is
/// reported by `process-only-in-infrastructure`, so it is not reported twice.
pub(crate) fn check(file: &SourceFile, _index: &SourceIndex) -> Vec<Violation> {
    if file.layer() != Some(APPLICATION) {
        return Vec::new();
    }
    let mut violations = Vec::new();
    for path in &file.paths {
        if let Some(prefix) = super::OS_IO
            .iter()
            .find(|prefix| path.external_touches(prefix))
        {
            let detail = format!(
                "uses `{}`: application must not use `{}`; reach the system through a port implemented in infrastructure",
                path.written,
                prefix.join("::")
            );
            violations.push(Violation::new(NAME, &file.display_path, path.line, detail));
        }
    }
    violations
}
