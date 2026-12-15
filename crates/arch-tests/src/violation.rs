use std::fmt;

/// One broken rule: which rule, in which file and line, and why.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct Violation {
    file: String,
    line: usize,
    rule: &'static str,
    detail: String,
}

impl Violation {
    pub(crate) fn new(rule: &'static str, file: &str, line: usize, detail: String) -> Self {
        Self {
            file: file.to_owned(),
            line,
            rule,
            detail,
        }
    }

    pub fn rule(&self) -> &'static str {
        self.rule
    }

    /// The offending file, relative to the scanned root, with `/` separators.
    pub fn file(&self) -> &str {
        &self.file
    }

    pub fn line(&self) -> usize {
        self.line
    }

    pub fn detail(&self) -> &str {
        &self.detail
    }
}

impl fmt::Display for Violation {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            formatter,
            "[{}] {}:{}: {}",
            self.rule, self.file, self.line, self.detail
        )
    }
}
