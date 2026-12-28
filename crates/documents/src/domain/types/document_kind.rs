use std::path::Path;

/// How a document is shown. A document is a file to read, told by its extension: source code and
/// configuration (json, yaml, toml…) are not documents.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum DocumentKind {
    /// A picture the app draws.
    Image,
    Markdown,
    /// Rows and columns: csv, tsv.
    Table,
    Text,
    /// Only the system can open it: PDF, office, HTML, archives, video…
    System,
}

impl DocumentKind {
    /// The kind of the document at `path`; `None` when its extension is not a document's. Only a
    /// file with a kind is opened with the system's program, so nothing here may be what a system
    /// runs, installs, mounts or takes as a shortcut, nor an office file with macros by its format.
    pub fn of(path: &Path) -> Option<Self> {
        // On Windows `run.exe:a.txt` is a stream of `run.exe`.
        if cfg!(windows) && path.file_name()?.to_str()?.contains(':') {
            return None;
        }
        let extension = path.extension()?.to_str()?.to_ascii_lowercase();
        match extension.as_str() {
            "png" | "jpg" | "jpeg" | "gif" | "webp" => Some(Self::Image),
            "md" | "mdx" | "markdown" => Some(Self::Markdown),
            "csv" | "tsv" => Some(Self::Table),
            "txt" | "text" | "rst" | "adoc" | "org" => Some(Self::Text),
            "pdf" | "doc" | "docx" | "xls" | "xlsx" | "ppt" | "pptx" | "odt" | "ods" | "odp"
            | "rtf" | "epub" | "html" | "htm" | "zip" | "svg" | "bmp" | "tif" | "tiff" | "avif"
            | "heic" | "mp4" | "webm" | "mov" | "mp3" | "wav" => Some(Self::System),
            _ => None,
        }
    }

    pub fn is_image(self) -> bool {
        self == Self::Image
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Self::Image => "image",
            Self::Markdown => "markdown",
            Self::Table => "table",
            Self::Text => "text",
            Self::System => "system",
        }
    }

    pub fn parse(text: &str) -> Option<Self> {
        [
            Self::Image,
            Self::Markdown,
            Self::Table,
            Self::Text,
            Self::System,
        ]
        .into_iter()
        .find(|kind| kind.as_str() == text)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_document_is_told_by_its_extension() {
        for (path, kind) in [
            ("/w/shot.PNG", DocumentKind::Image),
            ("/w/a.webp", DocumentKind::Image),
            ("/w/README.md", DocumentKind::Markdown),
            ("/w/rows.csv", DocumentKind::Table),
            ("/w/notes.txt", DocumentKind::Text),
            ("/w/report.pdf", DocumentKind::System),
            ("/w/page.html", DocumentKind::System),
        ] {
            assert_eq!(DocumentKind::of(Path::new(path)), Some(kind), "{path}");
        }
    }

    #[test]
    fn source_code_and_configuration_are_not_documents() {
        for path in [
            "/w/main.rs",
            "/w/app.tsx",
            "/w/package.json",
            "/w/ci.yaml",
            "/w/Cargo.toml",
            "/w/run.sh",
            "/w/Makefile",
            "/w/letter.docm",
            "/w/rows.xlsm",
            "/w/page.website",
            "/w/shot.png.lnk",
            "/w/notes.txt. ",
            "/w/.md",
            "/w",
        ] {
            assert_eq!(DocumentKind::of(Path::new(path)), None, "{path}");
        }
    }

    #[test]
    fn a_kind_is_read_back_from_its_name() {
        assert_eq!(DocumentKind::parse("table"), Some(DocumentKind::Table));
        assert_eq!(DocumentKind::parse("hologram"), None);
    }
}
