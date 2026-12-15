//! `FilesChanged` (the Files module's watcher) → `NoteWorkingTreeChange`, on the blocking pool
//! (it may wait on a lock a slow follow holds). Bursts lost (this subscriber fell behind) are
//! logged; the next burst refreshes the worktrees it touches.

use files::FilesChanged;
use shared::{EventSubscription, SharedError, Subscriber};

use crate::application::commands::note_working_tree_change_command::NoteWorkingTreeChangeCommand;
use crate::application::handlers::note_working_tree_change_handler::NoteWorkingTreeChangeHandler;

/// Runs until the bus closes, on the current async runtime (`NoAsyncRuntime` outside one).
pub(crate) fn start(
    changes: EventSubscription<FilesChanged>,
    note: NoteWorkingTreeChangeHandler,
) -> Result<Subscriber, SharedError> {
    changes.spawn_subscriber("changes: on FilesChanged", move |change: FilesChanged| {
        note.handle(NoteWorkingTreeChangeCommand {
            root: change.root.as_path().to_path_buf(),
            paths: change.paths,
        });
    })
}
