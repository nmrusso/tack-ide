use std::path::PathBuf;

/// A folder to follow and the entries directly in it that matter (each followed with
/// everything under it). The folder may not exist yet.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WatchTarget {
    pub dir: PathBuf,
    pub entries: Vec<String>,
}

impl WatchTarget {
    pub fn new(dir: impl Into<PathBuf>, entries: &[&str]) -> Self {
        Self {
            dir: dir.into(),
            entries: entries.iter().map(|entry| (*entry).to_owned()).collect(),
        }
    }

    /// Whether a change at `relative` (to `dir`, `/`-separated) concerns one of the entries.
    pub fn covers(&self, relative: &str) -> bool {
        let first = relative.split('/').next().unwrap_or_default();
        self.entries.iter().any(|entry| entry == first)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn covers_its_entries_and_what_is_under_them_only() {
        let target = WatchTarget::new("/home/u/.claude", &["skills", "settings.json"]);
        assert!(target.covers("skills"));
        assert!(target.covers("skills/review/SKILL.md"));
        assert!(target.covers("settings.json"));
        assert!(!target.covers("history.jsonl"));
        assert!(!target.covers("skills-old/a.md"));
    }
}
