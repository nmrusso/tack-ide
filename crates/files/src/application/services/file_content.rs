//! What opening a file gives the UI: its text and version, an image as a data URL, or why it is
//! not shown. The same for a file of a tree (`ReadFile`) and one another module vouches for
//! (`ReadExactFile`).

use std::path::Path;

use base64::{Engine, engine::general_purpose::STANDARD};

use crate::application::mappers::file_content_view::FileContentView;
use crate::application::ports::file_system::FileSystem;
use crate::domain::model::file_contents::FileContents;
use crate::domain::types::file_limits::{MAX_IMAGE_FILE_BYTES, MAX_TEXT_FILE_BYTES};
use crate::domain::types::files_error::FilesError;

/// The most bytes that tell an image (`image_type`).
const SIGNATURE_BYTES: u64 = 12;

/// The content of the file at the canonical `path`, `size` bytes when it was looked at. An image
/// has a limit of its own, larger than a text's; of a file over the text's limit only the first
/// bytes are read to tell which it is, and a too large one is not read any further.
pub(crate) fn of(
    file_system: &dyn FileSystem,
    path: &Path,
    size: u64,
) -> Result<FileContentView, FilesError> {
    if FileContents::exceeds_text_limit(size) {
        let folder = path.parent().unwrap_or(path);
        let head = file_system.read_head(folder, path, SIGNATURE_BYTES)?;
        if let Some(too_large) = over_its_limit(size, &head) {
            return Ok(too_large.into());
        }
    }
    let read = file_system.read(path, MAX_IMAGE_FILE_BYTES)?;
    // It may have grown, or be another one, since it was looked at.
    if let Some(too_large) = over_its_limit(read.bytes.len() as u64, &read.bytes) {
        return Ok(too_large.into());
    }
    if let Some(mime) = image_type(&read.bytes) {
        let data = format!("data:{mime};base64,{}", STANDARD.encode(&read.bytes));
        return Ok(FileContentView::Image { data });
    }
    Ok(FileContents::classify(read.bytes, read.modified_ms).into())
}

/// `TooLarge` when a file of `size` bytes that starts with `head` is over the limit of what it is.
fn over_its_limit(size: u64, head: &[u8]) -> Option<FileContents> {
    let limit = if image_type(head).is_some() {
        MAX_IMAGE_FILE_BYTES
    } else {
        MAX_TEXT_FILE_BYTES
    };
    (size > limit).then_some(FileContents::TooLarge { size, limit })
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
