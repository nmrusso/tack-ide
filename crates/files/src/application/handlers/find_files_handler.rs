use std::sync::Arc;

use crate::application::mappers::file_match_view::FileMatchView;
use crate::application::ports::file_system::FileSystem;
use crate::application::queries::find_files_query::FindFilesQuery;
use crate::application::services::path_guard::PathGuard;
use crate::application::validations::find_limit::find_limit;
use crate::domain::services::fuzzy_file_matcher;
use crate::domain::types::file_limits::MAX_FIND_SCANNED;
use crate::domain::types::files_error::FilesError;
use crate::domain::types::listing_options::ListingOptions;

/// Finds files under the root by name (fuzzy), best first, capped. Looks at a bounded number of
/// files so a huge tree cannot stall it.
///
/// Blocking (walks the filesystem): async entry points run it on a blocking thread.
#[derive(Clone)]
pub struct FindFilesHandler {
    guard: Arc<PathGuard>,
    file_system: Arc<dyn FileSystem>,
}

impl FindFilesHandler {
    pub(crate) fn new(guard: Arc<PathGuard>, file_system: Arc<dyn FileSystem>) -> Self {
        Self { guard, file_system }
    }

    pub fn handle(&self, query: FindFilesQuery) -> Result<Vec<FileMatchView>, FilesError> {
        let root = self.guard.root(&query.root)?;
        let options = ListingOptions {
            show_hidden: query.show_hidden,
            show_ignored: query.show_ignored,
        };
        let files = self
            .file_system
            .list_files(root.as_path(), options, MAX_FIND_SCANNED)?;
        let mut scored: Vec<(i64, String, FileMatchView)> = files
            .iter()
            .filter_map(|path| {
                let relative = root.relative(path)?.to_string_lossy().into_owned();
                let score = fuzzy_file_matcher::score(&query.query, &relative)?;
                let name = path.file_name()?.to_string_lossy().into_owned();
                let view = FileMatchView {
                    name,
                    path: path.display().to_string(),
                    relative_path: relative.clone(),
                };
                Some((score, relative, view))
            })
            .collect();
        scored.sort_by(|a, b| b.0.cmp(&a.0).then_with(|| a.1.cmp(&b.1)));
        Ok(scored
            .into_iter()
            .take(find_limit(query.limit))
            .map(|(_, _, view)| view)
            .collect())
    }
}
