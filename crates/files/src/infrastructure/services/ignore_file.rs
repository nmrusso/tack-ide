//! The rules of one ignore file, read here (`bounded_file`) and parsed by the `ignore` crate,
//! which on its own reads whatever is at the path to its end.

use std::io::{BufRead, ErrorKind};
use std::path::Path;

use ignore::gitignore::{Gitignore, GitignoreBuilder};

use crate::infrastructure::services::bounded_file::{self, Links};

/// A larger ignore file is skipped. Real ones are a few KiB, and compiled patterns take up to a
/// thousand times the size of their text.
const MAX_BYTES: u64 = 128 * 1024;
const BYTE_ORDER_MARK: &[u8] = "\u{feff}".as_bytes();

/// The rules of the ignore file at `file`, matched from `root`. None when it is missing, or
/// when it is not a small regular file or cannot be read (logged); a line that is no valid
/// pattern is left out.
pub(crate) fn rules(file: &Path, root: &Path, links: Links) -> Gitignore {
    let content = match bounded_file::read(file, MAX_BYTES, links) {
        Ok(content) => content,
        Err(error) if error.kind() == ErrorKind::NotFound => return Gitignore::empty(),
        Err(error) => {
            tracing::warn!(file = %file.display(), %error, "ignore file skipped");
            return Gitignore::empty();
        }
    };
    let content = content.strip_prefix(BYTE_ORDER_MARK).unwrap_or(&content);
    let mut builder = GitignoreBuilder::new(root);
    for line in content.lines() {
        // Not UTF-8.
        let Ok(line) = line else { continue };
        if let Err(error) = builder.add_line(None, &line) {
            tracing::trace!(file = %file.display(), %error, "ignore pattern left out");
        }
    }
    builder.build().unwrap_or_else(|error| {
        tracing::warn!(file = %file.display(), %error, "ignore file skipped");
        Gitignore::empty()
    })
}
