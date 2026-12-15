use std::fs;
use std::os::unix::fs::symlink;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;

use providers::wiring::{ProviderHandlers, ProviderPorts, binary_locator};
use serde_json::Value;
use shared::{FixedProcessEnvironment, ProcessEnvironment};
use test_support::{ScratchDir, scratch_dir};

/// Short, so the hanging-`--version` test is quick.
pub const VERSION_TIMEOUT: Duration = Duration::from_millis(400);

/// A scratch directory used as a `PATH` entry; removed on drop.
pub struct BinDir(ScratchDir);

impl BinDir {
    pub fn new() -> Self {
        Self(scratch_dir())
    }

    pub fn path(&self) -> &Path {
        self.0.path()
    }

    /// Puts the fixture script `fixture` on this dir as `name`.
    ///
    /// A symlink to a committed script, not a freshly written one: executing a file another
    /// test thread may still hold open for writing fails with "text file busy".
    pub fn link(&self, name: &str, fixture: &str) -> PathBuf {
        let target = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("tests/infrastructure/fixtures")
            .join(fixture);
        let link = self.path().join(name);
        symlink(target, &link).expect("fixture link");
        link
    }

    /// A regular, non-executable file named `name`.
    pub fn plain_file(&self, name: &str) {
        fs::write(self.path().join(name), "not a program\n").expect("plain file");
    }
}

/// The module wired with the real `PATH` locator on `dirs` only.
pub fn handlers_on(dirs: &[&BinDir]) -> ProviderHandlers {
    ProviderHandlers::build(ProviderPorts::with_defaults(binary_locator(
        path_environment(dirs),
        VERSION_TIMEOUT,
    )))
}

/// An environment whose `PATH` is `dirs`, in order.
pub fn path_environment(dirs: &[&BinDir]) -> Arc<dyn ProcessEnvironment> {
    let search_path = std::env::join_paths(dirs.iter().map(|dir| dir.path()))
        .expect("valid search path")
        .into_string()
        .expect("UTF-8 search path");
    Arc::new(FixedProcessEnvironment::new(vec![(
        "PATH".to_owned(),
        search_path,
    )]))
}

/// `list_providers` as the UI receives it.
pub fn list(handlers: &ProviderHandlers) -> Vec<Value> {
    let views = handlers
        .list_providers
        .handle(providers::ListProvidersQuery);
    views
        .iter()
        .map(|view| serde_json::to_value(view).expect("json"))
        .collect()
}

/// Whether process `pid` is gone (or a zombie waiting to be reaped).
pub fn process_is_gone(pid: u32) -> bool {
    match fs::read_to_string(format!("/proc/{pid}/stat")) {
        Err(_) => true,
        Ok(stat) => stat
            .rsplit_once(") ")
            .is_some_and(|(_, rest)| rest.starts_with('Z')),
    }
}
