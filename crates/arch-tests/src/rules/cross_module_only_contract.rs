use syn::{Item, Visibility};

use crate::crate_kind::CrateKind;
use crate::layout::{APPLICATION, DOMAIN, PRESENTATION};
use crate::path_ref::Target;
use crate::source_file::SourceFile;
use crate::source_index::SourceIndex;
use crate::violation::Violation;

pub(crate) const NAME: &str = "cross-module-only-contract";

const WIRING: &str = "wiring";
const SERVICES: &str = "services";

/// What a module's `lib.rs` may re-export: events, ports and payloads (with the domain types and
/// models their signatures mention), the views in `application::mappers` (other modules' commands
/// and views name them, e.g. a provider kind inside a session), the Tauri commands the
/// composition root registers, and `wiring`. Handlers, application services/validations,
/// infrastructure, event handlers and gateways stay `pub(crate)`. Of `domain::services`, only
/// the ports (traits) are contract: a domain service's rule stays inside its module (another
/// module asks it through a query or a port), checked by `is_a_port`.
const CONTRACT: [&[&str]; 11] = [
    &[WIRING],
    &[DOMAIN, "events"],
    &[DOMAIN, "types"],
    &[DOMAIN, "model"],
    &[DOMAIN, "repositories"],
    &[DOMAIN, SERVICES],
    &[APPLICATION, "commands"],
    &[APPLICATION, "queries"],
    &[APPLICATION, "ports"],
    &[APPLICATION, "mappers"],
    &[PRESENTATION, "commands"],
];

/// Cross-module access is enforced by Cargo and `pub(crate)`; this checks that a module's
/// `lib.rs` only re-exports its contract and defines nothing public itself.
pub(crate) fn check(file: &SourceFile, index: &SourceIndex) -> Vec<Violation> {
    if file.kind != CrateKind::Module || file.components != ["lib.rs"] {
        return Vec::new();
    }
    let mut violations = Vec::new();
    let mut flag = |line: usize, detail: String| {
        violations.push(Violation::new(NAME, &file.display_path, line, detail));
    };
    for path in file.paths.iter().filter(|path| path.reexported) {
        let Target::Local(segments) = &path.target else {
            continue;
        };
        if !CONTRACT.iter().any(|prefix| path.local_within(prefix)) {
            flag(
                path.line,
                format!(
                    "lib.rs re-exports `{}`, which is not part of the module contract",
                    path.written
                ),
            );
        } else if path.local_within(&[DOMAIN, SERVICES]) && !is_a_port(file, segments, index) {
            flag(
                path.line,
                format!(
                    "lib.rs re-exports `{}`, a domain service; only ports (traits) of `domain::services` are contract",
                    path.written
                ),
            );
        }
    }
    for item in &file.syntax.items {
        let Some((visibility, what, name)) = public_item(item) else {
            continue;
        };
        if !matches!(visibility, Visibility::Public(_)) {
            continue;
        }
        let line = name.span().start().line;
        if what == "mod" {
            if name != WIRING {
                flag(
                    line,
                    format!(
                        "lib.rs exposes the whole `{name}` module; declare it private and re-export only its contract"
                    ),
                );
            }
        } else {
            flag(
                line,
                format!(
                    "lib.rs defines public {what} `{name}`; lib.rs only re-exports the contract"
                ),
            );
        }
    }
    violations
}

fn public_item(item: &Item) -> Option<(&Visibility, &'static str, &syn::Ident)> {
    match item {
        Item::Const(i) => Some((&i.vis, "const", &i.ident)),
        Item::Enum(i) => Some((&i.vis, "enum", &i.ident)),
        Item::Fn(i) => Some((&i.vis, "fn", &i.sig.ident)),
        Item::Mod(i) => Some((&i.vis, "mod", &i.ident)),
        Item::Static(i) => Some((&i.vis, "static", &i.ident)),
        Item::Struct(i) => Some((&i.vis, "struct", &i.ident)),
        Item::Trait(i) => Some((&i.vis, "trait", &i.ident)),
        Item::TraitAlias(i) => Some((&i.vis, "trait alias", &i.ident)),
        Item::Type(i) => Some((&i.vis, "type", &i.ident)),
        Item::Union(i) => Some((&i.vis, "union", &i.ident)),
        _ => None,
    }
}

/// Whether `domain::services::<file>::<Name>` names a public trait defined in that file. A glob,
/// a path of another shape or a file that was not parsed is not (it cannot be shown to be one).
fn is_a_port(file: &SourceFile, segments: &[String], index: &SourceIndex) -> bool {
    let [_, _, module, name] = segments else {
        return false;
    };
    if name == "*" {
        return false;
    }
    let services_file = format!("{module}.rs");
    let Some(services) = index.file_at(&file.src_dir, &[DOMAIN, SERVICES, &services_file]) else {
        return false;
    };
    services.syntax.items.iter().any(|item| {
        matches!(item, Item::Trait(port) if port.ident == name && matches!(port.vis, Visibility::Public(_)))
    })
}
