/// One entry of `git ls-tree -z --long`: `<mode> <type> <object> <size>\t<path>`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct LsTreeEntry {
    /// `blob`, `tree` or `commit` (a submodule).
    pub(crate) kind: String,
    pub(crate) object: String,
    /// Bytes, for blobs.
    pub(crate) size: Option<u64>,
    pub(crate) path: String,
}

impl LsTreeEntry {
    /// Every entry of the output (malformed ones skipped).
    pub(crate) fn parse_all(output: &[u8]) -> Vec<Self> {
        output
            .split(|byte| *byte == 0)
            .filter_map(|record| Self::parse(&String::from_utf8_lossy(record)))
            .collect()
    }

    fn parse(record: &str) -> Option<Self> {
        let (meta, path) = record.split_once('\t')?;
        let mut parts = meta.split_whitespace();
        let _mode = parts.next()?;
        let kind = parts.next()?.to_owned();
        let object = parts.next()?.to_owned();
        let size = parts.next().and_then(|size| size.parse().ok());
        Some(Self {
            kind,
            object,
            size,
            path: path.to_owned(),
        })
    }

    pub(crate) fn is_blob(&self) -> bool {
        self.kind == "blob"
    }

    pub(crate) fn is_submodule(&self) -> bool {
        self.kind == "commit"
    }
}
