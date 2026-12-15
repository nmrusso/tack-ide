/// Which entries a listing or a search includes. By default hidden entries (dot-files) and
/// entries matched by the ignore rules (`.gitignore`, `.ignore`, `.git/info/exclude`) are left out.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct ListingOptions {
    pub show_hidden: bool,
    pub show_ignored: bool,
}
