use std::sync::Arc;

use base64::{Engine, engine::general_purpose::STANDARD};

use crate::application::mappers::file_content_view::FileContentView;
use crate::application::ports::file_system::FileSystem;
use crate::application::queries::read_file_query::ReadFileQuery;
use crate::application::services::path_guard::PathGuard;
use crate::domain::model::file_contents::FileContents;
use crate::domain::types::files_error::FilesError;

/// Opens a file for the editor: its text and `FileVersion`, or a notice when it is binary or
/// too large (a too-large file is not even read).
///
/// Blocking (reads the filesystem): async entry points run it on a blocking thread.
#[derive(Clone)]
pub struct ReadFileHandler {
    guard: Arc<PathGuard>,
    file_system: Arc<dyn FileSystem>,
}

impl ReadFileHandler {
    pub(crate) fn new(guard: Arc<PathGuard>, file_system: Arc<dyn FileSystem>) -> Self {
        Self { guard, file_system }
    }

    pub fn handle(&self, query: ReadFileQuery) -> Result<FileContentView, FilesError> {
        let root = self.guard.root(&query.root)?;
        let file = self.guard.existing_file(&root, &query.path)?;
        if FileContents::exceeds_text_limit(file.metadata.size) {
            return Ok(FileContents::too_large(file.metadata.size).into());
        }
        let read = self.file_system.read(&file.path)?;
        // It may have grown since it was measured.
        let size = read.bytes.len() as u64;
        let contents = if FileContents::exceeds_text_limit(size) {
            FileContents::too_large(size)
        } else if let Some(mime) = image_type(&read.bytes) {
            let data = format!("data:{mime};base64,{}", STANDARD.encode(&read.bytes));
            return Ok(FileContentView::Image { data });
        } else {
            FileContents::classify(read.bytes, read.modified_ms)
        };
        Ok(contents.into())
    }
}

// Allow only raster formats identified by signature.
fn image_type(bytes: &[u8]) -> Option<&'static str> {
    match bytes {
        [137, 80, 78, 71, 13, 10, 26, 10, ..] => Some("image/png"),
        [255, 216, 255, ..] => Some("image/jpeg"),
        _ if bytes.starts_with(b"GIF87a") || bytes.starts_with(b"GIF89a") => Some("image/gif"),
        _ if bytes.starts_with(b"RIFF") && bytes.get(8..12) == Some(b"WEBP") => Some("image/webp"),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::image_type;

    #[test]
    fn recognizes_raster_signatures_only() {
        assert_eq!(image_type(b"\x89PNG\r\n\x1a\n"), Some("image/png"));
        assert_eq!(image_type(b"\xff\xd8\xff"), Some("image/jpeg"));
        assert_eq!(image_type(b"GIF89a"), Some("image/gif"));
        assert_eq!(image_type(b"RIFF0000WEBP"), Some("image/webp"));
        assert_eq!(image_type(b"RIFF0000WAVE"), None);
        assert_eq!(image_type(b"<svg/>"), None);
    }
}
