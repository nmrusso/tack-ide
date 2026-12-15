use std::fmt;

use crate::violation::Violation;

/// The result of running the gate on a tree.
#[derive(Debug, Clone)]
pub struct Report {
    files_scanned: usize,
    violations: Vec<Violation>,
}

impl Report {
    pub(crate) fn new(files_scanned: usize, mut violations: Vec<Violation>) -> Self {
        violations.sort();
        violations.dedup();
        Self {
            files_scanned,
            violations,
        }
    }

    pub fn files_scanned(&self) -> usize {
        self.files_scanned
    }

    /// Sorted by file, line and rule.
    pub fn violations(&self) -> &[Violation] {
        &self.violations
    }

    pub fn is_clean(&self) -> bool {
        self.violations.is_empty()
    }
}

impl fmt::Display for Report {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.is_clean() {
            return write!(
                formatter,
                "no architecture violations in {} files",
                self.files_scanned
            );
        }
        writeln!(
            formatter,
            "{} architecture violation(s) in {} files:",
            self.violations.len(),
            self.files_scanned
        )?;
        for violation in &self.violations {
            writeln!(formatter, "  {violation}")?;
        }
        Ok(())
    }
}
