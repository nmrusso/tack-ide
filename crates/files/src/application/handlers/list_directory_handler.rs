use std::sync::Arc;

use crate::application::mappers::directory_entry_view::DirectoryEntryView;
use crate::application::ports::file_system::FileSystem;
use crate::application::queries::list_directory_query::ListDirectoryQuery;
use crate::application::services::path_guard::PathGuard;
use crate::domain::model::directory_entry::DirectoryEntry;
use crate::domain::types::files_error::FilesError;
use crate::domain::types::listing_options::ListingOptions;

/// Lists one folder of the tree (lazy loading), folders first, hidden and ignored entries only
/// when asked for.
///
/// Blocking (reads the filesystem): async entry points run it on a blocking thread.
#[derive(Clone)]
pub struct ListDirectoryHandler {
    guard: Arc<PathGuard>,
    file_system: Arc<dyn FileSystem>,
}

impl ListDirectoryHandler {
    pub(crate) fn new(guard: Arc<PathGuard>, file_system: Arc<dyn FileSystem>) -> Self {
        Self { guard, file_system }
    }

    pub fn handle(&self, query: ListDirectoryQuery) -> Result<Vec<DirectoryEntryView>, FilesError> {
        let root = self.guard.root(&query.root)?;
        let directory = self.guard.existing_directory(&root, &query.path)?;
        let options = ListingOptions {
            show_hidden: query.show_hidden,
            show_ignored: query.show_ignored,
        };
        let mut entries: Vec<DirectoryEntry> = self
            .file_system
            .list_directory(&directory)?
            .into_iter()
            .filter(|entry| entry.is_visible_with(options))
            .collect();
        entries.sort_by(DirectoryEntry::tree_order);
        Ok(entries.iter().map(DirectoryEntryView::from).collect())
    }
}
