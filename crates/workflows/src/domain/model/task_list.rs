use std::borrow::Cow;

use crate::domain::model::task::Task;
use crate::domain::model::task_syntax::TaskSyntax;
use crate::domain::services::text_clipper::clip;
use crate::domain::types::artifact_limits::{MAX_TASK_TEXT_CHARS, MAX_TASKS_PER_FILE};
use crate::domain::types::task_state::TaskState;

/// The tasks of a Markdown document: every checkbox list item whose marker the profile knows
/// (`- [ ]`, `- [>]`, `- [x]`, `- [!]` by default), at any nesting depth, outside fenced code
/// blocks and, when the syntax names a section, only under that heading. All of them count, but
/// only the first `MAX_TASKS_PER_FILE` are kept, with at most `MAX_TASK_TEXT_CHARS` of text each.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct TaskList {
    tasks: Vec<Task>,
    total: usize,
    done: usize,
    blocked: usize,
    current: Option<Task>,
    is_cut: bool,
}

impl TaskList {
    pub fn parse(markdown: &str, syntax: &TaskSyntax) -> Self {
        let mut list = Self::default();
        let mut fence: Option<Fence> = None;
        // Without a section the whole document counts; with one, only what is under it.
        let mut in_section = syntax.section().is_none();
        let mut section_level = 0;
        // Indentation of the task items that enclose the current line.
        let mut open_items: Vec<usize> = Vec::new();

        for (index, raw_line) in markdown.lines().enumerate() {
            let line = raw_line.strip_suffix('\r').unwrap_or(raw_line);
            let trimmed = line.trim_start();
            if let Some(open) = &fence {
                if open.is_closed_by(trimmed) {
                    fence = None;
                }
                continue;
            }
            if let Some(opened) = Fence::opened_by(trimmed) {
                fence = Some(opened);
                continue;
            }
            if let (Some(section), Some((level, title))) = (syntax.section(), heading(trimmed)) {
                if title.eq_ignore_ascii_case(section) {
                    in_section = true;
                    section_level = level;
                    open_items.clear();
                } else if in_section && level <= section_level {
                    in_section = false;
                }
                continue;
            }
            if !in_section {
                continue;
            }
            let Some((indent, rest)) = list_item(line) else {
                continue;
            };
            let Some((state, text)) = syntax.split_marker(rest) else {
                continue;
            };
            while open_items.last().is_some_and(|&open| open >= indent) {
                open_items.pop();
            }
            list.add(text, state, open_items.len(), index + 1);
            open_items.push(indent);
        }
        list
    }

    /// Counts a task and keeps it while there is room (the current one always).
    fn add(&mut self, text: &str, state: TaskState, depth: usize, line: usize) {
        self.total += 1;
        self.done += usize::from(state == TaskState::Done);
        self.blocked += usize::from(state == TaskState::Blocked);
        let has_room = self.tasks.len() < MAX_TASKS_PER_FILE;
        let is_current = state == TaskState::InProgress && self.current.is_none();
        if !has_room {
            self.is_cut = true;
            if !is_current {
                return;
            }
        }
        let kept = clip(text, MAX_TASK_TEXT_CHARS);
        self.is_cut |= matches!(kept, Cow::Owned(_));
        let task = Task::new(kept, state, depth, line);
        if is_current {
            self.current = Some(task.clone());
        }
        if has_room {
            self.tasks.push(task);
        }
    }

    /// The tasks kept, in the document's order.
    pub fn tasks(&self) -> &[Task] {
        &self.tasks
    }

    /// Every task of the document, kept or not.
    pub fn total(&self) -> usize {
        self.total
    }

    pub fn done(&self) -> usize {
        self.done
    }

    pub fn blocked(&self) -> usize {
        self.blocked
    }

    /// The task being worked on: the first one marked in progress.
    pub fn current(&self) -> Option<&Task> {
        self.current.as_ref()
    }

    /// Every task is done (and there is at least one).
    pub fn is_complete(&self) -> bool {
        self.total > 0 && self.done == self.total
    }

    /// Whether tasks were left out, or a text shortened.
    pub fn is_cut(&self) -> bool {
        self.is_cut
    }
}

/// An open fenced code block: its fence character and how many of them opened it.
struct Fence {
    char: char,
    len: usize,
}

impl Fence {
    /// A line (leading whitespace removed) that opens a fence: three or more backticks or tildes.
    fn opened_by(trimmed: &str) -> Option<Self> {
        let char = trimmed.chars().next().filter(|c| matches!(c, '`' | '~'))?;
        let len = trimmed.chars().take_while(|&c| c == char).count();
        (len >= 3).then_some(Self { char, len })
    }

    /// A closing fence: the same character, at least as many, nothing else after them.
    fn is_closed_by(&self, trimmed: &str) -> bool {
        let len = trimmed.chars().take_while(|&c| c == self.char).count();
        len >= self.len && trimmed[len * self.char.len_utf8()..].trim().is_empty()
    }
}

/// An ATX heading (`## Title`): its level and title.
fn heading(trimmed: &str) -> Option<(usize, &str)> {
    let level = trimmed.chars().take_while(|&c| c == '#').count();
    if !(1..=6).contains(&level) {
        return None;
    }
    let rest = &trimmed[level..];
    if !rest.is_empty() && !rest.starts_with(char::is_whitespace) {
        return None;
    }
    Some((level, rest.trim().trim_end_matches('#').trim()))
}

/// A list item: its indentation (a tab counts as four columns) and the text after its bullet
/// (`-`, `*`, `+`, `1.` or `1)` followed by whitespace).
fn list_item(line: &str) -> Option<(usize, &str)> {
    let mut indent = 0;
    for c in line.chars() {
        match c {
            ' ' => indent += 1,
            '\t' => indent += 4 - indent % 4,
            _ => break,
        }
    }
    let item = line.trim_start();
    let after_bullet = if let Some(rest) = item.strip_prefix(['-', '*', '+']) {
        rest
    } else {
        let digits = item.chars().take_while(char::is_ascii_digit).count();
        if digits == 0 || digits > 9 {
            return None;
        }
        item[digits..].strip_prefix(['.', ')'])?
    };
    if !after_bullet.starts_with(char::is_whitespace) {
        return None;
    }
    Some((indent, after_bullet.trim_start()))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parse(markdown: &str) -> TaskList {
        TaskList::parse(markdown, &TaskSyntax::default())
    }

    fn states(list: &TaskList) -> Vec<(TaskState, &str, usize)> {
        list.tasks()
            .iter()
            .map(|task| (task.state(), task.text(), task.depth()))
            .collect()
    }

    #[test]
    fn reads_each_default_marker() {
        let list = parse("- [ ] one\n- [>] two\n- [x] three\n- [!] four\n");
        assert_eq!(
            states(&list),
            vec![
                (TaskState::Pending, "one", 0),
                (TaskState::InProgress, "two", 0),
                (TaskState::Done, "three", 0),
                (TaskState::Blocked, "four", 0),
            ]
        );
        assert_eq!(list.total(), 4);
        assert_eq!(list.done(), 1);
        assert_eq!(list.blocked(), 1);
    }

    #[test]
    fn the_current_task_is_the_first_in_progress() {
        let list = parse("- [x] a\n- [>] b\n- [>] c\n");
        assert_eq!(list.current().map(Task::text), Some("b"));
        assert_eq!(parse("- [ ] a\n").current(), None);
    }

    #[test]
    fn is_complete_only_when_every_task_is_done() {
        assert!(parse("- [x] a\n- [x] b\n").is_complete());
        assert!(!parse("- [x] a\n- [ ] b\n").is_complete());
        assert!(!parse("no tasks here\n").is_complete());
    }

    #[test]
    fn counts_every_task_and_keeps_the_first_ones() {
        let max = MAX_TASKS_PER_FILE;
        let full = parse(&"- [x] t\n".repeat(max));
        assert_eq!((full.tasks().len(), full.total()), (max, max));
        assert!(full.is_complete() && !full.is_cut());

        let text = format!("{}- [!] b\n- [>] late\n- [ ] z\n", "- [x] t\n".repeat(max));
        let over = parse(&text);
        assert_eq!(over.tasks().len(), max);
        assert_eq!(
            (over.total(), over.done(), over.blocked()),
            (max + 3, max, 1)
        );
        assert_eq!(over.current().map(Task::text), Some("late"));
        assert!(over.is_cut() && !over.is_complete());
    }

    #[test]
    fn keeps_the_beginning_of_a_long_text() {
        let max = MAX_TASK_TEXT_CHARS;
        let fits = parse(&format!("- [ ] {}\n", "é".repeat(max)));
        assert!(!fits.is_cut());
        assert_eq!(fits.tasks()[0].text().chars().count(), max);

        let long = parse(&format!("- [>] {}\n", "é".repeat(max + 1)));
        assert!(long.is_cut());
        let text = long.tasks()[0].text();
        assert_eq!(text.chars().count(), max);
        assert!(text.ends_with('…'));
        assert_eq!(long.current(), long.tasks().first());
    }

    #[test]
    fn accepts_other_bullets_and_ordered_items() {
        let list = parse("* [x] star\n+ [ ] plus\n1. [>] dot\n2) [!] paren\n");
        assert_eq!(
            states(&list),
            vec![
                (TaskState::Done, "star", 0),
                (TaskState::Pending, "plus", 0),
                (TaskState::InProgress, "dot", 0),
                (TaskState::Blocked, "paren", 0),
            ]
        );
    }

    #[test]
    fn records_the_one_based_line_of_each_task() {
        let list = parse("# Plan\n\n- [ ] first\ntext\n- [x] second\n");
        let lines: Vec<_> = list.tasks().iter().map(Task::line).collect();
        assert_eq!(lines, vec![3, 5]);
    }

    #[test]
    fn nested_tasks_get_their_depth() {
        let markdown = "\
- [ ] parent
  - [x] child
    - [>] grandchild
  - [ ] second child
- [ ] next parent
\t- [x] tab child
";
        let list = parse(markdown);
        let depths: Vec<_> = list.tasks().iter().map(Task::depth).collect();
        assert_eq!(depths, vec![0, 1, 2, 1, 0, 1]);
    }

    #[test]
    fn a_task_under_a_plain_bullet_is_still_found() {
        let list = parse("- Scope:\n  - [x] nested under a plain item\n");
        assert_eq!(list.total(), 1);
        assert_eq!(list.done(), 1);
    }

    #[test]
    fn ignores_fenced_code_blocks() {
        let markdown = "\
- [ ] real
```markdown
- [x] inside a backtick fence
```
~~~
- [x] inside a tilde fence
```
- [x] still inside: a backtick line does not close a tilde fence
~~~
- [>] real again
";
        let list = parse(markdown);
        assert_eq!(
            states(&list),
            vec![
                (TaskState::Pending, "real", 0),
                (TaskState::InProgress, "real again", 0)
            ]
        );
    }

    #[test]
    fn a_longer_fence_closes_only_with_at_least_as_many_ticks() {
        let markdown = "````\n```\n- [x] inside\n```\n````\n- [ ] outside\n";
        let list = parse(markdown);
        assert_eq!(states(&list), vec![(TaskState::Pending, "outside", 0)]);
    }

    #[test]
    fn ignores_unknown_markers_and_non_list_lines() {
        let list = parse(
            "- [-] cancelled\n[ ] not a list item\n-[ ] no space\n- [ ]no space after\n- plain\n",
        );
        assert_eq!(list.total(), 0);
    }

    #[test]
    fn a_marker_alone_is_a_task_with_empty_text() {
        let list = parse("- [ ]\n");
        assert_eq!(states(&list), vec![(TaskState::Pending, "", 0)]);
    }

    #[test]
    fn uses_the_markers_the_profile_configures() {
        let syntax = TaskSyntax::new("( )", "(~)", "(v)", "(!)", None).expect("valid syntax");
        let list = TaskList::parse(
            "- (v) done\n- ( ) todo\n- [x] not ours\n- (~) doing\n",
            &syntax,
        );
        assert_eq!(list.total(), 3);
        assert_eq!(list.done(), 1);
        assert_eq!(list.current().map(Task::text), Some("doing"));
    }

    #[test]
    fn a_section_limits_the_tasks_to_that_heading() {
        let markdown = "\
# M7

## Acceptance
- [ ] criterion

## Tasks
- [x] T1
  - [ ] sub
### Notes on T1
- [>] still under Tasks (deeper heading)

## Later
- [ ] after the section
";
        let syntax =
            TaskSyntax::new("[ ]", "[>]", "[x]", "[!]", Some("tasks".to_owned())).expect("valid");
        let list = TaskList::parse(markdown, &syntax);
        let texts: Vec<_> = list.tasks().iter().map(Task::text).collect();
        assert_eq!(
            texts,
            vec!["T1", "sub", "still under Tasks (deeper heading)"]
        );
    }

    #[test]
    fn a_heading_inside_a_fence_does_not_start_or_end_the_section() {
        let markdown = "## Tasks\n```\n## Other\n```\n- [ ] kept\n";
        let syntax =
            TaskSyntax::new("[ ]", "[>]", "[x]", "[!]", Some("Tasks".to_owned())).expect("valid");
        assert_eq!(TaskList::parse(markdown, &syntax).total(), 1);
    }

    #[test]
    fn handles_crlf_line_endings() {
        let list = parse("- [x] one\r\n- [ ] two\r\n");
        let texts: Vec<_> = list.tasks().iter().map(Task::text).collect();
        assert_eq!(texts, vec!["one", "two"]);
    }
}
