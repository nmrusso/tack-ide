use proc_macro2::{Ident, TokenStream, TokenTree};
use syn::visit::Visit;
use syn::{Fields, ImplItem, Item, ReturnType};

use crate::crate_kind::CrateKind;
use crate::layout::{APPLICATION, INFRASTRUCTURE, PRESENTATION, sublayers_of};
use crate::source_file::SourceFile;
use crate::source_index::SourceIndex;
use crate::violation::Violation;

pub(crate) const NAME: &str = "sublayer-naming";

const HANDLERS: &str = "handlers";
const COMMANDS: &str = "commands";
const QUERIES: &str = "queries";

/// Names follow the sublayers (`docs/TECHNICAL.md` §3.3):
///
/// - a file holds one main type named after it, or the free functions (and constants) of one
///   stateless concept; in `application/{handlers,commands,queries}` the type is mandatory, and
///   a handler's file is `<action>_<name>_handler.rs` defining `<Action><Name>Handler`;
/// - `*Command` and `*Query` payloads sit in `application/commands` and `application/queries`,
///   and `*Handler` types in `application/handlers`;
/// - no unit struct is a namespace (`pub struct X;` + `impl X { fn .. }` without a receiver
///   nor a trait impl): a stateless concept is module-level functions;
/// - traits use standard Rust naming, no `I` prefix.
///
/// The last two also hold in the shared kernel.
pub(crate) fn check(file: &SourceFile, _index: &SourceIndex) -> Vec<Violation> {
    if !matches!(file.kind, CrateKind::Module | CrateKind::Kernel) {
        return Vec::new();
    }
    let mut found: Vec<(usize, String)> = Vec::new();
    i_prefixed_traits(file, &mut found);
    unit_struct_namespaces(file, &mut found);
    if let Some((layer, sublayer, stem)) = sublayer_file(file) {
        main_type(file, layer, sublayer, stem, &mut found);
        use_case_types(file, layer, sublayer, &mut found);
    }
    found
        .into_iter()
        .map(|(line, detail)| Violation::new(NAME, &file.display_path, line, detail))
        .collect()
}

/// `(layer, sublayer, file stem)` of a module-crate file sitting directly in a fixed sublayer.
fn sublayer_file(file: &SourceFile) -> Option<(&str, &str, &str)> {
    if file.kind != CrateKind::Module {
        return None;
    }
    let [layer, sublayer, stem] = file.module.as_slice() else {
        return None;
    };
    sublayers_of(layer)?
        .contains(&sublayer.as_str())
        .then_some((layer.as_str(), sublayer.as_str(), stem.as_str()))
}

fn i_prefixed_traits(file: &SourceFile, found: &mut Vec<(usize, String)>) {
    for item in &file.syntax.items {
        let Item::Trait(port) = item else {
            continue;
        };
        let name = port.ident.to_string();
        let mut chars = name.chars();
        let i_prefixed = chars.next() == Some('I')
            && chars.next().is_some_and(char::is_uppercase)
            && chars.next().is_some_and(char::is_lowercase);
        if i_prefixed {
            found.push((
                port.ident.span().start().line,
                format!(
                    "trait `{name}` has an `I` prefix; name traits the standard Rust way (`{}`)",
                    &name[1..]
                ),
            ));
        }
    }
}

fn unit_struct_namespaces(file: &SourceFile, found: &mut Vec<(usize, String)>) {
    for item in &file.syntax.items {
        let Item::Struct(unit) = item else {
            continue;
        };
        if !matches!(unit.fields, Fields::Unit) {
            continue;
        }
        let name = unit.ident.to_string();
        if is_a_namespace(&file.syntax.items, &name) {
            found.push((
                unit.ident.span().start().line,
                format!(
                    "unit struct `{name}` is only a namespace for associated functions; make them module-level functions (callers name the module)"
                ),
            ));
        }
    }
}

/// True if `name` has inherent impls, no trait impl, and nothing in them takes `self` or
/// builds a `Self` (a value would).
fn is_a_namespace(items: &[Item], name: &str) -> bool {
    let mut inherent = false;
    for item in items {
        let Item::Impl(implementation) = item else {
            continue;
        };
        if !super::is_impl_for(implementation, name) {
            continue;
        }
        if implementation.trait_.is_some() {
            return false;
        }
        inherent = true;
        for member in &implementation.items {
            if let ImplItem::Fn(function) = member
                && (function.sig.receiver().is_some()
                    || returns_the_type(&function.sig.output, name))
            {
                return false;
            }
        }
    }
    inherent
}

fn returns_the_type(output: &ReturnType, name: &str) -> bool {
    let ReturnType::Type(_, returned) = output else {
        return false;
    };
    let mut finder = IdentFinder {
        wanted: &[name, "Self"],
        found: false,
    };
    finder.visit_type(returned);
    finder.found
}

struct IdentFinder<'a> {
    wanted: &'a [&'a str],
    found: bool,
}

impl<'ast> Visit<'ast> for IdentFinder<'_> {
    fn visit_ident(&mut self, ident: &'ast Ident) {
        self.found |= self.wanted.iter().any(|wanted| ident == wanted);
    }
}

fn main_type(
    file: &SourceFile,
    layer: &str,
    sublayer: &str,
    stem: &str,
    found: &mut Vec<(usize, String)>,
) {
    let expected = camel_case(stem);
    let declared = declares(&file.syntax.items, &expected);
    let use_case_sublayer =
        layer == APPLICATION && [HANDLERS, COMMANDS, QUERIES].contains(&sublayer);
    if layer == APPLICATION && sublayer == HANDLERS && !stem.ends_with("_handler") {
        found.push((
            1,
            format!(
                "`{stem}.rs` sits in application/handlers; a handler's file is `<action>_<name>_handler.rs`"
            ),
        ));
        return;
    }
    if declared {
        return;
    }
    if use_case_sublayer {
        found.push((
            1,
            format!("`{stem}.rs` in {layer}/{sublayer} must define `{expected}`"),
        ));
        return;
    }
    let free_functions = file.syntax.items.iter().any(|item| {
        matches!(
            item,
            Item::Fn(_) | Item::Const(_) | Item::Static(_) | Item::Macro(_)
        )
    });
    if !free_functions {
        found.push((
            1,
            format!(
                "`{stem}.rs` defines no `{expected}`; a file holds one main type named after it, or the free functions of one concept"
            ),
        ));
    }
}

/// True if a top-level item (or a top-level macro invocation, e.g. `command_error!(X, ..)`)
/// declares `name`.
fn declares(items: &[Item], name: &str) -> bool {
    items.iter().any(|item| match item {
        Item::Struct(i) => i.ident == name,
        Item::Enum(i) => i.ident == name,
        Item::Trait(i) => i.ident == name,
        Item::Type(i) => i.ident == name,
        Item::Union(i) => i.ident == name,
        Item::Macro(i) => mentions(i.mac.tokens.clone(), &|ident| ident == name),
        _ => false,
    })
}

fn mentions(tokens: TokenStream, wanted: &dyn Fn(&str) -> bool) -> bool {
    tokens.into_iter().any(|tree| match tree {
        TokenTree::Ident(ident) => wanted(&ident.to_string()),
        TokenTree::Group(group) => mentions(group.stream(), wanted),
        TokenTree::Punct(_) | TokenTree::Literal(_) => false,
    })
}

/// `*Command` / `*Query` payloads in their application sublayers, `*Handler` types in
/// `application/handlers`. The domain may name its own concepts freely (a language server's
/// command line is a `LanguageServerCommand`).
fn use_case_types(
    file: &SourceFile,
    layer: &str,
    sublayer: &str,
    found: &mut Vec<(usize, String)>,
) {
    if ![APPLICATION, PRESENTATION, INFRASTRUCTURE].contains(&layer) {
        return;
    }
    for item in &file.syntax.items {
        let ident = match item {
            Item::Struct(i) => &i.ident,
            Item::Enum(i) => &i.ident,
            _ => continue,
        };
        let name = ident.to_string();
        let home = [
            ("Command", COMMANDS),
            ("Query", QUERIES),
            ("Handler", HANDLERS),
        ]
        .into_iter()
        .find(|(suffix, _)| name.ends_with(suffix) && name != *suffix);
        let Some((suffix, home)) = home else {
            continue;
        };
        if layer != APPLICATION || sublayer != home {
            found.push((
                ident.span().start().line,
                format!("`{name}` is a `*{suffix}`; it belongs in application/{home}"),
            ));
        }
    }
}

/// `rename_session_handler` → `RenameSessionHandler`.
fn camel_case(stem: &str) -> String {
    stem.split('_')
        .map(|word| {
            let mut chars = word.chars();
            chars.next().map_or_else(String::new, |first| {
                first.to_uppercase().chain(chars).collect()
            })
        })
        .collect()
}
