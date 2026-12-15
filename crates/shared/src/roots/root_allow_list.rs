use std::path::Path;
use std::sync::{Arc, PoisonError, RwLock};

use crate::roots::known_roots::KnownRoots;

/// Where a module checks the roots it is asked about: open to any root until the composition
/// root restricts it to the `KnownRoots` (tests that need no restriction leave it open). Cheap
/// to clone: every clone sees the restriction.
#[derive(Clone, Default)]
pub struct RootAllowList {
    known: Arc<RwLock<Option<Arc<dyn KnownRoots>>>>,
}

impl RootAllowList {
    /// From now on only `known` roots are allowed.
    pub fn restrict_to(&self, known: Arc<dyn KnownRoots>) {
        *self.known.write().unwrap_or_else(PoisonError::into_inner) = Some(known);
    }

    pub fn allows(&self, path: &Path) -> bool {
        self.known
            .read()
            .unwrap_or_else(PoisonError::into_inner)
            .as_ref()
            .is_none_or(|known| known.contains(path))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Only(&'static str);

    impl KnownRoots for Only {
        fn contains(&self, path: &Path) -> bool {
            path.starts_with(self.0)
        }
    }

    #[test]
    fn open_until_restricted_then_only_the_known_roots_for_every_clone() {
        let list = RootAllowList::default();
        let clone = list.clone();
        assert!(clone.allows(Path::new("/anything")));

        list.restrict_to(Arc::new(Only("/work/app")));

        assert!(clone.allows(Path::new("/work/app/src")));
        assert!(!clone.allows(Path::new("/etc")));
    }
}
