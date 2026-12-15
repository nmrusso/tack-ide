use crate::layout::{APPLICATION, PRESENTATION};
use crate::source_file::SourceFile;
use crate::source_index::SourceIndex;
use crate::violation::Violation;

pub(crate) const NAME: &str = "storage-only-in-infrastructure";

const FORBIDDEN_CRATES: [&[&str]; 2] = [&["sqlx"], &["storage"]];

/// The database (`sqlx`, the `storage` kernel and its pool) is reached only from
/// `infrastructure` (the `Sqlite*` adapters) and `wiring.rs` (which hands them the pool).
/// `application` and `presentation` go through repository ports. `domain` is covered by
/// `domain-is-pure`, so it is not reported twice.
pub(crate) fn check(file: &SourceFile, _index: &SourceIndex) -> Vec<Violation> {
    let layer = file.layer();
    if layer != Some(APPLICATION) && layer != Some(PRESENTATION) {
        return Vec::new();
    }
    let who = layer.unwrap_or_default();
    let mut violations = Vec::new();
    for path in &file.paths {
        if let Some(prefix) = FORBIDDEN_CRATES
            .iter()
            .find(|prefix| path.external_touches(prefix))
        {
            let detail = format!(
                "uses `{}`: {who} must not use `{}`; only infrastructure and wiring.rs reach the database (use a repository port)",
                path.written,
                prefix.join("::")
            );
            violations.push(Violation::new(NAME, &file.display_path, path.line, detail));
        }
    }
    violations
}
