use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

use shared::{MutexExt, TrustedRoots};

/// The folders a test trusts, changeable while it runs; nothing is trusted to begin with
/// (`trusting_everything` trusts `/`, for tests about something else).
#[derive(Default)]
pub struct FakeTrustedRoots {
    trusted: Mutex<Vec<PathBuf>>,
    distrusted: Mutex<Vec<PathBuf>>,
}

impl FakeTrustedRoots {
    /// `folder` and what is inside it are trusted from now on.
    pub fn trust(&self, folder: impl Into<PathBuf>) {
        self.trusted.lock_unpoisoned().push(folder.into());
    }

    /// `folder` is a project of its own that is not trusted.
    pub fn distrust(&self, folder: impl Into<PathBuf>) {
        self.distrusted.lock_unpoisoned().push(folder.into());
    }

    /// `folder` is no longer trusted.
    pub fn revoke(&self, folder: impl AsRef<Path>) {
        self.trusted
            .lock_unpoisoned()
            .retain(|trusted| trusted != folder.as_ref());
    }
}

impl TrustedRoots for FakeTrustedRoots {
    /// `/` stands for every folder, also on Windows, where no path starts with it.
    fn trusts(&self, path: &Path) -> bool {
        self.trusted
            .lock_unpoisoned()
            .iter()
            .any(|trusted| trusted == Path::new("/") || path.starts_with(trusted))
    }

    fn distrusts(&self, path: &Path) -> bool {
        self.distrusted
            .lock_unpoisoned()
            .iter()
            .any(|distrusted| path.starts_with(distrusted))
    }
}

/// Every folder is trusted.
pub fn trusting_everything() -> Arc<FakeTrustedRoots> {
    let roots = FakeTrustedRoots::default();
    roots.trust("/");
    Arc::new(roots)
}
