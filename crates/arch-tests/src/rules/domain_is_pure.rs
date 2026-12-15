use crate::crate_kind::CrateKind;
use crate::layout::{APPLICATION, DOMAIN, INFRASTRUCTURE, PRESENTATION};
use crate::source_file::SourceFile;
use crate::source_index::SourceIndex;
use crate::violation::Violation;

pub(crate) const NAME: &str = "domain-is-pure";

const FORBIDDEN_LAYERS: [&[&str]; 3] = [&[APPLICATION], &[INFRASTRUCTURE], &[PRESENTATION]];

/// Besides [`super::OS_IO`]: the database, the infrastructure kernels, Tauri and the PTY.
const FORBIDDEN_CRATES: [&[&str]; 5] = [
    &["sqlx"],
    &["storage"],
    &["process"],
    &["tauri"],
    &["portable_pty"],
];

/// `domain` uses no other layer and nothing that touches the outside world. The kernel is held to
/// the same external purity because every domain depends on it.
pub(crate) fn check(file: &SourceFile, _index: &SourceIndex) -> Vec<Violation> {
    let in_domain = file.layer() == Some(DOMAIN);
    let in_kernel = file.kind == CrateKind::Kernel;
    if !in_domain && !in_kernel {
        return Vec::new();
    }
    let who = if in_kernel {
        "the shared kernel"
    } else {
        "the domain"
    };
    let mut violations = Vec::new();
    if in_domain {
        violations.extend(super::forbid_local(
            NAME,
            file,
            &FORBIDDEN_LAYERS,
            |layer| format!("{who} must not depend on the `{layer}` layer"),
        ));
    }
    for path in &file.paths {
        if let Some(prefix) = FORBIDDEN_CRATES
            .iter()
            .chain(super::OS_IO.iter())
            .find(|prefix| path.external_touches(prefix))
        {
            let detail = format!(
                "uses `{}`: {who} must not use `{}`; put it behind a port implemented in infrastructure",
                path.written,
                prefix.join("::")
            );
            violations.push(Violation::new(NAME, &file.display_path, path.line, detail));
        }
    }
    violations
}
