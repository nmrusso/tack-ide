//! Reads the agent's final answer (pure), tolerant of what models tend to add:
//!
//! - Edit: the code between the request's markers — the last begin marker followed by an end
//!   marker, so prose that repeats the format before the answer does not matter. The line
//!   breaks right after the begin marker and right before the end marker are not part of it;
//!   a single fenced block inside the markers is unwrapped. Missing markers are `BadOutput`.
//!   The code may be empty (delete the selection).
//! - Ask: the whole answer, trimmed; empty is `BadOutput`.

use crate::domain::model::assist_outcome::AssistOutcome;
use crate::domain::model::output_markers::OutputMarkers;
use crate::domain::types::assist_failure::AssistFailure;
use crate::domain::types::assist_failure_kind::AssistFailureKind;
use crate::domain::types::assist_mode::AssistMode;

pub fn parse(
    mode: AssistMode,
    markers: &OutputMarkers,
    answer: &str,
) -> Result<AssistOutcome, AssistFailure> {
    match mode {
        AssistMode::Edit => code(markers, answer).map(AssistOutcome::Replacement),
        AssistMode::Ask => {
            let markdown = answer.trim();
            if markdown.is_empty() {
                Err(AssistFailure::new(
                    AssistFailureKind::BadOutput,
                    "The agent gave an empty answer. Try again or rephrase the question.",
                ))
            } else {
                Ok(AssistOutcome::Markdown(markdown.to_owned()))
            }
        }
    }
}

fn code(markers: &OutputMarkers, answer: &str) -> Result<String, AssistFailure> {
    let missing = || {
        AssistFailure::new(
            AssistFailureKind::BadOutput,
            "The answer did not follow the expected format (the code markers are missing). Try again or rephrase the instruction.",
        )
    };
    let start = answer
        .rmatch_indices(&markers.begin)
        .map(|(at, _)| at + markers.begin.len())
        .find(|&start| answer[start..].contains(&markers.end))
        .ok_or_else(missing)?;
    let rest = &answer[start..];
    let end = rest.find(&markers.end).ok_or_else(missing)?;
    let inner = after_line_break(&rest[..end]);
    let inner = before_line_break(inner);
    Ok(unfenced(inner).unwrap_or(inner).to_owned())
}

/// `text` without the rest of the marker's line and its line break.
fn after_line_break(text: &str) -> &str {
    let trimmed = text.trim_start_matches([' ', '\t']);
    trimmed
        .strip_prefix("\r\n")
        .or_else(|| trimmed.strip_prefix('\n'))
        .unwrap_or(text)
}

/// `text` without the line break (and the indentation of the marker) before the end marker.
fn before_line_break(text: &str) -> &str {
    let trimmed = text.trim_end_matches([' ', '\t']);
    trimmed
        .strip_suffix("\r\n")
        .or_else(|| trimmed.strip_suffix('\n'))
        .unwrap_or(if trimmed.is_empty() { trimmed } else { text })
}

/// The content of `text` when it is exactly one fenced block (```lang … ```).
fn unfenced(text: &str) -> Option<&str> {
    let trimmed = text.trim();
    let fence_len = trimmed.chars().take_while(|&c| c == '`').count();
    if fence_len < 3 {
        return None;
    }
    let fence = &trimmed[..fence_len];
    let (_, body) = trimmed.strip_suffix(fence)?.split_once('\n')?;
    let body = body
        .strip_suffix("\r\n")
        .or_else(|| body.strip_suffix('\n'))
        .unwrap_or(body);
    if body
        .lines()
        .any(|line| line.trim_start().starts_with(fence))
    {
        return None;
    }
    Some(body)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn markers() -> OutputMarkers {
        OutputMarkers::with_nonce("n0nce")
    }

    fn edit(answer: &str) -> Result<AssistOutcome, AssistFailure> {
        parse(AssistMode::Edit, &markers(), answer)
    }

    fn replacement(answer: &str) -> String {
        match edit(answer) {
            Ok(AssistOutcome::Replacement(code)) => code,
            other => panic!("expected a replacement, got {other:?}"),
        }
    }

    fn kind(result: Result<AssistOutcome, AssistFailure>) -> AssistFailureKind {
        result.expect_err("a failure").kind
    }

    #[test]
    fn the_code_between_the_markers_keeps_its_indentation() {
        let answer = "<<<TACK-CODE-BEGIN-n0nce>>>\n    let x = 1;\n    let y = x;\n<<<TACK-CODE-END-n0nce>>>\n";
        assert_eq!(replacement(answer), "    let x = 1;\n    let y = x;");
    }

    #[test]
    fn prose_and_fences_around_or_inside_the_markers_are_dropped() {
        let answer = "Sure! Here it is:\n```rust\n<<<TACK-CODE-BEGIN-n0nce>>>\nlet x = 1;\n<<<TACK-CODE-END-n0nce>>>\n```\nDone.";
        assert_eq!(replacement(answer), "let x = 1;");
        let fenced_inside =
            "<<<TACK-CODE-BEGIN-n0nce>>>\n```rust\nlet x = 1;\n```\n<<<TACK-CODE-END-n0nce>>>";
        assert_eq!(replacement(fenced_inside), "let x = 1;");
    }

    #[test]
    fn crlf_line_breaks_and_an_indented_end_marker_are_tolerated() {
        let answer = "<<<TACK-CODE-BEGIN-n0nce>>>\r\nlet x = 1;\r\n  <<<TACK-CODE-END-n0nce>>>";
        assert_eq!(replacement(answer), "let x = 1;");
    }

    #[test]
    fn the_last_marker_pair_wins_over_a_format_repeated_in_prose() {
        let answer = "I will answer between <<<TACK-CODE-BEGIN-n0nce>>> and <<<TACK-CODE-END-n0nce>>>.\n<<<TACK-CODE-BEGIN-n0nce>>>\nlet x = 1;\n<<<TACK-CODE-END-n0nce>>>";
        assert_eq!(replacement(answer), "let x = 1;");
    }

    #[test]
    fn an_empty_replacement_deletes_the_selection() {
        assert_eq!(
            replacement("<<<TACK-CODE-BEGIN-n0nce>>>\n<<<TACK-CODE-END-n0nce>>>"),
            ""
        );
    }

    #[test]
    fn missing_or_foreign_markers_are_bad_output() {
        assert_eq!(kind(edit("let x = 1;")), AssistFailureKind::BadOutput);
        assert_eq!(
            kind(edit("<<<TACK-CODE-BEGIN-n0nce>>>\nlet x = 1;")),
            AssistFailureKind::BadOutput,
            "truncated"
        );
        assert_eq!(
            kind(edit(
                "<<<TACK-CODE-BEGIN-other>>>\nx\n<<<TACK-CODE-END-other>>>"
            )),
            AssistFailureKind::BadOutput,
            "another request's markers"
        );
    }

    #[test]
    fn two_fenced_blocks_are_not_unwrapped() {
        let answer =
            "<<<TACK-CODE-BEGIN-n0nce>>>\n```\na\n```\nb\n```\nc\n```\n<<<TACK-CODE-END-n0nce>>>";
        assert_eq!(replacement(answer), "```\na\n```\nb\n```\nc\n```");
    }

    #[test]
    fn code_that_contains_fences_is_not_unwrapped() {
        let answer = "<<<TACK-CODE-BEGIN-n0nce>>>\n/// ```\n/// x\n/// ```\nfn f() {}\n<<<TACK-CODE-END-n0nce>>>";
        assert_eq!(replacement(answer), "/// ```\n/// x\n/// ```\nfn f() {}");
    }

    #[test]
    fn a_question_is_answered_with_trimmed_markdown_and_never_empty() {
        assert_eq!(
            parse(AssistMode::Ask, &markers(), "\n# Why\n\nBecause.\n"),
            Ok(AssistOutcome::Markdown("# Why\n\nBecause.".to_owned()))
        );
        assert_eq!(
            kind(parse(AssistMode::Ask, &markers(), "  \n")),
            AssistFailureKind::BadOutput
        );
    }
}
