use crate::crate_kind::CrateKind;
use crate::layout::INFRASTRUCTURE;
use crate::path_ref::Target;
use crate::source_file::SourceFile;
use crate::source_index::SourceIndex;
use crate::violation::Violation;

pub(crate) const NAME: &str = "module-wiring-only-in-module-adapters";

const WIRING: &str = "wiring";
const SERVICES: &str = "services";
/// The file prefix of a cross-module adapter: `infrastructure/services/module_<name>.rs`.
const ADAPTER_PREFIX: &str = "module_";

/// Another module's handlers are reachable only through its `wiring` (its `<Module>Handlers`).
/// Two places may use it: `wiring.rs`, which hands them over, and the `module_*` adapters in
/// `infrastructure/services`, which implement one of this module's ports on them and are the
/// entry point into the other module (like a Tauri command is into this one). Anywhere else
/// a handler of another module would be called from inside a use case.
pub(crate) fn check(file: &SourceFile, index: &SourceIndex) -> Vec<Violation> {
    if file.kind != CrateKind::Module || may_use_other_wiring(file) {
        return Vec::new();
    }
    let mut violations = Vec::new();
    for path in &file.paths {
        let Target::External(segments) = &path.target else {
            continue;
        };
        let Some(module) = segments.first().filter(|first| index.is_module(first)) else {
            continue;
        };
        if path.external_touches(&[module.as_str(), WIRING]) {
            let detail = format!(
                "uses `{}`: only `{WIRING}.rs` and `{INFRASTRUCTURE}/{SERVICES}/{ADAPTER_PREFIX}*.rs` adapters may use another module's wiring (its handlers); depend on a port and implement it in a `{ADAPTER_PREFIX}*` adapter",
                path.written
            );
            violations.push(Violation::new(NAME, &file.display_path, path.line, detail));
        }
    }
    violations
}

fn may_use_other_wiring(file: &SourceFile) -> bool {
    match file.module.as_slice() {
        [root_file] => root_file == WIRING,
        [layer, sublayer, name] => {
            layer == INFRASTRUCTURE && sublayer == SERVICES && name.starts_with(ADAPTER_PREFIX)
        }
        _ => false,
    }
}
