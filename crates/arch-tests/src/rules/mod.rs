//! One file per rule of `docs/TECHNICAL.md` §3.6. Each exposes `NAME` and `check`.

mod application_not_to_infra_or_presentation;
mod application_uses_ports;
mod composition_root_only_wires;
mod cross_module_only_contract;
mod domain_is_pure;
mod event_handlers_only_dispatch;
mod every_file_in_a_fixed_sublayer;
mod handlers_do_not_call_handlers;
mod module_wiring_only_in_module_adapters;
mod presentation_not_to_infra;
mod process_only_in_infrastructure;
mod repository_ports_in_domain;
mod storage_only_in_infrastructure;
mod sublayer_naming;
mod tests_only_in_domain;

use syn::{ItemImpl, Type};

use crate::source_file::SourceFile;
use crate::source_index::SourceIndex;
use crate::violation::Violation;

/// Crates and modules that reach the operating system (files, environment, sockets, child
/// processes, watchers, the trash, raw syscalls, the Win32 API). Neither the domain
/// (`domain-is-pure`) nor application (`application-uses-ports`) may use them: they go behind a
/// port.
pub(crate) const OS_IO: [&[&str]; 14] = [
    &["std", "process"],
    &["std", "env"],
    &["std", "fs"],
    &["std", "net"],
    &["std", "os", "unix", "net"],
    &["tokio", "fs"],
    &["tokio", "net"],
    &["tokio", "process"],
    &["notify"],
    &["ignore"],
    &["trash"],
    &["nix"],
    &["rustix"],
    &["windows_sys"],
];

pub(crate) struct Rule {
    pub(crate) name: &'static str,
    /// Checks one file; the index holds every parsed file of the tree (no rule reads the disk).
    pub(crate) check: fn(&SourceFile, &SourceIndex) -> Vec<Violation>,
}

pub(crate) const ALL: [Rule; 15] = [
    Rule {
        name: domain_is_pure::NAME,
        check: domain_is_pure::check,
    },
    Rule {
        name: application_not_to_infra_or_presentation::NAME,
        check: application_not_to_infra_or_presentation::check,
    },
    Rule {
        name: presentation_not_to_infra::NAME,
        check: presentation_not_to_infra::check,
    },
    Rule {
        name: storage_only_in_infrastructure::NAME,
        check: storage_only_in_infrastructure::check,
    },
    Rule {
        name: process_only_in_infrastructure::NAME,
        check: process_only_in_infrastructure::check,
    },
    Rule {
        name: every_file_in_a_fixed_sublayer::NAME,
        check: every_file_in_a_fixed_sublayer::check,
    },
    Rule {
        name: handlers_do_not_call_handlers::NAME,
        check: handlers_do_not_call_handlers::check,
    },
    Rule {
        name: event_handlers_only_dispatch::NAME,
        check: event_handlers_only_dispatch::check,
    },
    Rule {
        name: cross_module_only_contract::NAME,
        check: cross_module_only_contract::check,
    },
    Rule {
        name: tests_only_in_domain::NAME,
        check: tests_only_in_domain::check,
    },
    Rule {
        name: repository_ports_in_domain::NAME,
        check: repository_ports_in_domain::check,
    },
    Rule {
        name: sublayer_naming::NAME,
        check: sublayer_naming::check,
    },
    Rule {
        name: application_uses_ports::NAME,
        check: application_uses_ports::check,
    },
    Rule {
        name: module_wiring_only_in_module_adapters::NAME,
        check: module_wiring_only_in_module_adapters::check,
    },
    Rule {
        name: composition_root_only_wires::NAME,
        check: composition_root_only_wires::check,
    },
];

pub(crate) const fn names() -> [&'static str; ALL.len()] {
    let mut names = [""; ALL.len()];
    let mut index = 0;
    while index < ALL.len() {
        names[index] = ALL[index].name;
        index += 1;
    }
    names
}

/// Flags every crate-local path of `file` that reaches into one of `forbidden` (`["a", "b"]`).
pub(crate) fn forbid_local(
    rule: &'static str,
    file: &SourceFile,
    forbidden: &[&[&str]],
    why: impl Fn(&str) -> String,
) -> Vec<Violation> {
    let mut violations = Vec::new();
    for path in &file.paths {
        if let Some(prefix) = forbidden.iter().find(|prefix| path.local_touches(prefix)) {
            let detail = format!("uses `{}`: {}", path.written, why(&prefix.join("::")));
            violations.push(Violation::new(rule, &file.display_path, path.line, detail));
        }
    }
    violations
}

/// True if `implementation` is an `impl .. for <name>` (or `impl <name>`), generics ignored.
pub(crate) fn is_impl_for(implementation: &ItemImpl, name: &str) -> bool {
    matches!(&*implementation.self_ty, Type::Path(target)
        if target.path.segments.last().is_some_and(|segment| segment.ident == name))
}
