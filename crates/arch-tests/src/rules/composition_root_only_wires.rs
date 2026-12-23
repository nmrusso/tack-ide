use syn::{Ident, Item};

use crate::crate_kind::CrateKind;
use crate::layout::sublayers_of;
use crate::path_ref::Target;
use crate::source_file::SourceFile;
use crate::source_index::SourceIndex;
use crate::violation::Violation;

pub(crate) const NAME: &str = "composition-root-only-wires";

/// The composition root's files that adapt the operating system for the app itself (the
/// instance lock, moving the old build's folders, the log folder, the login-shell environment,
/// relaunching, the updater, the preview's native webviews, locating `tack-hook`, the theme the
/// window opens in). Only they may use [`OS_ADAPTERS`].
const ADAPTER_FILES: [&str; 11] = [
    "activity.rs",
    "instance_lock.rs",
    "legacy_data.rs",
    "logging.rs",
    "launcher_traces.rs",
    "login_environment.rs",
    "login_shell_environment.rs",
    "preview_host.rs",
    "relaunch.rs",
    "updater.rs",
    "window_theme.rs",
];

/// Besides [`super::OS_IO`]: the process kernel and the PTY.
const OS_ADAPTERS: [&[&str]; 2] = [&["process"], &["portable_pty"]];

/// `std::process::ExitCode` is the value `main` returns, not a way to reach the OS.
const NOT_OS_IO: [&str; 3] = ["std", "process", "ExitCode"];

/// Use-case types, which live in a module's `application` layer.
const USE_CASE_SUFFIXES: [&str; 3] = ["Handler", "Command", "Query"];

/// Repository ports are domain types, which live in a module's `domain/repositories`.
const REPOSITORY_SUFFIX: &str = "Repository";

/// The Tauri composition root (`apps/desktop/src-tauri/src`) builds the kernel and every
/// module, registers their state and commands and runs the app. It may hold any module's
/// handlers (it is an entry point), but it is not a module:
///
/// - it defines no use case (`*Handler`, `*Command`, `*Query` types) and no domain type (a
///   `*Repository`, or a layer folder such as `domain/`): those belong in a module crate;
/// - it reaches the OS (`super::OS_IO`, the process kernel, the PTY) only in its listed adapter
///   files, so `lib.rs` and the rest stay wiring.
pub(crate) fn check(file: &SourceFile, _index: &SourceIndex) -> Vec<Violation> {
    if file.kind != CrateKind::CompositionRoot {
        return Vec::new();
    }
    let mut found: Vec<(usize, String)> = Vec::new();
    if let [folder, _, ..] = file.components.as_slice()
        && sublayers_of(folder).is_some()
    {
        found.push((
            1,
            format!(
                "`{folder}/` is a layer; the composition root has none (a layered concept is a module crate)"
            ),
        ));
    }
    module_types(&file.syntax.items, &mut found);
    if !ADAPTER_FILES.contains(&file.components.join("/").as_str()) {
        os_io(file, &mut found);
    }
    found
        .into_iter()
        .map(|(line, detail)| Violation::new(NAME, &file.display_path, line, detail))
        .collect()
}

/// Use-case and repository types defined in `items` (inline modules included).
fn module_types(items: &[Item], found: &mut Vec<(usize, String)>) {
    for item in items {
        let ident: &Ident = match item {
            Item::Struct(i) => &i.ident,
            Item::Enum(i) => &i.ident,
            Item::Trait(i) => &i.ident,
            Item::Type(i) => &i.ident,
            Item::Union(i) => &i.ident,
            Item::Mod(inline) => {
                if let Some((_, inner)) = &inline.content {
                    module_types(inner, found);
                }
                continue;
            }
            _ => continue,
        };
        let name = ident.to_string();
        let ends_with = |suffix: &str| name.ends_with(suffix) && name != suffix;
        let detail = if let Some(suffix) = USE_CASE_SUFFIXES.into_iter().find(|s| ends_with(s)) {
            format!(
                "`{name}` is a `*{suffix}`, a use case; it belongs in a module's application layer, not in the composition root"
            )
        } else if ends_with(REPOSITORY_SUFFIX) {
            format!(
                "`{name}` is a `*{REPOSITORY_SUFFIX}`, a domain type; it belongs in a module's domain/repositories, not in the composition root"
            )
        } else {
            continue;
        };
        found.push((ident.span().start().line, detail));
    }
}

fn os_io(file: &SourceFile, found: &mut Vec<(usize, String)>) {
    for path in &file.paths {
        if matches!(&path.target, Target::External(segments) if segments == &NOT_OS_IO) {
            continue;
        }
        if let Some(prefix) = super::OS_IO
            .iter()
            .chain(OS_ADAPTERS.iter())
            .find(|prefix| path.external_touches(prefix))
        {
            found.push((
                path.line,
                format!(
                    "uses `{}`: the composition root reaches `{}` only in its adapter files ({}); keep this file wiring",
                    path.written,
                    prefix.join("::"),
                    ADAPTER_FILES.join(", ")
                ),
            ));
        }
    }
}
