use std::path::PathBuf;

use crate::domain::types::annotation_parts::AnnotationParts;
use crate::domain::types::run_error::RunError;

/// One mark on a previewed page, for the agent: its screenshot (a file the app saved), the page,
/// what was marked and the user's note.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Annotation {
    image: Option<PathBuf>,
    url: Option<String>,
    selector: Option<String>,
    size: Option<(u32, u32)>,
    source: Option<String>,
    note: Option<String>,
}

impl Annotation {
    pub const MAX_NOTE: usize = 4000;
    pub const MAX_FIELD: usize = 2048;

    /// Texts are trimmed (blank is none) and kept on one line, except the note; a note longer
    /// than `MAX_NOTE` is refused, the other fields are cut at `MAX_FIELD`. It marks something:
    /// a screenshot, an element or a note.
    pub fn new(parts: AnnotationParts) -> Result<Self, RunError> {
        let note = parts
            .note
            .map(|note| note.trim().to_owned())
            .filter(|note| !note.is_empty());
        if note
            .as_ref()
            .is_some_and(|note| note.chars().count() > Self::MAX_NOTE)
        {
            return Err(RunError::NoteTooLong {
                max: Self::MAX_NOTE,
            });
        }
        let annotation = Self {
            image: parts.image,
            url: one_line(parts.url),
            selector: one_line(parts.selector),
            size: parts.size,
            source: one_line(parts.source),
            note,
        };
        if annotation.image.is_none() && annotation.selector.is_none() && annotation.note.is_none()
        {
            return Err(RunError::NothingToSend);
        }
        Ok(annotation)
    }

    pub fn image(&self) -> Option<&PathBuf> {
        self.image.as_ref()
    }

    pub fn url(&self) -> Option<&str> {
        self.url.as_deref()
    }

    pub fn selector(&self) -> Option<&str> {
        self.selector.as_deref()
    }

    pub fn size(&self) -> Option<(u32, u32)> {
        self.size
    }

    pub fn source(&self) -> Option<&str> {
        self.source.as_deref()
    }

    pub fn note(&self) -> Option<&str> {
        self.note.as_deref()
    }
}

fn one_line(text: Option<String>) -> Option<String> {
    let text = text?;
    let line: String = text
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .chars()
        .take(Annotation::MAX_FIELD)
        .collect();
    (!line.is_empty()).then_some(line)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn texts_are_trimmed_and_kept_on_one_line() {
        let annotation = Annotation::new(AnnotationParts {
            selector: Some("  main >\n button ".to_owned()),
            url: Some(" ".to_owned()),
            note: Some("  make it\nred  ".to_owned()),
            ..AnnotationParts::default()
        })
        .unwrap();
        assert_eq!(annotation.selector(), Some("main > button"));
        assert_eq!(annotation.url(), None);
        assert_eq!(annotation.note(), Some("make it\nred"));
    }

    #[test]
    fn an_annotation_marks_something() {
        assert!(matches!(
            Annotation::new(AnnotationParts {
                url: Some("http://localhost:1/".to_owned()),
                note: Some(" ".to_owned()),
                ..AnnotationParts::default()
            }),
            Err(RunError::NothingToSend)
        ));
    }

    #[test]
    fn a_long_note_is_refused() {
        assert!(matches!(
            Annotation::new(AnnotationParts {
                note: Some("x".repeat(Annotation::MAX_NOTE + 1)),
                ..AnnotationParts::default()
            }),
            Err(RunError::NoteTooLong {
                max: Annotation::MAX_NOTE
            })
        ));
    }
}
