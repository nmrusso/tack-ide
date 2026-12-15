//! Composes the message that hands annotations of a previewed page to the agent (pure): in
//! English (it is for the agent), a header saying whose work it is about, the optional overall
//! note, then per annotation its screenshot's path alone on a line (Claude Code attaches an
//! image file named in a paste) and what was marked.

use std::fmt::Write;

use crate::domain::model::annotation::Annotation;
use crate::domain::types::annotation_target::AnnotationTarget;

pub fn compose(
    target: &AnnotationTarget,
    annotations: &[Annotation],
    note: Option<&str>,
) -> String {
    let mut message = String::new();
    let count = annotations.len();
    let plural = if count == 1 { "" } else { "s" };
    let _ = writeln!(
        message,
        "UI feedback on the running app ({count} annotation{plural} from the preview; \
         screenshots are the image files below)."
    );
    match target {
        AnnotationTarget::Session { worktree } => {
            if let Some(worktree) = worktree {
                let _ = writeln!(message, "Worktree: {}", worktree.display());
            }
        }
        AnnotationTarget::Subagent {
            agent_id,
            agent_type,
            description,
            worktree,
        } => {
            let who = match (agent_type, description) {
                (Some(kind), Some(description)) => {
                    format!(
                        "subagent {kind} (\"{description}\", id {})",
                        agent_id.as_str()
                    )
                }
                (Some(kind), None) => format!("subagent {kind} (id {})", agent_id.as_str()),
                (None, Some(description)) => {
                    format!("subagent \"{description}\" (id {})", agent_id.as_str())
                }
                (None, None) => format!("subagent {}", agent_id.as_str()),
            };
            let place = worktree
                .as_ref()
                .map(|worktree| format!(" in worktree {}", worktree.display()))
                .unwrap_or_default();
            let _ = writeln!(
                message,
                "This is about the work of {who}{place}. If it is still running, pass this \
                 on to it; otherwise apply it yourself."
            );
        }
    }
    if let Some(note) = note.map(str::trim).filter(|note| !note.is_empty()) {
        let _ = write!(message, "\n{note}\n");
    }
    for (index, annotation) in annotations.iter().enumerate() {
        let _ = write!(message, "\nAnnotation {}:\n", index + 1);
        if let Some(image) = annotation.image() {
            let _ = writeln!(message, "{}", image.display());
        }
        if let Some(url) = annotation.url() {
            let _ = writeln!(message, "Page: {url}");
        }
        match (annotation.selector(), annotation.size()) {
            (Some(selector), Some((width, height))) => {
                let _ = writeln!(message, "Element: `{selector}` ({width}×{height} px)");
            }
            (Some(selector), None) => {
                let _ = writeln!(message, "Element: `{selector}`");
            }
            (None, Some((width, height))) => {
                let _ = writeln!(message, "Region: {width}×{height} px");
            }
            (None, None) => {}
        }
        if let Some(source) = annotation.source() {
            let _ = writeln!(message, "Source: {source}");
        }
        if let Some(note) = annotation.note() {
            let _ = writeln!(message, "Note: {note}");
        }
    }
    message.trim_end().to_owned()
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use agents::AgentId;

    use super::*;
    use crate::domain::types::annotation_parts::AnnotationParts;

    fn element() -> Annotation {
        Annotation::new(AnnotationParts {
            image: Some(PathBuf::from("/data/snapshots/a.png")),
            url: Some("http://localhost:5173/settings".to_owned()),
            selector: Some("main > button.primary".to_owned()),
            size: Some((120, 32)),
            source: Some("src/App.tsx:31:37".to_owned()),
            note: Some("make it red".to_owned()),
        })
        .unwrap()
    }

    fn region() -> Annotation {
        Annotation::new(AnnotationParts {
            image: Some(PathBuf::from("/data/snapshots/b.png")),
            size: Some((300, 200)),
            ..AnnotationParts::default()
        })
        .unwrap()
    }

    #[test]
    fn a_session_message_lists_each_annotation() {
        let message = compose(
            &AnnotationTarget::Session {
                worktree: Some(PathBuf::from("/work/app")),
            },
            &[element(), region()],
            Some("  the header looks off "),
        );

        assert_eq!(
            message,
            "UI feedback on the running app (2 annotations from the preview; screenshots are the \
             image files below).\n\
             Worktree: /work/app\n\
             \n\
             the header looks off\n\
             \n\
             Annotation 1:\n\
             /data/snapshots/a.png\n\
             Page: http://localhost:5173/settings\n\
             Element: `main > button.primary` (120×32 px)\n\
             Source: src/App.tsx:31:37\n\
             Note: make it red\n\
             \n\
             Annotation 2:\n\
             /data/snapshots/b.png\n\
             Region: 300×200 px"
        );
    }

    #[test]
    fn a_subagent_message_names_it_and_asks_to_pass_it_on() {
        let message = compose(
            &AnnotationTarget::Subagent {
                agent_id: AgentId::parse("a1b2").unwrap(),
                agent_type: Some("ui-feature-builder".to_owned()),
                description: Some("Build the run panel".to_owned()),
                worktree: Some(PathBuf::from("/work/app/.claude/worktrees/m17")),
            },
            &[region()],
            None,
        );

        assert!(message.starts_with(
            "UI feedback on the running app (1 annotation from the preview; screenshots are the \
             image files below).\n\
             This is about the work of subagent ui-feature-builder (\"Build the run panel\", id \
             a1b2) in worktree /work/app/.claude/worktrees/m17. If it is still running, pass \
             this on to it; otherwise apply it yourself.\n\nAnnotation 1:\n"
        ));
    }
}
