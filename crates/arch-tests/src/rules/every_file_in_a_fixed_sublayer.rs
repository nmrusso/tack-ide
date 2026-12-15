use syn::{Item, Meta};

use crate::crate_kind::CrateKind;
use crate::layout::{DOMAIN, MOD_FILE, ROOT_FILES, TESTS_FILE, layer_names, sublayers_of};
use crate::source_file::SourceFile;
use crate::source_index::SourceIndex;
use crate::violation::Violation;

pub(crate) const NAME: &str = "every-file-in-a-fixed-sublayer";

/// In a module crate, a file is `lib.rs`, `wiring.rs`, a layer's `mod.rs`, or sits directly in
/// one of that layer's fixed sublayers. The one exception is the domain's unit tests moved out of
/// a file: `domain/<sublayer>/<name>/tests.rs`, declared by `<name>.rs` as
/// `#[cfg(test)] mod tests;`.
pub(crate) fn check(file: &SourceFile, index: &SourceIndex) -> Vec<Violation> {
    if file.kind != CrateKind::Module {
        return Vec::new();
    }
    let parts: Vec<&str> = file.components.iter().map(String::as_str).collect();
    let problem = match parts.as_slice() {
        [name] if ROOT_FILES.contains(name) => None,
        [_] => Some(format!(
            "loose file at the crate root; only {} live there",
            ROOT_FILES.join(" and ")
        )),
        [dir, rest @ ..] => match sublayers_of(dir) {
            None => Some(format!("`{dir}/` is not a layer ({})", layer_names())),
            Some(sublayers) => match rest {
                [name] if *name == MOD_FILE => None,
                [_] => Some(format!(
                    "file directly in `{dir}/`; it must sit in one of its sublayers ({})",
                    sublayers.join(", ")
                )),
                [sublayer, ..] if !sublayers.contains(sublayer) => Some(format!(
                    "`{sublayer}` is not a sublayer of `{dir}` ({})",
                    sublayers.join(", ")
                )),
                [] | [_, _] => None,
                [sublayer, owner, name] if *name == TESTS_FILE => {
                    sibling_tests_problem(file, index, dir, sublayer, owner)
                }
                [sublayer, ..] => Some(format!(
                    "folder inside `{dir}/{sublayer}/`; files sit directly in a sublayer"
                )),
            },
        },
        [] => None,
    };
    problem
        .map(|detail| vec![Violation::new(NAME, &file.display_path, 1, detail)])
        .unwrap_or_default()
}

/// `layer/sublayer/owner/tests.rs` is the domain's sibling test file of `owner.rs`, and only if
/// `owner.rs` declares it as `#[cfg(test)] mod tests;`.
fn sibling_tests_problem(
    file: &SourceFile,
    index: &SourceIndex,
    layer: &str,
    sublayer: &str,
    owner: &str,
) -> Option<String> {
    if layer != DOMAIN {
        return Some(format!(
            "`{layer}/{sublayer}/{owner}/{TESTS_FILE}`: a sibling test file is allowed only in the domain; test `{layer}` from `tests/{layer}/`"
        ));
    }
    let owner_file = format!("{owner}.rs");
    let declared = index
        .file_at(&file.src_dir, &[layer, sublayer, &owner_file])
        .is_some_and(declares_test_module);
    if declared {
        None
    } else {
        Some(format!(
            "folder inside `{layer}/{sublayer}/`; a sibling `{owner}/{TESTS_FILE}` needs `{owner}.rs` to declare `#[cfg(test)] mod tests;`"
        ))
    }
}

/// Whether `owner` declares `#[cfg(test)] mod tests;` (an external module).
fn declares_test_module(owner: &SourceFile) -> bool {
    owner.syntax.items.iter().any(|item| {
        matches!(item, Item::Mod(module)
        if module.ident == "tests"
            && module.content.is_none()
            && module.attrs.iter().any(|attribute| {
                attribute.path().is_ident("cfg")
                    && attribute
                        .parse_args::<Meta>()
                        .is_ok_and(|predicate| predicate.path().is_ident("test"))
            }))
    })
}
