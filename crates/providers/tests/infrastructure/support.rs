use std::fs;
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

    /// Installs the fake program playing `role` (`test_support::fake_program`) on this dir as
    /// `name` (`name.exe` on Windows).
    pub fn install(&self, name: &str, role: &str) -> PathBuf {
        test_support::fake_program(self.path(), name, role)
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
    test_support::process_is_gone(pid)
}
