//! Writes the prompt of a request (pure). The agent gets the file, its language, the target
//! (the selection with its lines, or the cursor) with the code around it, the mentioned files,
//! the previous attempt of a follow-up and the instruction, then a strict answer format:
//!
//! - Edit: only the code — what replaces the selection, or what is inserted at the cursor —
//!   between the request's two marker lines; no prose, no fences.
//! - Ask: Markdown.
//!
//! Every piece of code is fenced with more backticks than it contains, so file content never
//! closes its block early. It always says the agent may read and search the project but must
//! never write: the editor applies the answer.

use std::fmt::Write;

use crate::domain::model::assist_request::AssistRequest;
use crate::domain::model::assist_target::AssistTarget;
use crate::domain::types::assist_mode::AssistMode;

pub fn compose(request: &AssistRequest) -> String {
    let mut prompt = String::new();
    let language = request.language.as_deref().unwrap_or("");
    let shown_language = request.language.as_deref().unwrap_or("plain text");
    let task = match (request.mode, &request.target) {
        (AssistMode::Edit, AssistTarget::Selection(_)) => "asks you to change the selected code",
        (AssistMode::Edit, AssistTarget::Cursor { .. }) => {
            "asks you to write code to insert at the cursor"
        }
        (AssistMode::Ask, AssistTarget::Selection(_)) => "asks a question about the selected code",
        (AssistMode::Ask, AssistTarget::Cursor { .. }) => {
            "asks a question about the code at the cursor"
        }
    };
    let _ = writeln!(
        prompt,
        "You are the code assistant of a code editor. The user is editing `{}` ({}) in this project and {}.",
        request.file_path, shown_language, task
    );
    prompt.push('\n');
    prompt.push_str(
        "You may read and search other files of the project to understand the code. Never create, change or delete any file and never run commands: the editor applies your answer itself.\n",
    );

    let (before_label, after_label) = match &request.target {
        AssistTarget::Selection(_) => ("Code before the selection", "Code after the selection"),
        AssistTarget::Cursor { .. } => ("Code before the cursor", "Code after the cursor"),
    };
    if !request.context_before.is_empty() {
        section(&mut prompt, before_label);
        fenced(&mut prompt, language, &request.context_before);
    }
    match &request.target {
        AssistTarget::Selection(selection) => {
            section(
                &mut prompt,
                &format!("Selected code ({})", selection.lines_label()),
            );
            fenced(&mut prompt, language, &selection.text);
        }
        AssistTarget::Cursor { line, column } => {
            section(&mut prompt, "Cursor");
            let _ = writeln!(prompt, "Line {line}, column {column}.");
        }
    }
    if !request.context_after.is_empty() {
        section(&mut prompt, after_label);
        fenced(&mut prompt, language, &request.context_after);
    }
    if !request.mentions.is_empty() {
        section(&mut prompt, "Files the user mentioned");
        for mention in &request.mentions {
            let _ = writeln!(prompt, "### `{}`", mention.path);
            fenced(&mut prompt, "", &mention.content);
        }
    }
    if let Some(follow_up) = &request.follow_up {
        section(&mut prompt, "Previous attempt");
        let _ = writeln!(
            prompt,
            "The user first asked: {}",
            follow_up.previous_instruction
        );
        prompt.push_str("Your answer was:\n");
        fenced(&mut prompt, "", &follow_up.previous_answer);
        prompt.push_str("The instruction below says what to change in it.\n");
    }
    section(&mut prompt, "Instruction");
    prompt.push_str(&request.instruction);
    prompt.push('\n');

    answer_format(&mut prompt, request);
    prompt
}

/// The strict format the answer must follow: marked code for an edit, Markdown for a question.
fn answer_format(prompt: &mut String, request: &AssistRequest) {
    section(prompt, "Answer format");
    match request.mode {
        AssistMode::Edit => {
            let markers = request.markers();
            let what = match request.target {
                AssistTarget::Selection(_) => "the code that replaces the selected code",
                AssistTarget::Cursor { .. } => "the code to insert at the cursor",
            };
            let _ = writeln!(
                prompt,
                "Answer with {what} and nothing else: no explanation and no Markdown fences. Put it between these two marker lines, each on a line of its own:"
            );
            let _ = writeln!(prompt, "{}", markers.begin);
            let _ = writeln!(prompt, "<{what}>");
            let _ = writeln!(prompt, "{}", markers.end);
            match request.target {
                AssistTarget::Selection(_) => prompt.push_str(
                    "Write the whole replacement, not only the lines that change. Keep the indentation and style of the surrounding code.\n",
                ),
                AssistTarget::Cursor { .. } => prompt.push_str(
                    "Keep the indentation and style of the surrounding code.\n",
                ),
            }
        }
        AssistMode::Ask => prompt.push_str(
            "Answer in Markdown, concisely. Put code in fenced blocks with their language.\n",
        ),
    }
}

fn section(prompt: &mut String, title: &str) {
    let _ = write!(prompt, "\n## {title}\n\n");
}

/// `text` in a fenced block whose fence is longer than any backtick run inside it.
fn fenced(prompt: &mut String, language: &str, text: &str) {
    let longest_run = text.split(|c| c != '`').map(str::len).max().unwrap_or(0);
    let fence = "`".repeat(longest_run.max(2) + 1);
    let _ = writeln!(prompt, "{fence}{language}");
    prompt.push_str(text);
    if !text.ends_with('\n') {
        prompt.push('\n');
    }
    let _ = writeln!(prompt, "{fence}");
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use providers::ProviderKind;

    use super::*;
    use crate::domain::model::assist_request::AssistRequestId;
    use crate::domain::model::code_selection::CodeSelection;
    use crate::domain::model::follow_up::FollowUp;
    use crate::domain::model::mentioned_file::MentionedFile;

    fn edit_selection() -> AssistRequest {
        AssistRequest {
            id: AssistRequestId::new(),
            mode: AssistMode::Edit,
            root: PathBuf::from("/work/app"),
            file_path: "src/lib.rs".to_owned(),
            language: Some("rust".to_owned()),
            target: AssistTarget::Selection(CodeSelection {
                start_line: 3,
                end_line: 4,
                text: "    let a = 1;\n    let b = a;\n".to_owned(),
            }),
            context_before: "fn main() {\n".to_owned(),
            context_after: "}\n".to_owned(),
            instruction: "rename a to x".to_owned(),
            mentions: Vec::new(),
            follow_up: None,
            provider: ProviderKind::Claude,
            model: None,
        }
    }

    fn cursor() -> AssistTarget {
        AssistTarget::Cursor { line: 7, column: 5 }
    }

    #[test]
    fn an_edit_gives_the_file_language_selection_lines_context_and_instruction() {
        let prompt = compose(&edit_selection());

        assert!(prompt.contains("`src/lib.rs` (rust)"), "{prompt}");
        assert!(prompt.contains("asks you to change the selected code"));
        assert!(
            prompt.contains(
                "## Selected code (lines 3-4)\n\n```rust\n    let a = 1;\n    let b = a;\n```\n"
            ),
            "{prompt}"
        );
        assert!(prompt.contains("## Code before the selection\n\n```rust\nfn main() {\n```\n"));
        assert!(prompt.contains("## Code after the selection\n\n```rust\n}\n```\n"));
        assert!(prompt.contains("## Instruction\n\nrename a to x\n"));
    }

    #[test]
    fn it_always_forbids_writing_files_and_running_commands() {
        for mode in [AssistMode::Edit, AssistMode::Ask] {
            let prompt = compose(&AssistRequest {
                mode,
                ..edit_selection()
            });
            assert!(
                prompt.contains("Never create, change or delete any file and never run commands")
            );
        }
    }

    #[test]
    fn an_edit_asks_for_only_the_code_between_the_request_markers() {
        let request = edit_selection();
        let markers = request.markers();

        let prompt = compose(&request);

        let format = prompt
            .split("## Answer format")
            .nth(1)
            .expect("answer format section");
        assert!(format.contains("no explanation and no Markdown fences"));
        let begin = format.find(&markers.begin).expect("begin marker");
        let end = format.find(&markers.end).expect("end marker");
        assert!(begin < end);
        assert!(format.contains("the code that replaces the selected code"));
    }

    #[test]
    fn an_edit_at_the_cursor_asks_for_the_code_to_insert_and_names_the_position() {
        let prompt = compose(&AssistRequest {
            target: cursor(),
            ..edit_selection()
        });

        assert!(prompt.contains("asks you to write code to insert at the cursor"));
        assert!(prompt.contains("## Cursor\n\nLine 7, column 5.\n"));
        assert!(prompt.contains("## Code before the cursor"));
        assert!(prompt.contains("the code to insert at the cursor"));
        assert!(!prompt.contains("Selected code"));
    }

    #[test]
    fn a_question_asks_for_markdown_without_markers() {
        let request = AssistRequest {
            mode: AssistMode::Ask,
            ..edit_selection()
        };
        let prompt = compose(&request);

        assert!(prompt.contains("asks a question about the selected code"));
        assert!(prompt.contains("Answer in Markdown"));
        assert!(!prompt.contains(&request.markers().begin));
        let at_cursor = compose(&AssistRequest {
            target: cursor(),
            ..request
        });
        assert!(at_cursor.contains("asks a question about the code at the cursor"));
    }

    #[test]
    fn mentioned_files_and_a_previous_attempt_are_included() {
        let prompt = compose(&AssistRequest {
            mentions: vec![MentionedFile {
                path: "src/util.rs".to_owned(),
                content: "pub fn util() {}".to_owned(),
            }],
            follow_up: Some(FollowUp {
                previous_instruction: "rename a".to_owned(),
                previous_answer: "let y = 1;".to_owned(),
            }),
            ..edit_selection()
        });

        assert!(
            prompt.contains(
                "## Files the user mentioned\n\n### `src/util.rs`\n```\npub fn util() {}\n```\n"
            ),
            "{prompt}"
        );
        assert!(prompt.contains("The user first asked: rename a"));
        assert!(prompt.contains("Your answer was:\n```\nlet y = 1;\n```\n"));
    }

    #[test]
    fn code_with_backticks_gets_a_longer_fence_and_empty_context_is_left_out() {
        let prompt = compose(&AssistRequest {
            target: AssistTarget::Selection(CodeSelection {
                start_line: 1,
                end_line: 1,
                text: "let s = \"````\";".to_owned(),
            }),
            context_before: String::new(),
            context_after: String::new(),
            language: None,
            ..edit_selection()
        });

        assert!(prompt.contains("(plain text)"));
        assert!(
            prompt.contains("## Selected code (line 1)\n\n`````\nlet s = \"````\";\n`````\n"),
            "{prompt}"
        );
        assert!(!prompt.contains("Code before"));
        assert!(!prompt.contains("Code after"));
    }
}
