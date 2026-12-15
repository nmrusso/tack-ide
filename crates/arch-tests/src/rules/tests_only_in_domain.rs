use syn::punctuated::Punctuated;
use syn::visit::{self, Visit};
use syn::{Attribute, Meta, Token};

use crate::crate_kind::CrateKind;
use crate::layout::DOMAIN;
use crate::source_file::SourceFile;
use crate::source_index::SourceIndex;
use crate::violation::Violation;

pub(crate) const NAME: &str = "tests-only-in-domain";

/// Inline tests (`#[cfg(test)]`, `#[test]`, `#[tokio::test]`) live only in a module's `domain`
/// (inline or in a sibling `<file>/tests.rs`); every other layer is tested from
/// `crates/<module>/tests/`. A `cfg` that does not require `test`
/// (`#[cfg(any(test, feature = "test-support"))]`, which compiles doubles for other crates'
/// tests) is not an inline test.
pub(crate) fn check(file: &SourceFile, _index: &SourceIndex) -> Vec<Violation> {
    if file.kind != CrateKind::Module || file.layer() == Some(DOMAIN) {
        return Vec::new();
    }
    let mut finder = TestAttributes::default();
    finder.visit_file(&file.syntax);
    finder
        .found
        .into_iter()
        .map(|(line, what)| {
            let detail = format!(
                "{what}: inline tests are only allowed in the domain; move them to `tests/` (mirroring the layer)"
            );
            Violation::new(NAME, &file.display_path, line, detail)
        })
        .collect()
}

#[derive(Default)]
struct TestAttributes {
    found: Vec<(usize, String)>,
}

impl<'ast> Visit<'ast> for TestAttributes {
    fn visit_attribute(&mut self, attribute: &'ast Attribute) {
        if let Some(what) = test_only(attribute) {
            self.found
                .push((attribute.pound_token.span.start().line, what));
        }
        visit::visit_attribute(self, attribute);
    }
}

/// What makes `attribute` test-only, if it is: a test function attribute or a `cfg` that
/// requires `test`.
fn test_only(attribute: &Attribute) -> Option<String> {
    let path = attribute.path();
    if path.is_ident("cfg") {
        let predicate = attribute.parse_args::<Meta>().ok()?;
        return requires_test(&predicate).then(|| "`#[cfg(..)]` requiring `test`".to_owned());
    }
    let last = path.segments.last()?;
    (last.ident == "test").then(|| {
        let written: Vec<String> = path.segments.iter().map(|s| s.ident.to_string()).collect();
        format!("`#[{}]`", written.join("::"))
    })
}

/// True if the `cfg` predicate only holds when compiling tests.
fn requires_test(predicate: &Meta) -> bool {
    match predicate {
        Meta::Path(path) => path.is_ident("test"),
        Meta::List(list) => {
            let Ok(nested) = list.parse_args_with(Punctuated::<Meta, Token![,]>::parse_terminated)
            else {
                return false;
            };
            if list.path.is_ident("all") {
                nested.iter().any(requires_test)
            } else if list.path.is_ident("any") {
                !nested.is_empty() && nested.iter().all(requires_test)
            } else {
                false
            }
        }
        Meta::NameValue(_) => false,
    }
}
