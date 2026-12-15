use syn::{Item, ItemImpl};

use crate::crate_kind::CrateKind;
use crate::layout::{DOMAIN, INFRASTRUCTURE};
use crate::source_file::SourceFile;
use crate::source_index::SourceIndex;
use crate::violation::Violation;

pub(crate) const NAME: &str = "repository-ports-in-domain";

const REPOSITORIES: &str = "repositories";
const SUFFIX: &str = "Repository";

/// Every repository has its port (a trait) in `domain/repositories`: a `*Repository` trait is
/// defined nowhere else, and every `*Repository` type in infrastructure implements one of them,
/// so application never names the SQLite (or in-memory) type.
pub(crate) fn check(file: &SourceFile, _index: &SourceIndex) -> Vec<Violation> {
    if file.kind != CrateKind::Module {
        return Vec::new();
    }
    let mut violations = Vec::new();
    let in_domain_repositories =
        file.module.len() >= 2 && file.module[0] == DOMAIN && file.module[1] == REPOSITORIES;
    for item in &file.syntax.items {
        if let Item::Trait(port) = item
            && port.ident.to_string().ends_with(SUFFIX)
            && !in_domain_repositories
        {
            let detail = format!(
                "defines the repository port `{}` outside domain/repositories; every repository's trait lives there",
                port.ident
            );
            violations.push(Violation::new(
                NAME,
                &file.display_path,
                port.ident.span().start().line,
                detail,
            ));
        }
    }
    if file.layer() == Some(INFRASTRUCTURE) {
        for item in &file.syntax.items {
            let Item::Struct(adapter) = item else {
                continue;
            };
            let name = adapter.ident.to_string();
            if name.ends_with(SUFFIX) && !implements_a_domain_repository(file, &name) {
                let detail = format!(
                    "`{name}` implements no trait of domain/repositories; application must reach it through that port"
                );
                violations.push(Violation::new(
                    NAME,
                    &file.display_path,
                    adapter.ident.span().start().line,
                    detail,
                ));
            }
        }
    }
    violations
}

/// Whether the file has `impl <Trait> for <name>` with `<Trait>` resolving into
/// `domain::repositories` (imported, written in full, or through a glob of that module).
fn implements_a_domain_repository(file: &SourceFile, name: &str) -> bool {
    file.syntax.items.iter().any(|item| {
        let Item::Impl(implementation) = item else {
            return false;
        };
        let Some(port) = trait_name(implementation) else {
            return false;
        };
        super::is_impl_for(implementation, name)
            && file.paths.iter().any(|path| {
                path.local_touches(&[DOMAIN, REPOSITORIES])
                    && path
                        .written
                        .rsplit("::")
                        .next()
                        .is_some_and(|last| last == port || last == "*")
            })
    })
}

fn trait_name(implementation: &ItemImpl) -> Option<String> {
    let (_, path, _) = implementation.trait_.as_ref()?;
    path.segments
        .last()
        .map(|segment| segment.ident.to_string())
}
