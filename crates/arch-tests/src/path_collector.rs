use std::collections::HashSet;

use syn::visit::{self, Visit};
use syn::{Item, ItemExternCrate, ItemMod, ItemUse, Path, UseTree, Visibility};

use crate::path_ref::{PathRef, Target};

/// Collects and resolves every path a file uses (see the crate docs for what is covered).
pub(crate) struct PathCollector<'a> {
    file_module: &'a [String],
    scopes: Vec<Scope>,
    paths: Vec<PathRef>,
}

/// A module being visited: the file itself or an inline `mod name { .. }` inside it.
struct Scope {
    name: Option<String>,
    /// Modules declared in this scope (`mod x;` or `mod x { .. }`), reachable by bare name.
    children: HashSet<String>,
}

impl<'a> PathCollector<'a> {
    pub(crate) fn collect(file: &syn::File, file_module: &'a [String]) -> Vec<PathRef> {
        let mut collector = Self {
            file_module,
            scopes: vec![Scope {
                name: None,
                children: declared_modules(&file.items),
            }],
            paths: Vec::new(),
        };
        collector.visit_file(file);
        collector.paths
    }

    fn current_module(&self) -> Vec<String> {
        let mut module = self.file_module.to_vec();
        module.extend(self.scopes.iter().filter_map(|scope| scope.name.clone()));
        module
    }

    fn is_top_level(&self) -> bool {
        self.scopes.len() == 1
    }

    fn resolve(&self, segments: &[String], leading_colon: bool) -> Option<Target> {
        let (first, rest) = segments.split_first()?;
        if leading_colon {
            return Some(Target::External(segments.to_vec()));
        }
        let local = |mut base: Vec<String>, tail: &[String]| {
            base.extend_from_slice(tail);
            Some(Target::Local(base))
        };
        match first.as_str() {
            "crate" => local(Vec::new(), rest),
            "self" => local(self.current_module(), rest),
            "super" => {
                let mut base = self.current_module();
                let mut tail = segments;
                while let Some((head, remaining)) = tail.split_first() {
                    if head != "super" {
                        break;
                    }
                    base.pop();
                    tail = remaining;
                }
                local(base, tail)
            }
            "Self" => None,
            name if self
                .scopes
                .last()
                .is_some_and(|s| s.children.contains(name)) =>
            {
                local(self.current_module(), segments)
            }
            _ => Some(Target::External(segments.to_vec())),
        }
    }

    fn record(
        &mut self,
        segments: Vec<String>,
        leading_colon: bool,
        line: usize,
        reexported: bool,
    ) {
        let Some(target) = self.resolve(&segments, leading_colon) else {
            return;
        };
        let written = format!(
            "{}{}",
            if leading_colon { "::" } else { "" },
            segments.join("::")
        );
        self.paths.push(PathRef {
            target,
            written,
            line,
            reexported,
        });
    }
}

impl<'ast> Visit<'ast> for PathCollector<'_> {
    fn visit_item_use(&mut self, item: &'ast ItemUse) {
        let line = item.use_token.span.start().line;
        let reexported = self.is_top_level() && matches!(item.vis, Visibility::Public(_));
        let mut flattened = Vec::new();
        flatten(&item.tree, &mut Vec::new(), &mut flattened);
        for segments in flattened {
            self.record(segments, item.leading_colon.is_some(), line, reexported);
        }
    }

    fn visit_item_extern_crate(&mut self, item: &'ast ItemExternCrate) {
        let line = item.extern_token.span.start().line;
        self.record(vec![item.ident.to_string()], true, line, false);
    }

    fn visit_item_mod(&mut self, item: &'ast ItemMod) {
        for attribute in &item.attrs {
            self.visit_attribute(attribute);
        }
        let Some((_, items)) = &item.content else {
            return;
        };
        self.scopes.push(Scope {
            name: Some(item.ident.to_string()),
            children: declared_modules(items),
        });
        for inner in items {
            self.visit_item(inner);
        }
        self.scopes.pop();
    }

    fn visit_path(&mut self, path: &'ast Path) {
        if path.segments.len() >= 2 {
            let segments = path.segments.iter().map(|s| s.ident.to_string()).collect();
            let line = path.segments[0].ident.span().start().line;
            self.record(segments, path.leading_colon.is_some(), line, false);
        }
        visit::visit_path(self, path);
    }
}

fn declared_modules(items: &[Item]) -> HashSet<String> {
    items
        .iter()
        .filter_map(|item| match item {
            Item::Mod(module) => Some(module.ident.to_string()),
            _ => None,
        })
        .collect()
}

/// `use a::{b, c::d as e, f::*}` → `a::b`, `a::c::d`, `a::f::*` (`self` in a group is dropped).
fn flatten(tree: &UseTree, prefix: &mut Vec<String>, out: &mut Vec<Vec<String>>) {
    let leaf = |prefix: &[String], name: String| {
        let mut path = prefix.to_vec();
        if name != "self" || path.is_empty() {
            path.push(name);
        }
        path
    };
    match tree {
        UseTree::Path(branch) => {
            prefix.push(branch.ident.to_string());
            flatten(&branch.tree, prefix, out);
            prefix.pop();
        }
        UseTree::Name(name) => out.push(leaf(prefix, name.ident.to_string())),
        UseTree::Rename(rename) => out.push(leaf(prefix, rename.ident.to_string())),
        UseTree::Glob(_) => out.push(leaf(prefix, "*".to_owned())),
        UseTree::Group(group) => {
            for item in &group.items {
                flatten(item, prefix, out);
            }
        }
    }
}
