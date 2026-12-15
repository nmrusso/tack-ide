/// Where a path written in a source file points to, after resolving `crate`/`self`/`super`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Target {
    /// Inside the same crate, as segments from the crate root (`["infrastructure", "x"]`).
    Local(Vec<String>),
    /// Another crate, as written (`["sqlx", "SqlitePool"]`).
    External(Vec<String>),
}

/// One path used by a file: a flattened `use` or a path written in code.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct PathRef {
    pub(crate) target: Target,
    /// The path as written, e.g. `super::super::application::X`.
    pub(crate) written: String,
    pub(crate) line: usize,
    /// True for a `pub use` at the top level of the file.
    pub(crate) reexported: bool,
}

impl PathRef {
    /// True if the path is crate-local and reaches into `prefix` (directly or through a glob).
    pub(crate) fn local_touches(&self, prefix: &[&str]) -> bool {
        matches!(&self.target, Target::Local(segments) if touches(segments, prefix))
    }

    /// True if the path is external and reaches into `prefix` (directly or through a glob).
    pub(crate) fn external_touches(&self, prefix: &[&str]) -> bool {
        matches!(&self.target, Target::External(segments) if touches(segments, prefix))
    }

    /// True if the path is crate-local and lies inside `prefix` (no glob widening).
    pub(crate) fn local_within<S: AsRef<str>>(&self, prefix: &[S]) -> bool {
        matches!(&self.target, Target::Local(segments)
            if segments.len() >= prefix.len()
                && segments.iter().zip(prefix).all(|(s, p)| s == p.as_ref()))
    }
}

/// `a::b::c` touches `a::b`; so does the glob `a::*` (it imports everything in `a`).
fn touches(segments: &[String], prefix: &[&str]) -> bool {
    let starts_with = |path: &[String]| path.iter().zip(prefix).all(|(s, p)| s == p);
    if segments.len() >= prefix.len() && starts_with(segments) {
        return true;
    }
    match segments.split_last() {
        Some((last, head)) => last == "*" && head.len() < prefix.len() && starts_with(head),
        None => false,
    }
}
