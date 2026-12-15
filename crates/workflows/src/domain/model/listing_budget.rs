use crate::domain::model::task::Task;
use crate::domain::types::artifact_limits::{
    MAX_ENTRIES, MAX_FILES, MAX_PATH_BYTES, MAX_READ_BYTES, MAX_TASK_TEXT_BYTES, MAX_TASKS,
};

/// What one answer may still look at, read and keep, shared by every artifact (and working tree)
/// in it: a repository can repeat a file or a folder as often as it likes, so a limit per file or
/// per artifact is not enough. It remembers when something was left out, for the answer to say so.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ListingBudget {
    entries: usize,
    files: usize,
    path_bytes: usize,
    read_bytes: u64,
    tasks: usize,
    task_text_bytes: usize,
    is_cut: bool,
}

impl Default for ListingBudget {
    /// Nothing spent yet (`artifact_limits`).
    fn default() -> Self {
        Self {
            entries: MAX_ENTRIES,
            files: MAX_FILES,
            path_bytes: MAX_PATH_BYTES,
            read_bytes: MAX_READ_BYTES,
            tasks: MAX_TASKS,
            task_text_bytes: MAX_TASK_TEXT_BYTES,
            is_cut: false,
        }
    }
}

impl ListingBudget {
    /// One more folder entry is looked at; `false` when it must not be.
    pub fn visit(&mut self) -> bool {
        let fits = self.entries > 0;
        self.entries = self.entries.saturating_sub(1);
        self.leaves_out_unless(fits)
    }

    /// Whether another file can be kept.
    pub(crate) fn has_room_for_files(&mut self) -> bool {
        let fits = self.files > 0 && self.path_bytes > 0;
        self.leaves_out_unless(fits)
    }

    /// The file at `path` is kept in the answer; `false` when it does not fit.
    pub(crate) fn keep_file(&mut self, path: &str) -> bool {
        let fits = self.files > 0 && self.path_bytes >= path.len();
        if fits {
            self.files -= 1;
            self.path_bytes -= path.len();
        }
        self.leaves_out_unless(fits)
    }

    /// Whether another file can be read.
    pub(crate) fn may_read(&mut self) -> bool {
        let fits = self.read_bytes > 0;
        self.leaves_out_unless(fits)
    }

    /// `bytes` of a file were read.
    pub(crate) fn spend_read(&mut self, bytes: u64) {
        self.read_bytes = self.read_bytes.saturating_sub(bytes);
    }

    /// How many of `tasks`, from the first, are kept in the answer.
    pub(crate) fn keep_tasks(&mut self, tasks: &[Task]) -> usize {
        for (kept, task) in tasks.iter().enumerate() {
            if self.tasks == 0 || self.task_text_bytes < task.text().len() {
                self.leave_out();
                return kept;
            }
            self.tasks -= 1;
            self.task_text_bytes -= task.text().len();
        }
        tasks.len()
    }

    /// Something was left out of the answer.
    pub fn leave_out(&mut self) {
        self.is_cut = true;
    }

    /// Whether something was left out of the answer.
    pub fn is_cut(&self) -> bool {
        self.is_cut
    }

    fn leaves_out_unless(&mut self, fits: bool) -> bool {
        self.is_cut |= !fits;
        fits
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::types::artifact_limits::MAX_FILE_BYTES;
    use crate::domain::types::task_state::TaskState;

    fn task(text: &str) -> Task {
        Task::new(text, TaskState::Pending, 0, 1)
    }

    #[test]
    fn entries_run_out() {
        let mut budget = ListingBudget::default();
        assert!((0..MAX_ENTRIES).all(|_| budget.visit()));
        assert!(!budget.is_cut(), "spending all of it leaves nothing out");
        assert!(!budget.visit());
        assert!(budget.is_cut());
    }

    #[test]
    fn files_run_out_by_number_and_by_path_bytes() {
        let mut budget = ListingBudget::default();
        assert!((0..MAX_FILES).all(|_| budget.keep_file("a.md")));
        assert!(!budget.is_cut());
        assert!(!budget.keep_file("a.md"));
        assert!(!budget.has_room_for_files());
        assert!(budget.is_cut());

        let mut budget = ListingBudget::default();
        let long = "x".repeat(MAX_PATH_BYTES / 2);
        assert!(budget.keep_file(&long) && budget.keep_file(&long));
        assert!(!budget.keep_file("a.md"));
        assert!(budget.is_cut());
    }

    #[test]
    fn reads_run_out() {
        let mut budget = ListingBudget::default();
        budget.spend_read(MAX_READ_BYTES - 1);
        assert!(budget.may_read());
        budget.spend_read(MAX_FILE_BYTES);
        assert!(!budget.is_cut());
        assert!(!budget.may_read());
        assert!(budget.is_cut());
    }

    #[test]
    fn tasks_run_out_by_number_and_by_text() {
        let mut budget = ListingBudget::default();
        let many = vec![task("t"); MAX_TASKS - 1];
        assert_eq!(budget.keep_tasks(&many), many.len());
        assert!(!budget.is_cut());
        assert_eq!(budget.keep_tasks(&[task("a"), task("b")]), 1);
        assert!(budget.is_cut());

        let mut budget = ListingBudget::default();
        let half = "x".repeat(MAX_TASK_TEXT_BYTES / 2);
        let long = [task(&half), task(&half), task("y")];
        assert_eq!(budget.keep_tasks(&long), 2);
        assert!(budget.is_cut());
    }
}
