use std::sync::{Arc, Mutex};

use shared::MutexExt;

use crate::application::ports::preview_host::PreviewHost;
use crate::domain::model::navigation_guard::NavigationGuard;
use crate::domain::model::preview::{Preview, PreviewId};
use crate::domain::repositories::preview_repository::PreviewRepository;
use crate::domain::types::run_error::RunError;

/// The open previews and whether they are suspended (an overlay of the app is open), reached
/// only through a transaction (`change` or `read`, one at a time); their host and what they may
/// show. Clones share them.
#[derive(Clone)]
pub(crate) struct Previews {
    state: Arc<Mutex<PreviewState>>,
    host: Arc<dyn PreviewHost>,
    guard: NavigationGuard,
}

struct PreviewState {
    repository: Arc<dyn PreviewRepository>,
    suspended: bool,
}

impl Previews {
    pub(crate) fn new(
        repository: Arc<dyn PreviewRepository>,
        host: Arc<dyn PreviewHost>,
        guard: NavigationGuard,
    ) -> Self {
        Self {
            state: Arc::new(Mutex::new(PreviewState {
                repository,
                suspended: false,
            })),
            host,
            guard,
        }
    }

    /// Runs `change` alone with the previews (no other change or read meanwhile). Its result.
    /// Never call `change` or `read` again from inside it.
    pub(crate) fn change<T>(&self, change: impl FnOnce(&mut PreviewTransaction<'_>) -> T) -> T {
        let mut state = self.state.lock_unpoisoned();
        change(&mut PreviewTransaction { state: &mut state })
    }

    /// Runs `read` with the previews as they are (no change meanwhile); it cannot save.
    pub(crate) fn read<T>(&self, read: impl FnOnce(&PreviewTransaction<'_>) -> T) -> T {
        self.change(|tx| read(tx))
    }

    pub(crate) fn host(&self) -> &dyn PreviewHost {
        self.host.as_ref()
    }

    pub(crate) fn guard(&self) -> &NavigationGuard {
        &self.guard
    }
}

/// The previews inside one `Previews` transaction: the only way to find, list, save or remove
/// them, or to suspend them.
pub(crate) struct PreviewTransaction<'a> {
    state: &'a mut PreviewState,
}

impl PreviewTransaction<'_> {
    pub(crate) fn find(&self, id: PreviewId) -> Result<Preview, RunError> {
        self.state
            .repository
            .find(id)
            .ok_or_else(|| RunError::PreviewNotFound(id))
    }

    /// Every open preview, oldest first.
    pub(crate) fn list(&self) -> Vec<Preview> {
        self.state.repository.list()
    }

    #[expect(
        clippy::needless_pass_by_ref_mut,
        reason = "only a `change` (never a `read`) may save or remove"
    )]
    pub(crate) fn save(&mut self, preview: Preview) {
        self.state.repository.save(preview);
    }

    #[expect(
        clippy::needless_pass_by_ref_mut,
        reason = "only a `change` (never a `read`) may save or remove"
    )]
    pub(crate) fn remove(&mut self, id: PreviewId) -> Option<Preview> {
        self.state.repository.remove(id)
    }

    pub(crate) fn is_suspended(&self) -> bool {
        self.state.suspended
    }

    /// Whether it changed.
    pub(crate) fn set_suspended(&mut self, suspended: bool) -> bool {
        std::mem::replace(&mut self.state.suspended, suspended) != suspended
    }
}
