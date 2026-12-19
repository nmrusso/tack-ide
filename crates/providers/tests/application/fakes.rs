use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

use providers::wiring::{ProviderHandlers, ProviderPorts};
use providers::{BinaryLocator, VersionProbeError};
use serde_json::Value;
use test_support::abs_path;

/// How a fake `--version` fails (an error is not `Clone`: it is built at each probe).
pub type ProbeFailure = fn() -> VersionProbeError;

/// A `PATH` in memory: which programs exist and what `--version` answers for each binary.
#[derive(Default)]
pub struct FakeLocator {
    binaries: Mutex<HashMap<String, PathBuf>>,
    versions: Mutex<HashMap<PathBuf, Result<String, ProbeFailure>>>,
    version_calls: Mutex<Vec<PathBuf>>,
}

impl FakeLocator {
    /// `program` installed at `/fake/bin/<program>`, answering `version`.
    pub fn install(&self, program: &str, version: Result<&str, ProbeFailure>) -> PathBuf {
        let path = abs_path("/fake/bin").join(program);
        self.binaries
            .lock()
            .expect("lock")
            .insert(program.to_owned(), path.clone());
        self.versions
            .lock()
            .expect("lock")
            .insert(path.clone(), version.map(str::to_owned));
        path
    }

    pub fn version_calls(&self) -> Vec<PathBuf> {
        self.version_calls.lock().expect("lock").clone()
    }
}

impl BinaryLocator for FakeLocator {
    fn locate(&self, program: &str) -> Option<PathBuf> {
        self.binaries.lock().expect("lock").get(program).cloned()
    }

    fn version(&self, binary: &Path) -> Result<String, VersionProbeError> {
        self.version_calls
            .lock()
            .expect("lock")
            .push(binary.to_path_buf());
        match self.versions.lock().expect("lock").get(binary) {
            Some(Ok(version)) => Ok(version.clone()),
            Some(Err(failure)) => Err(failure()),
            None => Err(VersionProbeError::NoOutput),
        }
    }
}

pub struct Fixture {
    pub locator: Arc<FakeLocator>,
    pub handlers: ProviderHandlers,
}

pub fn fixture() -> Fixture {
    let locator = Arc::new(FakeLocator::default());
    let handlers = ProviderHandlers::build(ProviderPorts::with_defaults(locator.clone()));
    Fixture { locator, handlers }
}

/// `list_providers` as the UI receives it.
pub fn list(fixture: &Fixture) -> Vec<Value> {
    fixture
        .handlers
        .list_providers
        .handle(providers::ListProvidersQuery)
        .iter()
        .map(|view| serde_json::to_value(view).expect("json"))
        .collect()
}
